//! Checks the dock's side in the core (BD-003, criterion 13 and "The window stays usable"): the ⌘O menu item and the
//! buttons open the folder chooser, its answer starts the check on another thread, and the window is shown each change,
//! in order. The window here is a stand-in that records what it was asked to do. BD-004 adds the Repository menu: the
//! previous and the next repository, and the five places. BD-007 adds each repository's branch and remote, read on
//! a clock the test moves.

mod common;

use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use common::{TempFolder, snapshot};
use e6_code::adding::{self, Busy, BusyStep, Flow, Item, Prompt, Tools, View};
use e6_code::branch::{self, Info, Reading, Remote};
use e6_code::dock::{Actions, Choice, Chosen, Clock, Confirmed, Dock, Shown, Window};
use e6_code::folder::{Places, Presence};
use e6_code::git::{Git, Search, TIME_LIMIT};
use e6_code::menu::{MENUS, Place};
use e6_code::repositories::Repositories;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{
    App, DragDropEvent, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};

/// What the stand-in window was asked to do.
#[derive(Default)]
struct Seen {
    /// How many times the folder chooser opened.
    opened: usize,
    /// The answers of the choosers that are open.
    choosers: Vec<Chosen>,
    shown: Vec<Shown>,
    /// The places the window was asked to go to, in order.
    places: Vec<Place>,
}

#[derive(Default)]
struct Screen {
    seen: Mutex<Seen>,
    changed: Condvar,
}

struct StandIn(Arc<Screen>);

impl Window for StandIn {
    fn choose_folder(&self, chosen: Chosen) {
        let mut seen = self.0.seen();
        seen.opened += 1;
        seen.choosers.push(chosen);
        self.0.changed.notify_all();
    }

    fn show(&self, shown: Shown) {
        self.0.seen().shown.push(shown);
        self.0.changed.notify_all();
    }

    fn go_to(&self, place: Place) {
        self.0.seen().places.push(place);
        self.0.changed.notify_all();
    }

    /// Removing is checked in `removing.rs`: here the confirmation is left unanswered, which counts as Cancel.
    fn confirm_removal(&self, _name: String, answer: Confirmed) {
        drop(answer);
    }

    fn tell_not_removed(&self, _name: String) {}

    fn show_in_finder(&self, _folder: PathBuf) {}

    fn repository_menu(&self, _actions: Actions, _menu: u64) {}
}

impl Screen {
    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().unwrap()
    }

    fn opened(&self) -> usize {
        self.seen().opened
    }

    /// The answer of the chooser that is open, taken from it.
    fn chooser(&self) -> Chosen {
        self.seen()
            .choosers
            .pop()
            .expect("the folder chooser isn't open")
    }

    /// Answers the chooser that is open, as the user would.
    fn answer(&self, folder: Option<&Path>) {
        let chosen = self.chooser();
        chosen(folder.map_or(Choice::Cancelled, |folder| {
            Choice::Folder(folder.to_path_buf())
        }));
    }

    fn last(&self) -> View {
        self.seen()
            .shown
            .last()
            .expect("the window was never shown")
            .view
            .clone()
    }

    fn views(&self) -> Vec<View> {
        self.seen()
            .shown
            .iter()
            .map(|shown| shown.view.clone())
            .collect()
    }

    /// Waits until the window shows a view that `wanted` accepts, and returns it.
    fn wait_for(&self, wanted: impl Fn(&View) -> bool) -> View {
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut seen = self.seen();
        loop {
            if let Some(shown) = seen.shown.last().filter(|shown| wanted(&shown.view)) {
                return shown.view.clone();
            }
            let left = deadline
                .checked_duration_since(Instant::now())
                .unwrap_or_else(|| {
                    panic!("the window never showed it; last: {:?}", seen.shown.last())
                });
            seen = self.changed.wait_timeout(seen, left).unwrap().0;
        }
    }

    /// Each view was shown with a revision one higher than the one before.
    fn assert_in_order(&self) {
        let revisions: Vec<u64> = self
            .seen()
            .shown
            .iter()
            .map(|shown| shown.revision)
            .collect();
        assert!(
            revisions.windows(2).all(|pair| pair[1] == pair[0] + 1),
            "the views were shown out of order: {revisions:?}"
        );
    }
}

struct Bench {
    mac: TempFolder,
    data: TempFolder,
    screen: Arc<Screen>,
    dock: Arc<Dock>,
}

impl Bench {
    fn new(label: &str) -> Bench {
        Bench::with_tools(label, None)
    }

    /// With `tools`, adding uses them instead of the small Mac's.
    fn with_tools(label: &str, tools: Option<fn() -> Tools>) -> Bench {
        Bench::build(label, tools, &[])
    }

    /// Already holding a repository for each of `names`, in that order, with the last open, as after a restart.
    fn holding(label: &str, names: &[&str]) -> Bench {
        Bench::build(label, None, names)
    }

    fn build(label: &str, tools: Option<fn() -> Tools>, names: &[&str]) -> Bench {
        Bench::make(label, names, |flow, window, small_mac| match tools {
            Some(tools) => Dock::new(flow, window, tools),
            None => Dock::new(flow, window, small_mac),
        })
    }

    /// Holding a repository for each of `names`, whose branches and remotes `read` reads.
    fn reading(
        label: &str,
        names: &[&str],
        read: impl Fn(&Tools, &Path, &branch::Seen) -> Reading + Send + Sync + 'static,
    ) -> Bench {
        Bench::make(label, names, |flow, window, small_mac| {
            Dock::reading(flow, window, small_mac, adding::check, read)
        })
    }

