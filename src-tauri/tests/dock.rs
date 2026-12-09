//! Checks the dock's side in the core (BD-003, criterion 13 and "The window stays usable"): the ⌘O menu item and the
//! buttons open the folder chooser, its answer starts the check on another thread, and the window is shown each change,
//! in order. The window here is a stand-in that records what it was asked to do. BD-004 adds the Repository menu: the
//! previous and the next repository, and the five places.

mod common;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use common::{TempFolder, snapshot};
use e6_code::adding::{Busy, BusyStep, Flow, Prompt, Tools, View};
use e6_code::dock::{Actions, Choice, Chosen, Confirmed, Dock, Shown, Window};
use e6_code::folder::Places;
use e6_code::git::{Search, TIME_LIMIT};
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
        let dock = match tools {
            Some(tools) => Dock::new(flow, window, tools),
            None => Dock::new(flow, window, move || {
                Tools::new(
                    Search::this_mac(),
                    Places::new(Some(home.clone()), vec![disk.clone()]),
                    TIME_LIMIT,
                )
            }),
        };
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