    /// The small Mac, holding `names`, and the dock that `dock` makes, given what adding needs from the small Mac.
    fn make(
        label: &str,
        names: &[&str],
        dock: impl FnOnce(Flow, StandIn, Box<dyn Fn() -> Tools + Send + Sync>) -> Arc<Dock>,
    ) -> Bench {
        let mac = TempFolder::new(label);
        let data = TempFolder::new(&format!("{label}-data"));
        for name in ["home", "disk"] {
            std::fs::create_dir(mac.path().join(name)).unwrap();
        }
        let home = std::fs::canonicalize(mac.path().join("home")).unwrap();
        let disk = std::fs::canonicalize(mac.path().join("disk")).unwrap();
        let mut stored = Repositories::load(data.path(), false);
        for name in names {
            let folder = disk.join(name);
            std::fs::create_dir(&folder).unwrap();
            stored.add(folder).unwrap();
        }
        let screen = Arc::new(Screen::default());
        let flow = Flow::new(Repositories::load(data.path(), false));
        let window = StandIn(Arc::clone(&screen));
        let small_mac = Box::new(move || {
            Tools::new(
                Search::this_mac(),
                Places::new(Some(home.clone()), vec![disk.clone()]),
                TIME_LIMIT,
            )
        });
        let dock = dock(flow, window, small_mac);
        Bench {
            mac,
            data,
            screen,
            dock,
        }
    }

    /// A folder that isn't a git repository, with a file in it.
    fn folder(&self, relative: &str) -> PathBuf {
        let path = self.mac.path().join("disk").join(relative);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("notes.txt"), "Some notes\n").unwrap();
        std::fs::canonicalize(path).unwrap()
    }

    /// Where the folder `relative` on the small Mac's disk is, there or not.
    fn on_disk(&self, relative: &str) -> PathBuf {
        std::fs::canonicalize(self.mac.path().join("disk"))
            .unwrap()
            .join(relative)
    }

    /// Runs git in the folder `relative` on the disk, for a test's setup, with the small Mac's home folder and a fixed
    /// author.
    fn git(&self, relative: &str, args: &[&str]) {
        let git = Git::find(&Search::this_mac(), None).expect("the tests need git on this Mac");
        let output = Command::new(git.program())
            .args(args)
            .current_dir(self.on_disk(relative))
            .env_clear()
            .env("HOME", self.mac.path().join("home"))
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "maintenance.auto")
            .env("GIT_CONFIG_VALUE_0", "false")
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?} in {relative}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// Sets up the folder `relative` as a repository on `branch`, with one commit.
    fn repository(&self, relative: &str, branch: &str) {
        self.git(relative, &["init", "--quiet", "-b", branch]);
        self.git(
            relative,
            &["commit", "--quiet", "--allow-empty", "-m", "First"],
        );
    }
}

fn name(text: &str) -> String {
    text.to_owned()
}

/// The id the File menu's ⌘O item sends when it is chosen.
fn add_item_id() -> &'static str {
    let file = MENUS
        .iter()
        .find(|menu| menu.title == "File")
        .expect("there is no File menu");
    let item = file
        .items
        .iter()
        .find(|item| item.key() == Some("⌘O"))
        .expect("the File menu has no ⌘O item");
    item.id()
        .expect("the ⌘O item is a standard macOS one, which the core never sees")
}

/// The id the Repository menu's item with `key` sends when it is chosen.
fn repository_item(key: &str) -> &'static str {
    let repository = MENUS
        .iter()
        .find(|menu| menu.title == "Repository")
        .expect("there is no Repository menu");
    repository
        .items
        .iter()
        .find(|item| item.key() == Some(key))
        .and_then(|item| item.id())
        .unwrap_or_else(|| panic!("the Repository menu has no {key} item of the app's own"))
}

const PLACE_KEYS: [&str; 5] = ["⌘1", "⌘2", "⌘3", "⌘4", "⌘5"];

#[test]
fn the_file_menus_command_o_item_opens_the_folder_chooser_once() {
    let bench = Bench::new("dock-menu");
    bench.dock.menu_item_chosen(add_item_id());
    assert_eq!(bench.screen.opened(), 1);
    assert!(
        bench.screen.last().choosing,
        "the window shows the chooser open"
    );

    // One chooser at a time.
    bench.dock.menu_item_chosen(add_item_id());
    bench.dock.add();
    assert_eq!(bench.screen.opened(), 1);

    // Other items aren't the dock's.
    bench.dock.menu_item_chosen("some-other-item");
    assert_eq!(bench.screen.opened(), 1);
    bench.screen.assert_in_order();
}

#[test]
fn a_chosen_folder_shows_as_busy_then_its_offer_and_accepting_adds_it() {
    let bench = Bench::new("dock-choose");
    let notes = bench.folder("notes");
    let before = snapshot(&notes);

    // Cancelling changes nothing, and the chooser can open again.
    bench.dock.add();
    bench.screen.answer(None);
    let view = bench.screen.last();
    assert!(!view.choosing);
    assert_eq!((view.busy, view.prompt), (None, None));
    assert!(view.repositories.is_empty());

    bench.dock.add();
    assert_eq!(bench.screen.opened(), 2);
    bench.screen.answer(Some(&notes));
    let offer = bench.screen.wait_for(|view| view.prompt.is_some());
    assert_eq!(
        offer.prompt,
        Some(Prompt::OfferInit {
            name: name("notes")
        })
    );
    assert_eq!(offer.busy, None);
    assert!(
        bench.screen.views().iter().any(|view| view.busy
            == Some(Busy {
                name: name("notes"),
                step: BusyStep::Adding,
            })),
        "the window showed the folder being added"
    );
    assert_eq!(snapshot(&notes), before);

    bench.dock.accept();
    let added = bench.screen.wait_for(|view| !view.repositories.is_empty());
    assert_eq!(added.repositories[0].name, "notes");
    assert_eq!(
        (added.open, added.busy, added.prompt),
        (Some(0), None, None)
    );
    assert!(notes.join(".git").is_dir(), "git was set up");
    assert!(
        bench.screen.views().iter().any(|view| view.busy
            == Some(Busy {
                name: name("notes"),
                step: BusyStep::SettingUp,
            })),
        "the window showed git being set up"
    );
    bench.screen.assert_in_order();
}

#[test]
fn a_chooser_that_closes_without_an_answer_counts_as_cancelled() {
    let bench = Bench::new("dock-unanswered");
    bench.dock.add();
    drop(bench.screen.chooser());
    assert!(!bench.screen.last().choosing);
    bench.dock.add();
    assert_eq!(bench.screen.opened(), 2, "the chooser opens again");
    bench.screen.assert_in_order();
}

/// BD-003 criterion 20: when macOS doesn't open the folder chooser, nothing is added, the message shows, on first run
/// and with repositories, and its action opens the chooser again.
#[test]
fn a_chooser_that_does_not_open_adds_nothing_and_its_message_opens_it_again() {
    for (label, names) in [
        ("dock-no-chooser-first-run", &[][..]),
        ("dock-no-chooser", &["notes"][..]),
    ] {
        let bench = Bench::holding(label, names);
        let before = bench.screen.opened();
        bench.dock.add();
        let chosen = bench.screen.chooser();
        chosen(Choice::DidntOpen);
        let view = bench.screen.last();
        assert_eq!(
            serde_json::to_value(&view.prompt).unwrap(),
            serde_json::json!({ "kind": "chooserDidntOpen" }),
            "{label}: the message shows"
        );
        assert!(!view.choosing, "{label}: the chooser counts as closed");
        assert_eq!(
            (view.repositories.len(), view.busy),
            (names.len(), None),
            "{label}: nothing is added"
        );

        // Its action closes the message and opens the chooser again.
        bench.dock.choose_another();
        assert_eq!(bench.screen.opened(), before + 2, "{label}: it opens again");
        let view = bench.screen.last();
        assert!(view.choosing && view.prompt.is_none(), "{label}: {view:?}");
        bench.screen.answer(None);
        assert_eq!(bench.screen.last().repositories.len(), names.len());
        bench.screen.assert_in_order();
    }
}

#[test]
fn a_check_that_stops_unexpectedly_ends_with_a_message_and_the_dock_still_works() {
    fn broken() -> Tools {
        panic!("a stand-in for a check that stops unexpectedly")
    }
    let bench = Bench::with_tools("dock-stopped", Some(broken));
    let notes = bench.folder("notes");
    bench.dock.add();
    bench.screen.answer(Some(&notes));
    let view = bench
        .screen
        .wait_for(|view| view.busy.is_none() && view.prompt.is_some());
    assert!(
        matches!(&view.prompt, Some(Prompt::Failed { name, .. }) if name == "notes"),
        "{view:?}"
    );
    assert!(view.repositories.is_empty());
    bench.dock.add();
    assert_eq!(bench.screen.opened(), 2, "the chooser opens again");
    bench.screen.assert_in_order();
}

#[test]
fn a_dropped_folder_is_checked_and_its_offer_can_be_left() {
    let bench = Bench::new("dock-drop");
    let notes = bench.folder("notes");
    let other = bench.folder("other");
    let before = snapshot(&notes);

    bench.dock.window_dropped(vec![notes.clone(), other]);
    bench.dock.dropped();
    assert_eq!(bench.screen.last().prompt, Some(Prompt::SeveralFolders));

    bench.dock.window_dropped(vec![notes.clone()]);
    bench.dock.dropped();
    bench.screen.wait_for(|view| {
        view.prompt
            == Some(Prompt::OfferInit {
                name: name("notes"),
            })
    });
    bench.dock.leave();
    let view = bench.screen.last();
    assert_eq!(view.prompt, None);
    assert!(view.repositories.is_empty());
    assert_eq!(snapshot(&notes), before);
    bench.screen.assert_in_order();
}

/// A mock app with the dock and its `add_dropped` command, and the app's main window.
fn mock_dock_app(dock: &Arc<Dock>) -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
    let app = mock_builder()
        .invoke_handler(tauri::generate_handler![e6_code::dock::add_dropped])
        .build(mock_context(noop_assets()))
        .expect("the mock app doesn't build");
    app.manage(Arc::clone(dock));
    let main = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("the mock window doesn't build");
    (app, main)
}

/// The page in `window` calls `command` with `args`.
fn page_sends(window: &WebviewWindow<MockRuntime>, command: &str, args: serde_json::Value) {
    let request = InvokeRequest {
        cmd: command.to_owned(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: "tauri://localhost".parse().unwrap(),
        body: InvokeBody::Json(args),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_owned(),
    };
    if let Err(err) = get_ipc_response(window, request) {
        panic!("{command} failed: {err}");
    }
}

/// macOS tells the app about a drag over `window`, as Tauri passes it on.
fn drag(window: &WebviewWindow<MockRuntime>, event: DragDropEvent) {
    e6_code::dock::window_event(&window.as_ref().window(), &WindowEvent::DragDrop(event));
}

fn at_the_drop_zone() -> PhysicalPosition<f64> {
    PhysicalPosition::new(400.0, 300.0)
}

#[test]
fn a_page_that_names_a_folder_no_one_dropped_changes_nothing() {
    let bench = Bench::new("dock-unasked");
    let notes = bench.folder("notes");
    let before = snapshot(&notes);
    let (_app, main) = mock_dock_app(&bench.dock);

    // A script in the page sends a folder that was never dropped on the window.
    page_sends(
        &main,
        "add_dropped",
        serde_json::json!({ "paths": [notes] }),
    );
    let shown = bench.dock.current();
    assert_eq!(shown.revision, 0, "the dock changed: {:?}", shown.view);
    assert_eq!((shown.view.busy, shown.view.prompt), (None, None));
    assert!(
        bench.screen.views().is_empty(),
        "the window was shown a change"
    );

    // So there is no offer to accept either.
    bench.dock.accept();
    std::thread::sleep(Duration::from_millis(200));
    for view in bench.screen.views() {
        assert_eq!((&view.busy, &view.prompt), (&None, &None), "{view:?}");
        assert!(view.repositories.is_empty());
    }
    assert!(!notes.join(".git").exists(), "git was set up in notes");
    assert_eq!(snapshot(&notes), before);
}

#[test]
fn only_a_drop_on_the_main_window_is_added_and_only_once() {
    let bench = Bench::new("dock-window-drop");
    let notes = bench.folder("notes");
    let other = bench.folder("other");
    let (app, main) = mock_dock_app(&bench.dock);
    let second = WebviewWindowBuilder::new(&app, "second", WebviewUrl::default())
        .build()
        .expect("the mock window doesn't build");

    // A drop on another window, and a drag that enters the main window but isn't dropped, aren't drops on the dock.
    drag(
        &second,
        DragDropEvent::Drop {
            paths: vec![notes.clone()],
            position: at_the_drop_zone(),
        },
    );
    drag(
        &main,
        DragDropEvent::Enter {
            paths: vec![notes.clone()],
            position: at_the_drop_zone(),
        },
    );
    page_sends(&main, "add_dropped", serde_json::json!({}));
    assert_eq!(bench.dock.current().revision, 0, "something was added");

    // A drop on the main window is checked, whatever folder the page names.
    drag(
        &main,
        DragDropEvent::Drop {
            paths: vec![notes.clone()],
            position: at_the_drop_zone(),
        },
    );
    page_sends(
        &main,
        "add_dropped",
        serde_json::json!({ "paths": [other] }),
    );
    let offer = bench.screen.wait_for(|view| view.prompt.is_some());
    assert_eq!(
        offer.prompt,
        Some(Prompt::OfferInit {
            name: name("notes")
        })
    );
    bench.dock.leave();

    // Sent again, the command finds no drop: each drop is added once.
    let left = bench.dock.current().revision;
    page_sends(&main, "add_dropped", serde_json::json!({}));
    assert_eq!(
        bench.dock.current().revision,
        left,
        "the drop was used again"
    );
    bench.screen.assert_in_order();
}

#[test]
fn the_already_message_opens_the_repository_and_a_click_opens_another() {
    let bench = Bench::new("dock-open");
    for folder in ["first", "second"] {
        let path = bench.folder(folder);
        bench.dock.add();
        bench.screen.answer(Some(&path));
        bench.screen.wait_for(|view| view.prompt.is_some());
        bench.dock.accept();
        bench
            .screen
            .wait_for(|view| view.repositories.iter().any(|item| item.name == folder));
    }
    assert_eq!(bench.screen.last().open, Some(1));

    bench.dock.open(0);
    assert_eq!(bench.screen.last().open, Some(0));

    let second = bench.folder("second");
    bench.dock.add();
    bench.screen.answer(Some(&second));
    bench.screen.wait_for(|view| {
        view.prompt
            == Some(Prompt::Already {
                name: name("second"),
            })
    });
    bench.dock.open_it();
    let view = bench.screen.last();
    assert_eq!((view.open, view.prompt), (Some(1), None));
    assert_eq!(view.repositories.len(), 2);

    // "Choose another folder" closes the message and opens the chooser.
    bench.dock.choose_another();
    assert_eq!(bench.screen.opened(), 4);
    bench.screen.answer(None);
    bench.screen.assert_in_order();
}

#[test]
fn the_window_reads_the_view_with_the_last_revision_shown() {
    let bench = Bench::new("dock-current");
    let first = bench.dock.current();
    assert!(first.view.repositories.is_empty());
    bench.dock.add();
    let current = bench.dock.current();
    let shown = bench.screen.seen().shown.last().map(|shown| shown.revision);
    assert_eq!(Some(current.revision), shown);
    assert!(current.revision > first.revision);
    assert!(current.view.choosing);
    assert_eq!(
        serde_json::to_value(&current).unwrap()["revision"],
        serde_json::json!(current.revision),
        "the window gets the revision beside the view"
    );
    assert_eq!(
        serde_json::to_value(&current).unwrap()["choosing"],
        serde_json::json!(true)
    );
    bench.screen.answer(None);
}

/// BD-004 criterion 4: ⌃⌘↑ and ⌃⌘↓ open the previous and the next repository in the dock, which is kept as BD-003 keeps
/// a click. "Previous" does nothing while the first repository is open, and "next" while the last is.
#[test]
fn previous_and_next_open_the_neighbours_and_stop_at_the_ends() {
    let bench = Bench::holding("dock-neighbours", &["first", "second", "third"]);
    let (previous, next) = (repository_item("⌃⌘↑"), repository_item("⌃⌘↓"));
    let start = bench.dock.current();
    assert_eq!(start.view.open, Some(2));

    bench.dock.menu_item_chosen(next);
    assert_eq!(
        bench.dock.current().revision,
        start.revision,
        "next changed the dock while the last repository was open"
    );
    bench.dock.menu_item_chosen(previous);
    assert_eq!(bench.screen.last().open, Some(1));
    bench.dock.menu_item_chosen(previous);
    assert_eq!(bench.screen.last().open, Some(0));
    let first = bench.dock.current().revision;
    bench.dock.menu_item_chosen(previous);
    assert_eq!(
        bench.dock.current().revision,
        first,
        "previous changed the dock while the first repository was open"
    );
    bench.dock.menu_item_chosen(next);
    assert_eq!(bench.screen.last().open, Some(1));
    assert_eq!(bench.screen.views().len(), 3);
    bench.screen.assert_in_order();
    assert_eq!(
        Repositories::load(bench.data.path(), false).open(),
        Some(1),
        "the open repository wasn't kept"
    );
}

/// BD-004 criterion 4: with one repository, or none, both are off, and their shortcuts change nothing.
#[test]
fn with_one_repository_or_none_previous_and_next_change_nothing() {
    for names in [&[][..], &["only"][..]] {
        let bench = Bench::holding(&format!("dock-ends-{}", names.len()), names);
        let start = bench.dock.current();
        for key in ["⌃⌘↑", "⌃⌘↓"] {
            bench.dock.menu_item_chosen(repository_item(key));
        }
        assert_eq!(bench.dock.current().revision, start.revision, "{names:?}");
        assert_eq!(bench.screen.views(), Vec::<View>::new(), "{names:?}");
    }
}

/// BD-004 criterion 4: ⌘1 to ⌘5 go to the open repository's five places, in order, and leave the dock as it is. With
/// no repository they are off, and do nothing.
#[test]
fn the_place_items_go_to_their_place_only_with_a_repository_open() {
    let none = Bench::holding("dock-places-none", &[]);
    for key in PLACE_KEYS {
        none.dock.menu_item_chosen(repository_item(key));
    }
    assert_eq!(none.screen.seen().places, []);

    let one = Bench::holding("dock-places", &["only"]);
    for key in PLACE_KEYS {
        one.dock.menu_item_chosen(repository_item(key));
    }
    assert_eq!(
        one.screen.seen().places,
        [
            Place::Overview,
            Place::PullRequests,
            Place::Code,
            Place::AgentsAtWork,
            Place::Branches,
        ]
    );
    assert_eq!(
        one.screen.views(),
        Vec::<View>::new(),
        "going to a place changed the dock"
    );
}

/// Decision 0007: while a dialog shows, the Repository items stay on but do nothing, as "Settings…" waits for the
/// dialog (BD-005): the dialog is answered first, and the dock under it is out of reach. Once it goes they act again.
#[test]
fn while_a_dialog_shows_the_repository_items_do_nothing() {
    let bench = Bench::holding("dock-dialog", &["first", "second", "third"]);
    let notes = bench.folder("notes");
    bench.dock.add();
    bench.screen.answer(Some(&notes));
    bench
        .screen
        .wait_for(|view| view.busy.is_none() && view.prompt.is_some());
    let before = bench.dock.current();
    assert_eq!(before.view.open, Some(2));

    for key in ["⌃⌘↑", "⌃⌘↓"].into_iter().chain(PLACE_KEYS) {
        bench.dock.menu_item_chosen(repository_item(key));
    }
    assert_eq!(
        bench.dock.current().revision,
        before.revision,
        "the dock changed under the dialog"
    );
    assert_eq!(
        bench.screen.seen().places,
        [],
        "a place was chosen under the dialog"
    );

    bench.dock.leave();
    bench.dock.menu_item_chosen(repository_item("⌃⌘↑"));
    assert_eq!(bench.screen.last().open, Some(1));
    bench.dock.menu_item_chosen(repository_item("⌘2"));
    assert_eq!(bench.screen.seen().places, [Place::PullRequests]);
    bench.screen.assert_in_order();
}

/// What BD-007 gives a change made outside the app to show, while the window has focus.
const FIVE_SECONDS: Duration = Duration::from_secs(5);

/// How long a test waits to see that nothing is read.
const QUIET: Duration = Duration::from_millis(300);

/// How long a test waits for a read that should come.
const PATIENCE: Duration = Duration::from_secs(30);

/// A clock the test moves on by hand, so a test times the rounds of reading without waiting for them. The dock's
/// reader waits on it between rounds.
#[derive(Clone, Default)]
struct TestClock(Arc<(Mutex<Ticks>, Condvar)>);

#[derive(Default)]
struct Ticks {
    now: Duration,
    /// How many times the reader has begun to wait.
    waits: usize,
}

impl Clock for TestClock {
    fn wait(&self, period: Duration) {
        let (ticks, moved) = &*self.0;
        let mut ticks = ticks.lock().unwrap();
        let until = ticks.now + period;
        ticks.waits += 1;
        moved.notify_all();
        while ticks.now < until {
            ticks = moved.wait(ticks).unwrap();
        }
    }
}

impl TestClock {
    /// Has `dock` keep reading on a new test clock, and waits until its reader waits on it.
    fn start(dock: &Dock) -> TestClock {
        let clock = TestClock::default();
        dock.keep_reading(clock.clone());
        clock.wait_for_waits(1);
        clock
    }

    /// Waits until the reader has begun to wait `count` times in all.
    fn wait_for_waits(&self, count: usize) {
        let (ticks, moved) = &*self.0;
        let deadline = Instant::now() + PATIENCE;
        let mut ticks = ticks.lock().unwrap();
        while ticks.waits < count {
            let left = deadline
                .checked_duration_since(Instant::now())
                .expect("the reader never waited on the clock");
            ticks = moved.wait_timeout(ticks, left).unwrap().0;
        }
    }

    /// Moves the clock on by `by`, and waits until the reader waits again: a round that was due has begun.
    fn advance(&self, by: Duration) {
        let waits = {
            let (ticks, moved) = &*self.0;
            let mut ticks = ticks.lock().unwrap();
            ticks.now += by;
            moved.notify_all();
            ticks.waits
        };
        self.wait_for_waits(waits + 1);
    }
}

/// What a stand-in reader reads: each repository's branch, by its folder's name, which a test changes as git would.
#[derive(Clone, Default)]
struct Branches(Arc<Mutex<HashMap<String, String>>>);

impl Branches {
    fn with(branches: &[(&str, &str)]) -> Branches {
        let held = Branches::default();
        for (name, branch) in branches {
            held.set(name, branch);
        }
        held
    }

    fn set(&self, name: &str, branch: &str) {
        self.0
            .lock()
            .unwrap()
            .insert(name.to_owned(), branch.to_owned());
    }

    /// The repository in `folder` read: its branch, or no information for a name it doesn't hold.
    fn read(&self, folder: &Path) -> Reading {
        let branch = self.0.lock().unwrap().get(name_of(folder)).cloned();
        Reading::Read(
            branch.map(|branch| Info {
                branch,
                remote: None,
            }),
            branch::Seen::default(),
        )
    }
}

fn name_of(folder: &Path) -> &str {
    folder.file_name().unwrap().to_str().unwrap()
}

/// The dock item named `name` in `view`.
fn item<'a>(view: &'a View, name: &str) -> &'a Item {
    view.repositories
        .iter()
        .find(|item| item.name == name)
        .unwrap_or_else(|| panic!("the dock has no item {name}"))
}

fn branch_of<'a>(view: &'a View, name: &str) -> Option<&'a str> {
    item(view, name).branch.as_deref()
}

fn remote_of<'a>(view: &'a View, name: &str) -> Option<&'a str> {
    item(view, name).remote.as_ref().map(Remote::as_str)
}

/// The names of the repositories read until `reads` has been quiet a moment, at least one read for each of `names`.
fn reads_of(reads: &mpsc::Receiver<String>, names: &[&str]) -> Vec<String> {
    let mut read = Vec::new();
    while !names.iter().all(|name| read.iter().any(|one| one == name)) {
        read.push(
            reads
                .recv_timeout(PATIENCE)
                .unwrap_or_else(|_| panic!("only {read:?} were read, not all of {names:?}")),
        );
    }
    while let Ok(name) = reads.recv_timeout(QUIET) {
        read.push(name);
    }
    read
}

/// BD-007 criterion 1, read with the installed git: each dock item shows its repository's branch, and the open
/// one's remote, and a branch switched outside the app shows within 5 seconds while the window has focus.
#[test]
fn each_item_shows_its_branch_and_a_switch_outside_shows_within_five_seconds() {
    let bench = Bench::holding("dock-branch", &["docs-site", "notes"]);
    bench.repository("docs-site", "main");
    bench.git(
        "docs-site",
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/acme/docs-site.git",
        ],
    );
    bench.git("notes", &["init", "--quiet", "-b", "trunk"]);
    let clock = TestClock::start(&bench.dock);
    bench.dock.read_all();
    let view = bench.screen.wait_for(|view| {
        branch_of(view, "docs-site") == Some("main") && branch_of(view, "notes") == Some("trunk")
    });
    assert_eq!(remote_of(&view, "docs-site"), Some("acme/docs-site"));
    assert_eq!(remote_of(&view, "notes"), None);

    bench.git("docs-site", &["switch", "--quiet", "-c", "feature"]);
    clock.advance(FIVE_SECONDS);
    bench
        .screen
        .wait_for(|view| branch_of(view, "docs-site") == Some("feature"));
    bench.screen.assert_in_order();
}

/// BD-007 criterion 1, on a test clock: nothing is read until the clock moves; within 5 seconds each repository is
/// read while the window has focus; without focus, none is.
#[test]
fn the_repositories_are_read_within_five_seconds_only_while_the_window_has_focus() {
    let (sent, reads) = mpsc::channel();
    let branches = Branches::with(&[("first", "main"), ("second", "main")]);
    let reader = {
        let branches = branches.clone();
        move |_: &Tools, folder: &Path, _: &branch::Seen| {
            let _ = sent.send(name_of(folder).to_owned());
            branches.read(folder)
        }
    };
    let bench = Bench::reading("dock-rounds", &["first", "second"], reader);
    let clock = TestClock::start(&bench.dock);
    assert_eq!(
        reads.recv_timeout(QUIET),
        Err(RecvTimeoutError::Timeout),
        "a repository was read before the clock moved"
    );

    clock.advance(FIVE_SECONDS);
    reads_of(&reads, &["first", "second"]);
    bench.screen.wait_for(|view| {
        branch_of(view, "first") == Some("main") && branch_of(view, "second") == Some("main")
    });

    bench.dock.window_focused(false);
    clock.advance(FIVE_SECONDS * 2);
    assert_eq!(
        reads.recv_timeout(QUIET),
        Err(RecvTimeoutError::Timeout),
        "a repository was read while the window had no focus"
    );

    bench.dock.window_focused(true);
    branches.set("second", "next");
    clock.advance(FIVE_SECONDS);
    reads_of(&reads, &["first", "second"]);
    bench
        .screen
        .wait_for(|view| branch_of(view, "second") == Some("next"));
}

/// BD-007 criterion 1, with the installed git and no rounds: when the window gets focus, each repository is read in
/// full, so a change its git data doesn't show, here a rule added to the user's own git settings, shows too.
#[test]
fn a_read_at_focus_shows_a_change_in_the_users_own_git_settings() {
    let bench = Bench::holding("dock-focus-settings", &["docs-site"]);
    bench.repository("docs-site", "main");
    bench.git(
        "docs-site",
        &["remote", "add", "origin", "gh:acme/docs-site"],
    );
    bench.dock.read_all();
    bench
        .screen
        .wait_for(|view| remote_of(view, "docs-site") == Some("gh/acme/docs-site"));

    let settings = "[url \"https://github.com/\"]\n\tinsteadOf = gh:\n";
    std::fs::write(bench.mac.path().join("home/.gitconfig"), settings).unwrap();
    bench.dock.read_all();
    bench
        .screen
        .wait_for(|view| remote_of(view, "docs-site") == Some("acme/docs-site"));
    bench.screen.assert_in_order();
}

/// BD-007 criterion 1 (ENG-458), with the installed git: the window gets focus while a round's read of a repository
/// is still running. Once that read ends, the repository is read again in full, so a change the round doesn't look at,
/// here a rule added to the user's own git settings, shows with no round of reading.
#[test]
fn a_focus_while_a_rounds_read_runs_reads_the_repository_in_full_once_that_read_ends() {
    // For each read, whether it was in full: with nothing seen before.
    let (sent, reads) = mpsc::channel();
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let reader = {
        let gate = Arc::clone(&gate);
        move |tools: &Tools, folder: &Path, seen: &branch::Seen| {
            let in_full = *seen == branch::Seen::default();
            let _ = sent.send(in_full);
            if !in_full {
                let (open, opened) = &*gate;
                drop(opened.wait_while(open.lock().unwrap(), |open| !*open));
            }
            adding::read(tools, folder, seen)
        }
    };
    let bench = Bench::reading("dock-focus-during-round", &["docs-site"], reader);
    bench.repository("docs-site", "main");
    bench.git(
        "docs-site",
        &["remote", "add", "origin", "gh:acme/docs-site"],
    );
    let clock = TestClock::start(&bench.dock);
    bench.dock.read_all();
    assert_eq!(reads.recv_timeout(PATIENCE), Ok(true), "not read at start");
    bench
        .screen
        .wait_for(|view| remote_of(view, "docs-site") == Some("gh/acme/docs-site"));

    clock.advance(FIVE_SECONDS);
    assert_eq!(
        reads.recv_timeout(PATIENCE),
        Ok(false),
        "not read in a round on the clock"
    );
    let settings = "[url \"https://github.com/\"]\n\tinsteadOf = gh:\n";
    std::fs::write(bench.mac.path().join("home/.gitconfig"), settings).unwrap();
    bench.dock.read_all();
    let (open, opened) = &*gate;
    *open.lock().unwrap() = true;
    opened.notify_all();
    assert_eq!(
        reads.recv_timeout(Duration::from_secs(5)),
        Ok(true),
        "the read in full that the focus asked for was lost while the round's read ran"
    );
    bench
        .screen
        .wait_for(|view| remote_of(view, "docs-site") == Some("acme/docs-site"));
    assert_eq!(
        reads.recv_timeout(QUIET),
        Err(RecvTimeoutError::Timeout),
        "read again more than once after the focus"
    );
    bench.screen.assert_in_order();
}

/// BD-007 criterion 7: while one repository's read hangs and another's fails, a click still opens a repository, the
/// others show their branches and follow a change, and the one that hangs is never read twice at once.
#[test]
fn a_slow_or_failing_repository_holds_up_no_other() {
    let branches = Branches::with(&[
        ("slow", "slow-branch"),
        ("first", "main"),
        ("second", "main"),
    ]);
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    // How many reads of the slow repository run now, and the most that ran at once.
    let slow_reads = Arc::new((AtomicUsize::new(0), AtomicUsize::new(0)));
    let reader = {
        let (branches, gate, slow_reads) =
            (branches.clone(), Arc::clone(&gate), Arc::clone(&slow_reads));
        move |_: &Tools, folder: &Path, _: &branch::Seen| match name_of(folder) {
            "broken" => Reading::Read(None, branch::Seen::default()),
            "slow" => {
                let now = slow_reads.0.fetch_add(1, SeqCst) + 1;
                slow_reads.1.fetch_max(now, SeqCst);
                let (open, opened) = &*gate;
                drop(opened.wait_while(open.lock().unwrap(), |open| !*open));
                slow_reads.0.fetch_sub(1, SeqCst);
                branches.read(folder)
            }
            _ => branches.read(folder),
        }
    };
    let bench = Bench::reading("dock-slow", &["slow", "broken", "first", "second"], reader);
    let clock = TestClock::start(&bench.dock);
    bench.dock.read_all();
    bench.screen.wait_for(|view| {
        branch_of(view, "first") == Some("main") && branch_of(view, "second") == Some("main")
    });

    bench.dock.open(0);
    assert_eq!(
        bench.screen.last().open,
        Some(0),
        "a click waited on the slow repository"
    );

    branches.set("first", "next");
    for _ in 0..3 {
        clock.advance(FIVE_SECONDS);
    }
    let view = bench
        .screen
        .wait_for(|view| branch_of(view, "first") == Some("next"));
    assert_eq!(
        (branch_of(&view, "slow"), branch_of(&view, "broken")),
        (None, None)
    );
    assert_eq!(
        item(&view, "broken").folder,
        Presence::Found,
        "a read that failed said the folder is gone"
    );

    let (open, opened) = &*gate;
    *open.lock().unwrap() = true;
    opened.notify_all();
    bench
        .screen
        .wait_for(|view| branch_of(view, "slow") == Some("slow-branch"));
    assert_eq!(
        slow_reads.1.load(SeqCst),
        1,
        "the slow repository was read twice at once"
    );
    bench.screen.assert_in_order();
}

/// BD-007 criterion 11, with the installed git and the clock still: a missing or refused folder shows its state and
/// no branch or remote; once it is back, its branch returns at BD-006's next folder check, or at BD-007's next read
/// with no folder check, whichever comes first.
#[test]
fn a_folder_that_is_back_shows_its_branch_at_the_next_check_or_read() {
    let bench = Bench::holding("dock-back", &["docs-site", "notes"]);
    bench.repository("docs-site", "main");
    bench.git(
        "docs-site",
        &[
            "remote",
            "add",
            "origin",
            "git@github.com:acme/docs-site.git",
        ],
    );
    bench.repository("notes", "trunk");
    let clock = TestClock::start(&bench.dock);
    bench.dock.read_all();
    bench.screen.wait_for(|view| {
        remote_of(view, "docs-site") == Some("acme/docs-site")
            && branch_of(view, "notes") == Some("trunk")
    });

    let (docs, away) = (bench.on_disk("docs-site"), bench.on_disk("docs-site-away"));
    std::fs::rename(&docs, &away).unwrap();
    bench.dock.check_folders();
    let view = bench.dock.current().view;
    let docs_site = item(&view, "docs-site");
    assert_eq!(
        (
            docs_site.folder,
            docs_site.branch.as_deref(),
            docs_site.remote.as_ref()
        ),
        (Presence::Missing, None, None)
    );
    std::fs::rename(&away, &docs).unwrap();
    bench.dock.check_folders();
    let view = bench.screen.wait_for(|view| {
        item(view, "docs-site").folder == Presence::Found
            && branch_of(view, "docs-site") == Some("main")
    });
    assert_eq!(remote_of(&view, "docs-site"), Some("acme/docs-site"));

    let notes = bench.on_disk("notes");
    std::fs::set_permissions(&notes, std::fs::Permissions::from_mode(0o000)).unwrap();
    bench.dock.check_folders();
    let view = bench.dock.current().view;
    std::fs::set_permissions(&notes, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        (item(&view, "notes").folder, branch_of(&view, "notes")),
        (Presence::Refused, None)
    );
    clock.advance(FIVE_SECONDS);
    bench.screen.wait_for(|view| {
        item(view, "notes").folder == Presence::Found && branch_of(view, "notes") == Some("trunk")
    });
    bench.screen.assert_in_order();
}

/// BD-007 criterion 11, with the installed git and the clock still: a folder missing since launch has never been read,
/// so it has no branch to keep. Once it is back, BD-006's next folder check reads it, and its branch shows with no
/// round of reading. At launch, a read of a missing folder changes nothing, so the test makes none.
#[test]
fn a_folder_missing_since_launch_shows_its_branch_at_the_check_that_finds_it_back() {
    let bench = Bench::holding("dock-back-since-launch", &["docs-site"]);
    bench.repository("docs-site", "main");
    let (docs, away) = (bench.on_disk("docs-site"), bench.on_disk("docs-site-away"));
    std::fs::rename(&docs, &away).unwrap();
    let _clock = TestClock::start(&bench.dock);
    bench.dock.check_folders();
    let view = bench.dock.current().view;
    assert_eq!(
        (
            item(&view, "docs-site").folder,
            branch_of(&view, "docs-site")
        ),
        (Presence::Missing, None)
    );

    std::fs::rename(&away, &docs).unwrap();
    bench.dock.check_folders();
    bench.screen.wait_for(|view| {
        item(view, "docs-site").folder == Presence::Found
            && branch_of(view, "docs-site") == Some("main")
    });
    bench.screen.assert_in_order();
}

/// BD-007 criterion 1: a repository just added shows its branch, with no wait for the clock.
#[test]
fn a_repository_just_added_shows_its_branch() {
    let bench = Bench::new("dock-added-branch");
    let folder = bench.folder("docs-site");
    bench.repository("docs-site", "main");
    bench.dock.add();
    bench.screen.answer(Some(&folder));
    bench.screen.wait_for(|view| {
        view.repositories
            .iter()
            .any(|item| item.name == "docs-site" && item.branch.as_deref() == Some("main"))
    });
}

/// BD-007: the page gets each item's branch line and remote, or null for none.
#[test]
fn each_item_gives_the_page_its_branch_and_remote_or_null() {
    let bench = Bench::holding("dock-item-keys", &["docs-site", "plain"]);
    bench.repository("docs-site", "main");
    bench.git(
        "docs-site",
        &[
            "remote",
            "add",
            "origin",
            "ssh://git@git.example.com/team/docs-site.git",
        ],
    );
    bench.dock.read_all();
    bench
        .screen
        .wait_for(|view| branch_of(view, "docs-site") == Some("main"));
    let page = serde_json::to_value(bench.dock.current()).unwrap();
    let items = page["repositories"].as_array().unwrap();
    assert_eq!(
        (&items[0]["branch"], &items[0]["remote"]),
        (
            &serde_json::json!("main"),
            &serde_json::json!("git.example.com/team/docs-site")
        )
    );
    for key in ["branch", "remote"] {
        assert_eq!(
            items[1].get(key),
            Some(&serde_json::Value::Null),
            "the page gets no {key} key for a folder with no repository"
        );
    }
}
