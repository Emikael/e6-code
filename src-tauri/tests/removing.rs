//! Checks removing a repository in the core (BD-006): both entry points, the menu bar's Repository menu and the dock
//! item's menu, ask for the confirmation and remove only on Remove; the folders are checked at start, when the window
//! gets focus and when an item or its menu opens; and a missing or refused folder shows as such. The window here is a
//! stand-in that records what it was asked to do and answers the confirmation as the test says.

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, mpsc};
use std::time::{Duration, Instant};

use common::{TempFolder, snapshot};
use e6_code::adding::{self, Flow, Removed, Tools, View};
use e6_code::dock::{Actions, Chosen, Confirmed, Dock, Shown, Window, actions};
use e6_code::folder::{Places, Presence};
use e6_code::git::{Git, Search, TIME_LIMIT};
use e6_code::menu::{
    Action, DOCK_REMOVE, DOCK_SHOW_IN_FINDER, NEXT_REPOSITORY, PREVIOUS_REPOSITORY, Place,
    REMOVE_REPOSITORY, SHOW_IN_FINDER,
};
use e6_code::repositories::{Colour, REPOSITORIES_FILE, Repositories};
use e6_code::worktree::{Base, Filter, FilterKey, Made, Request, Stop, Worktrees};

/// What the stand-in window was asked to do.
#[derive(Default)]
struct Seen {
    shown: Vec<Shown>,
    /// The names the confirmation was shown for, with its answers while unanswered.
    asked: Vec<String>,
    answers: Vec<Confirmed>,
    not_removed: Vec<String>,
    in_finder: Vec<PathBuf>,
    menus: Vec<Actions>,
    /// The number of each dock item menu opened, in order.
    menu_numbers: Vec<u64>,
}

#[derive(Clone, Default)]
struct StandIn(Arc<Mutex<Seen>>);

impl StandIn {
    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.0.lock().unwrap()
    }

    fn last(&self) -> View {
        self.seen().shown.last().expect("never shown").view.clone()
    }

    /// The id of `item` in the dock item menu that opened last.
    fn in_last_menu(&self, item: &Action) -> String {
        let menu = *self
            .seen()
            .menu_numbers
            .last()
            .expect("no item's menu opened");
        item.numbered(menu)
    }

    /// Answers the confirmation that shows: Remove when `remove`, Cancel otherwise.
    fn answer(&self, remove: bool) {
        let answer = self.seen().answers.pop().expect("no confirmation shows");
        answer(remove);
    }
}

impl Window for StandIn {
    fn choose_folder(&self, chosen: Chosen) {
        drop(chosen);
    }

    fn show(&self, shown: Shown) {
        self.seen().shown.push(shown);
    }

    /// Places are checked in `dock.rs`.
    fn go_to(&self, _place: Place) {}

    fn confirm_removal(&self, name: String, answer: Confirmed) {
        let mut seen = self.seen();
        seen.asked.push(name);
        seen.answers.push(answer);
    }

    fn tell_not_removed(&self, name: String) {
        self.seen().not_removed.push(name);
    }

    fn show_in_finder(&self, folder: PathBuf) {
        self.seen().in_finder.push(folder);
    }

    fn repository_menu(&self, actions: Actions, menu: u64) {
        let mut seen = self.seen();
        seen.menus.push(actions);
        seen.menu_numbers.push(menu);
    }
}

/// A dock with the repositories `names`, each a folder in a temporary folder, added in order; the last is open.
struct Bench {
    folders: TempFolder,
    data: TempFolder,
    window: StandIn,
    dock: Arc<Dock>,
}

impl Bench {
    fn new(label: &str, names: &[&str]) -> Bench {
        let folders = TempFolder::new(label);
        let data = TempFolder::new(&format!("{label}-data"));
        let mut list = Repositories::load(data.path(), false);
        for name in names {
            let folder = folders.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            list.add(std::fs::canonicalize(folder).unwrap()).unwrap();
        }
        let window = StandIn::default();
        let dock = Bench::dock(&data, &window);
        Bench {
            folders,
            data,
            window,
            dock,
        }
    }

    fn dock(data: &TempFolder, window: &StandIn) -> Arc<Dock> {
        let flow = Flow::new(Repositories::load(data.path(), false));
        Dock::new(flow, window.clone(), || {
            Tools::new(
                Search::this_mac(),
                Places::new(None, Vec::new()),
                TIME_LIMIT,
            )
        })
    }

    /// A dock on the same data and window, whose folders are checked by `check`.
    fn checking(
        &self,
        check: impl Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + Send + Sync + 'static,
    ) -> Arc<Dock> {
        let flow = Flow::new(Repositories::load(self.data.path(), false));
        Dock::checking(flow, self.window.clone(), Tools::this_mac, check)
    }

    fn folder(&self, name: &str) -> PathBuf {
        std::fs::canonicalize(self.folders.path())
            .unwrap()
            .join(name)
    }

    fn names(&self) -> Vec<String> {
        self.dock
            .current()
            .view
            .repositories
            .into_iter()
            .map(|item| item.name)
            .collect()
    }

    fn presences(&self) -> Vec<Presence> {
        self.dock
            .current()
            .view
            .repositories
            .into_iter()
            .map(|item| item.folder)
            .collect()
    }

    /// The app quits and starts again with the same data.
    fn restarted(&self) -> Vec<String> {
        let dock = Bench::dock(&self.data, &StandIn::default());
        dock.current()
            .view
            .repositories
            .into_iter()
            .map(|item| item.name)
            .collect()
    }
}

/// A folder check whose first call, or first call that looks at a given folder, waits to be let go once it has looked,
/// as a slow disk would.
struct Held {
    looked: mpsc::Receiver<()>,
    release: mpsc::Sender<()>,
}

impl Held {
    fn new() -> (
        Held,
        impl Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + Send + Sync + 'static,
    ) {
        Held::when(|_| true)
    }

    /// Holds the first check that looks at `folder`.
    fn of(
        folder: PathBuf,
    ) -> (
        Held,
        impl Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + Send + Sync + 'static,
    ) {
        Held::when(move |folders| folders.contains(&folder))
    }

    fn when(
        holds: impl Fn(&[PathBuf]) -> bool + Send + Sync + 'static,
    ) -> (
        Held,
        impl Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + Send + Sync + 'static,
    ) {
        let (looked, first_looked) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let gate = Mutex::new(Some((looked, released)));
        let check = move |folders: Vec<PathBuf>| {
            let held = holds(&folders);
            let found = adding::check(folders);
            let first = if held {
                gate.lock().unwrap().take()
            } else {
                None
            };
            if let Some((looked, released)) = first {
                looked.send(()).unwrap();
                let _ = released.recv_timeout(Duration::from_secs(10));
            }
            found
        };
        let held = Held {
            looked: first_looked,
            release,
        };
        (held, check)
    }

    /// Runs `work` on another thread until the first check has looked, and gives the thread.
    fn hold(&self, work: impl FnOnce() + Send + 'static) -> std::thread::JoinHandle<()> {
        let thread = std::thread::spawn(work);
        self.looked
            .recv_timeout(Duration::from_secs(10))
            .expect("the first check never looked");
        thread
    }

    /// Lets the first check end, and waits for its thread.
    fn let_go(&self, thread: std::thread::JoinHandle<()>) {
        let _ = self.release.send(());
        thread.join().unwrap();
    }
}

/// The name of the repository open in `dock`.
fn open_name(dock: &Dock) -> Option<String> {
    let view = dock.current().view;
    view.open.map(|index| view.repositories[index].name.clone())
}

/// Each click checks its item's folder on another thread, so the checks can end in any order.
#[test]
fn only_the_latest_click_on_an_item_opens_its_repository() {
    let bench = Bench::new("removing-latest-click", &["notes", "factory-app", "design"]);
    let (held, check) = Held::new();
    let dock = bench.checking(check);
    let earlier = {
        let dock = Arc::clone(&dock);
        held.hold(move || dock.open(0))
    };
    dock.open(1);
    held.let_go(earlier);
    assert_eq!(
        open_name(&dock).as_deref(),
        Some("factory-app"),
        "the earlier click, whose check ended last, opened its item"
    );
}

#[test]
fn a_removal_that_opens_another_repository_retires_an_earlier_click() {
    let bench = Bench::new(
        "removing-retired-click",
        &["notes", "factory-app", "design"],
    );
    let (held, check) = Held::new();
    let dock = bench.checking(check);
    let earlier = {
        let dock = Arc::clone(&dock);
        held.hold(move || dock.open(0))
    };
    dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    bench.window.answer(true);
    let after_removal = open_name(&dock);
    assert_ne!(after_removal.as_deref(), Some("design"));
    held.let_go(earlier);
    assert_eq!(
        open_name(&dock),
        after_removal,
        "the click from before the removal opened its item"
    );
}

#[test]
fn only_the_latest_right_click_opens_an_items_menu() {
    let bench = Bench::new("removing-latest-menu", &["notes", "factory-app"]);
    let (held, check) = Held::new();
    let dock = bench.checking(check);
    let earlier = {
        let dock = Arc::clone(&dock);
        held.hold(move || dock.repository_menu(0))
    };
    dock.repository_menu(1);
    held.let_go(earlier);
    assert_eq!(
        bench.window.seen().menus.len(),
        1,
        "the earlier right-click, whose check ended last, opened a menu"
    );
}

/// A folder can be slow to answer, as on a disk that sleeps or a share on the network. Opening an item, or its menu,
/// waits for its own folder only (decision 0006).
#[test]
fn an_item_and_its_menu_open_without_waiting_for_another_items_folder() {
    let bench = Bench::new("removing-own-folder", &["notes", "factory-app", "slow"]);
    let slow = bench.folder("slow");
    let waited = Arc::new(Mutex::new(false));
    let waits = Arc::clone(&waited);
    let dock = bench.checking(move |folders| {
        if folders.contains(&slow) {
            *waits.lock().unwrap() = true;
            std::thread::sleep(Duration::from_secs(2));
        }
        adding::check(folders)
    });
    dock.open(0);
    assert!(!*waited.lock().unwrap(), "opening notes waited for slow");
    assert_eq!(open_name(&dock).as_deref(), Some("notes"));
    dock.repository_menu(1);
    assert!(
        !*waited.lock().unwrap(),
        "factory-app's menu waited for slow"
    );
    assert_eq!(bench.window.seen().menus.len(), 1);
}

/// The click names its item by place, and the item is looked up again by its folder once the check ends: a removal
/// meanwhile moves it.
#[test]
fn a_click_opens_its_item_when_a_removal_moved_it_during_the_check() {
    let bench = Bench::new("removing-click-moved", &["notes", "factory-app", "design"]);
    let (held, check) = Held::of(bench.folder("factory-app"));
    let dock = bench.checking(check);
    let click = {
        let dock = Arc::clone(&dock);
        held.hold(move || dock.open(1))
    };
    dock.repository_menu(0);
    dock.menu_item_chosen(&bench.window.in_last_menu(&DOCK_REMOVE));
    bench.window.answer(true);
    held.let_go(click);
    assert_eq!(open_name(&dock).as_deref(), Some("factory-app"));
}

#[test]
fn a_right_click_opens_its_items_menu_when_a_removal_moved_it_during_the_check() {
    let bench = Bench::new("removing-menu-moved", &["notes", "factory-app", "design"]);
    let (held, check) = Held::of(bench.folder("factory-app"));
    let dock = bench.checking(check);
    dock.open(0);
    std::fs::remove_dir(bench.folder("factory-app")).unwrap();
    let right_click = {
        let dock = Arc::clone(&dock);
        held.hold(move || dock.repository_menu(1))
    };
    dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    bench.window.answer(true);
    held.let_go(right_click);
    assert_eq!(
        bench.window.seen().menus,
        [Actions {
            show_in_finder: false,
            folder_not_found: true,
            remove: true
        }],
        "the menu has factory-app's actions"
    );
    dock.menu_item_chosen(&bench.window.in_last_menu(&DOCK_REMOVE));
    assert_eq!(bench.window.seen().asked, ["notes", "factory-app"]);
}

/// A check that finds every folder as before doesn't show the dock again, whether it checks all or one.
#[test]
fn a_check_that_changes_nothing_shows_nothing() {
    let bench = Bench::new("removing-quiet-check", &["notes", "factory-app"]);
    let shown = || bench.window.seen().shown.len();
    let before = shown();
    bench.dock.check_folders();
    bench.dock.menu_item_chosen(SHOW_IN_FINDER.id);
    assert_eq!(shown(), before);
}

#[test]
fn checking_one_items_folder_keeps_what_was_found_for_the_others() {
    let bench = Bench::new("removing-keeps-others", &["notes", "factory-app"]);
    std::fs::remove_dir(bench.folder("notes")).unwrap();
    bench.dock.check_folders();
    bench.dock.open(1);
    bench.dock.repository_menu(1);
    assert_eq!(bench.presences(), [Presence::Missing, Presence::Found]);
}

/// Only the app's own dock item menus make these ids; one with no number, or a garbled one, is no menu's.
#[test]
fn a_dock_menu_choice_without_its_menus_number_does_nothing() {
    let bench = Bench::new("removing-bare-id", &["notes"]);
    bench.dock.repository_menu(0);
    let number = *bench.window.seen().menu_numbers.last().unwrap();
    for id in [
        DOCK_REMOVE.id.to_owned(),
        format!("{}:", DOCK_REMOVE.id),
        format!("{}:+{number}", DOCK_REMOVE.id),
        format!("{}:{number}x", DOCK_REMOVE.id),
        format!("{}{number}", DOCK_REMOVE.id),
    ] {
        bench.dock.menu_item_chosen(&id);
        assert!(bench.window.seen().asked.is_empty(), "{id} asked");
    }
    bench.dock.menu_item_chosen(&DOCK_REMOVE.numbered(number));
    assert_eq!(bench.window.seen().asked, ["notes"]);
}

/// Each click takes a number of its own, so of two clicks whose checks end in the order they began, the later opens.
#[test]
fn of_two_clicks_whose_checks_end_in_order_the_later_one_opens() {
    let bench = Bench::new(
        "removing-clicks-in-order",
        &["notes", "factory-app", "design"],
    );
    let (first, check_notes) = Held::of(bench.folder("notes"));
    let (second, check_factory) = Held::of(bench.folder("factory-app"));
    let notes = bench.folder("notes");
    let dock = bench.checking(move |folders: Vec<PathBuf>| {
        if folders.contains(&notes) {
            check_notes(folders)
        } else {
            check_factory(folders)
        }
    });
    let earlier = {
        let dock = Arc::clone(&dock);
        first.hold(move || dock.open(0))
    };
    let later = {
        let dock = Arc::clone(&dock);
        second.hold(move || dock.open(1))
    };
    first.let_go(earlier);
    second.let_go(later);
    assert_eq!(open_name(&dock).as_deref(), Some("factory-app"));
}

/// Show in Finder checks the open repository's folder only.
#[test]
fn show_in_finder_checks_only_its_own_folder() {
    let bench = Bench::new("removing-finder-own-folder", &["notes", "factory-app"]);
    let asked = Arc::new(Mutex::new(Vec::new()));
    let dock = {
        let asked = Arc::clone(&asked);
        bench.checking(move |folders: Vec<PathBuf>| {
            asked.lock().unwrap().push(folders.clone());
            adding::check(folders)
        })
    };
    dock.menu_item_chosen(SHOW_IN_FINDER.id);
    assert_eq!(*asked.lock().unwrap(), [vec![bench.folder("factory-app")]]);
}

/// A check's answer for a folder is dropped only for a later check of that folder: a later check of another folder
/// doesn't make it old.
#[test]
fn a_check_ending_after_a_later_check_of_another_folder_still_marks_its_own() {
    let bench = Bench::new("removing-numbers-per-folder", &["notes", "factory-app"]);
    std::fs::remove_dir(bench.folder("notes")).unwrap();
    let (held, check) = Held::of(bench.folder("notes"));
    let dock = bench.checking(check);
    let all = {
        let dock = Arc::clone(&dock);
        held.hold(move || dock.check_folders())
    };
    dock.open(1);
    held.let_go(all);
    let presences: Vec<Presence> = dock
        .current()
        .view
        .repositories
        .into_iter()
        .map(|item| item.folder)
        .collect();
    assert_eq!(presences, [Presence::Missing, Presence::Found]);
}

#[test]
fn the_repository_menus_remove_asks_first_and_cancel_changes_nothing() {
    let bench = Bench::new("removing-cancel", &["notes", "factory-app"]);
    let data_before = snapshot(bench.data.path());
    let before = bench.dock.current().view;
    bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    assert_eq!(
        bench.window.seen().asked,
        ["factory-app"],
        "the open one is named"
    );
    assert_eq!(
        bench.dock.current().view,
        before,
        "nothing changes before the answer"
    );
    bench.window.answer(false);
    assert_eq!(bench.dock.current().view, before);
    assert_eq!(snapshot(bench.data.path()), data_before);
}

#[test]
fn a_confirmation_closed_without_an_answer_counts_as_cancel() {
    let bench = Bench::new("removing-dropped", &["notes"]);
    bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    let answer = bench.window.seen().answers.pop().unwrap();
    drop(answer);
    assert_eq!(bench.names(), ["notes"]);
}

#[test]
fn remove_in_the_repository_menu_removes_the_open_one_and_opens_the_next() {
    let bench = Bench::new("removing-open", &["notes", "factory-app", "design"]);
    bench.dock.open(1);
    bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    bench.window.answer(true);
    let view = bench.window.last();
    assert_eq!(bench.names(), ["notes", "design"]);
    assert_eq!(view.open, Some(1), "the next one, design, opens");
    assert_eq!(
        view.removed,
        Some(Removed {
            serial: 1,
            name: "factory-app".to_owned()
        })
    );
    assert_eq!(bench.restarted(), ["notes", "design"]);
}

#[test]
fn remove_in_an_items_menu_removes_that_item_and_keeps_the_open_one() {
    let bench = Bench::new("removing-other", &["notes", "factory-app", "design"]);
    bench.dock.repository_menu(0);
    assert_eq!(
        bench.window.seen().menus,
        [Actions {
            show_in_finder: true,
            folder_not_found: false,
            remove: true
        }]
    );
    bench
        .dock
        .menu_item_chosen(&bench.window.in_last_menu(&DOCK_REMOVE));
    assert_eq!(bench.window.seen().asked, ["notes"]);
    bench.window.answer(true);
    let view = bench.window.last();
    assert_eq!(bench.names(), ["factory-app", "design"]);
    assert_eq!(view.open, Some(1), "design stays open");
    assert_eq!(
        view.removed.map(|removed| removed.name),
        Some("notes".to_owned())
    );
}

/// Each dock item menu opens on the main thread once its item's check ends, so an earlier one can still show when a
/// later one opens. A choice acts on the item whose menu it came from, or on none, never on the later menu's item.
#[test]
fn a_choice_in_an_earlier_items_menu_never_acts_on_a_later_menus_item() {
    let bench = Bench::new("removing-two-menus", &["notes", "factory-app"]);
    bench.dock.repository_menu(0);
    let remove = bench.window.in_last_menu(&DOCK_REMOVE);
    let show = bench.window.in_last_menu(&DOCK_SHOW_IN_FINDER);
    bench.dock.repository_menu(1);
    bench.dock.menu_item_chosen(&remove);
    bench.dock.menu_item_chosen(&show);
    let seen = bench.window.seen();
    assert!(
        !seen.asked.contains(&"factory-app".to_owned()),
        "notes' Remove asked about factory-app"
    );
    assert!(
        !seen.in_finder.contains(&bench.folder("factory-app")),
        "notes' Show in Finder showed factory-app"
    );
}

#[test]
fn each_removal_gets_a_new_number() {
    let bench = Bench::new("removing-numbers", &["a", "b", "c"]);
    for expected in 1..=2 {
        bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
        bench.window.answer(true);
        assert_eq!(
            bench.window.last().removed.map(|removed| removed.serial),
            Some(expected)
        );
    }
}

#[test]
fn removing_the_only_repository_leaves_none_open() {
    let bench = Bench::new("removing-only", &["notes"]);
    bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    bench.window.answer(true);
    let view = bench.window.last();
    assert!(view.repositories.is_empty());
    assert_eq!(view.open, None);
}

#[test]
fn a_removed_repositorys_colour_is_free_for_the_next_one() {
    let bench = Bench::new("removing-colour", &["a", "b", "c"]);
    bench.dock.repository_menu(1);
    bench
        .dock
        .menu_item_chosen(&bench.window.in_last_menu(&DOCK_REMOVE));
    bench.window.answer(true);
    let colours: Vec<Colour> = bench
        .window
        .last()
        .repositories
        .iter()
        .map(|item| item.colour)
        .collect();
    assert_eq!(colours, [Colour::Ocean, Colour::Olive]);
}

#[test]
fn a_removal_that_cannot_be_saved_tells_the_user_and_the_item_stays() {
    let bench = Bench::new("removing-not-saved", &["notes", "factory-app"]);
    bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    std::fs::set_permissions(bench.data.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
    bench.window.answer(true);
    std::fs::set_permissions(bench.data.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(bench.window.seen().not_removed, ["factory-app"]);
    assert_eq!(bench.names(), ["notes", "factory-app"]);
    assert_eq!(bench.dock.current().view.removed, None);
    assert_eq!(bench.restarted(), ["notes", "factory-app"]);
}

#[test]
fn with_no_repository_open_the_repository_menus_items_are_off_and_do_nothing() {
    let bench = Bench::new("removing-none", &[]);
    let view = bench.dock.current().view;
    assert_eq!(actions(&view, view.open), Actions::default());
    bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    bench.dock.menu_item_chosen(SHOW_IN_FINDER.id);
    let seen = bench.window.seen();
    assert!(seen.asked.is_empty() && seen.in_finder.is_empty());
}

#[test]
fn the_repository_menus_items_follow_the_open_ones_folder() {
    let bench = Bench::new("removing-bar", &["notes", "factory-app"]);
    let view = bench.dock.current().view;
    let on = Actions {
        show_in_finder: true,
        folder_not_found: false,
        remove: true,
    };
    assert_eq!(actions(&view, view.open), on);
    std::fs::remove_dir(bench.folder("factory-app")).unwrap();
    bench.dock.check_folders();
    let view = bench.dock.current().view;
    assert_eq!(
        actions(&view, view.open),
        Actions {
            show_in_finder: false,
            folder_not_found: true,
            remove: true
        }
    );
}

#[test]
fn a_missing_folder_shows_as_missing_and_as_before_once_it_is_back() {
    let bench = Bench::new("removing-missing", &["notes", "factory-app", "design"]);
    let before = bench.dock.current().view;
    std::fs::rename(bench.folder("factory-app"), bench.folder("moved")).unwrap();
    bench.dock.check_folders();
    assert_eq!(
        bench.presences(),
        [Presence::Found, Presence::Missing, Presence::Found]
    );
    bench.dock.repository_menu(1);
    assert_eq!(
        bench.window.seen().menus.last(),
        Some(&Actions {
            show_in_finder: false,
            folder_not_found: true,
            remove: true
        })
    );
    std::fs::rename(bench.folder("moved"), bench.folder("factory-app")).unwrap();
    bench.dock.check_folders();
    assert_eq!(bench.dock.current().view.repositories, before.repositories);
}

#[test]
fn a_missing_repository_can_be_removed() {
    let bench = Bench::new("removing-missing-remove", &["notes", "factory-app"]);
    std::fs::remove_dir(bench.folder("factory-app")).unwrap();
    bench.dock.repository_menu(1);
    bench
        .dock
        .menu_item_chosen(&bench.window.in_last_menu(&DOCK_REMOVE));
    bench.window.answer(true);
    assert_eq!(bench.names(), ["notes"]);
}

#[test]
fn a_refused_folder_shows_as_refused_and_can_be_shown_in_finder() {
    let bench = Bench::new("removing-refused", &["notes", "factory-app"]);
    let folder = bench.folder("factory-app");
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o000)).unwrap();
    bench.dock.repository_menu(1);
    let presences = bench.presences();
    bench
        .dock
        .menu_item_chosen(&bench.window.in_last_menu(&DOCK_SHOW_IN_FINDER));
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(presences, [Presence::Found, Presence::Refused]);
    let seen = bench.window.seen();
    assert_eq!(
        seen.menus,
        [Actions {
            show_in_finder: true,
            folder_not_found: false,
            remove: true
        }]
    );
    assert_eq!(seen.in_finder, [folder]);
}

#[test]
fn the_folders_are_checked_at_start_on_focus_and_when_an_item_or_its_menu_opens() {
    let bench = Bench::new("removing-checks", &["notes", "factory-app"]);
    std::fs::remove_dir(bench.folder("notes")).unwrap();
    let started = Bench::dock(&bench.data, &StandIn::default());
    let presences = || -> Vec<Presence> {
        started
            .current()
            .view
            .repositories
            .iter()
            .map(|item| item.folder)
            .collect()
    };
    assert_eq!(
        presences(),
        [Presence::Found, Presence::Found],
        "not checked before the start check (start_dock runs it on another thread)"
    );
    started.check_folders();
    assert_eq!(
        presences(),
        [Presence::Missing, Presence::Found],
        "checked at start"
    );

    let back = || std::fs::create_dir(bench.folder("notes")).unwrap();
    let gone = || std::fs::remove_dir(bench.folder("notes")).unwrap();
    back();
    started.check_folders();
    assert_eq!(
        started.current().view.repositories[0].folder,
        Presence::Found,
        "on focus"
    );
    gone();
    started.open(0);
    assert_eq!(
        started.current().view.repositories[0].folder,
        Presence::Missing,
        "as the item opens"
    );
    back();
    started.repository_menu(0);
    assert_eq!(
        started.current().view.repositories[0].folder,
        Presence::Found,
        "as its menu opens"
    );
}

#[test]
fn show_in_finder_shows_the_open_folder_and_not_one_gone_since_the_last_check() {
    let bench = Bench::new("removing-finder", &["notes", "factory-app"]);
    bench.dock.menu_item_chosen(SHOW_IN_FINDER.id);
    assert_eq!(bench.window.seen().in_finder, [bench.folder("factory-app")]);
    std::fs::remove_dir(bench.folder("factory-app")).unwrap();
    bench.dock.menu_item_chosen(SHOW_IN_FINDER.id);
    assert_eq!(
        bench.window.seen().in_finder.len(),
        1,
        "a gone folder isn't shown"
    );
    assert_eq!(bench.presences()[1], Presence::Missing);
}

/// Checks run on threads of their own, so two can overlap, and the older can end last.
#[test]
fn a_check_that_ends_after_a_later_one_changes_nothing() {
    let bench = Bench::new("removing-overlap", &["notes"]);
    let (looked, first_looked) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let gate = Mutex::new(Some((looked, released)));
    let dock = Dock::checking(
        Flow::new(Repositories::load(bench.data.path(), false)),
        StandIn::default(),
        Tools::this_mac,
        move |folders| {
            let found = adding::check(folders);
            let first = gate.lock().unwrap().take();
            if let Some((looked, released)) = first {
                looked.send(()).unwrap();
                let _ = released.recv_timeout(Duration::from_secs(10));
            }
            found
        },
    );
    let older = {
        let dock = Arc::clone(&dock);
        std::thread::spawn(move || dock.check_folders())
    };
    first_looked.recv().unwrap();
    std::fs::remove_dir(bench.folder("notes")).unwrap();
    dock.check_folders();
    release.send(()).unwrap();
    older.join().unwrap();
    assert_eq!(
        dock.current().view.repositories[0].folder,
        Presence::Missing,
        "the older check undid the later one"
    );
}

/// A check runs off the dock's lock, so a repository can be removed while its folder is checked.
#[test]
fn a_check_that_began_before_a_removal_marks_nothing_for_the_removed_folder() {
    let bench = Bench::new("removing-stale-check", &["notes", "factory-app"]);
    let notes = bench.folder("notes");
    let factory = bench.folder("factory-app");
    let mut flow = Flow::new(Repositories::load(bench.data.path(), false));
    let began = vec![
        (notes, Presence::Found),
        (factory.clone(), Presence::Missing),
    ];
    assert!(flow.remove(&factory).unwrap());
    assert!(
        !flow.checked(began),
        "a folder no longer listed changed nothing"
    );
    assert_eq!(
        flow.folder_presence(&factory),
        Presence::Found,
        "the folder, added again, isn't shown missing"
    );
}

/// A check shows the dock again only when a listed folder is found otherwise than before; one not checked yet counts
/// as there.
#[test]
fn a_check_that_finds_each_folder_as_before_changes_nothing() {
    let bench = Bench::new("removing-same-check", &["notes", "factory-app"]);
    let notes = bench.folder("notes");
    let mut flow = Flow::new(Repositories::load(bench.data.path(), false));
    assert!(flow.remove(&bench.folder("factory-app")).unwrap());
    assert!(
        !flow.checked(vec![(notes.clone(), Presence::Found)]),
        "after a removal"
    );
    assert!(flow.checked(vec![(notes.clone(), Presence::Missing)]));
    assert!(flow.checked(vec![(notes.clone(), Presence::Found)]));
    assert!(
        !flow.checked(Vec::new()),
        "a folder not checked counts as there"
    );
}

#[test]
fn nothing_is_removed_while_the_chooser_is_open_a_folder_is_being_added_or_a_prompt_shows() {
    let bench = Bench::new("removing-busy", &["notes"]);
    let notes = bench.folder("notes");
    let plain = bench.folders.path().join("plain");
    std::fs::create_dir(&plain).unwrap();
    let mut flow = Flow::new(Repositories::load(bench.data.path(), false));
    let blocked = |flow: &mut Flow, when: &str| {
        let view = flow.view();
        assert!(!actions(&view, view.open).remove, "Remove is on {when}");
        assert!(!flow.remove(&notes).unwrap(), "removed {when}");
        assert_eq!(flow.view().repositories.len(), 1);
    };
    assert!(flow.choose());
    blocked(&mut flow, "while the chooser is open");
    let job = flow
        .chosen(Some(plain))
        .expect("the chosen folder is checked");
    blocked(&mut flow, "while a folder is being added");
    flow.finish(job.run(&Tools::new(
        Search::this_mac(),
        Places::new(None, Vec::new()),
        TIME_LIMIT,
    )));
    assert!(
        flow.view().prompt.is_some(),
        "the offer to set git up shows"
    );
    blocked(&mut flow, "while a prompt shows");
    flow.leave();
    assert!(
        flow.remove(&notes).unwrap(),
        "removed once nothing else goes on"
    );
}

/// Sets git up in `folder` with hooks and git settings that name a program leaving a mark in `mark`.
fn repository_that_marks(folder: &Path, mark: &Path) {
    let git = Git::find(&Search::this_mac(), None).expect("the tests need git on this Mac");
    let run = |args: &[&str]| {
        let output = Command::new(git.program())
            .args(args)
            .current_dir(folder)
            .env_clear()
            .env("HOME", folder)
            .env("PATH", "/usr/bin:/bin")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    run(&["init", "--quiet"]);
    let program = folder.join("leave-mark");
    std::fs::write(
        &program,
        format!("#!/bin/sh\necho ran >> '{}'\n", mark.display()),
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let program = program.to_str().unwrap();
    for setting in [
        "core.fsmonitor",
        "core.hooksPath",
        "core.pager",
        "diff.external",
        "core.sshCommand",
    ] {
        run(&["config", setting, program]);
    }
    run(&["config", "filter.mark.clean", program]);
    run(&["config", "filter.mark.smudge", program]);
    std::fs::write(folder.join(".gitattributes"), "* filter=mark\n").unwrap();
    for hook in [
        "post-checkout",
        "pre-commit",
        "post-index-change",
        "reference-transaction",
    ] {
        let hook = folder.join(".git/hooks").join(hook);
        std::fs::write(
            &hook,
            format!("#!/bin/sh\necho ran >> '{}'\n", mark.display()),
        )
        .unwrap();
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn checking_showing_and_removing_leave_the_folder_and_its_git_data_as_they_were_and_run_nothing() {
    let bench = Bench::new("removing-untouched", &["notes", "factory-app"]);
    let folder = bench.folder("factory-app");
    let mark = bench.folders.path().join("mark");
    repository_that_marks(&folder, &mark);
    let before = snapshot(&folder);
    bench.dock.check_folders();
    bench.dock.open(1);
    bench.dock.repository_menu(1);
    bench
        .dock
        .menu_item_chosen(&bench.window.in_last_menu(&DOCK_SHOW_IN_FINDER));
    bench
        .dock
        .menu_item_chosen(&bench.window.in_last_menu(&DOCK_REMOVE));
    bench.window.answer(true);
    assert_eq!(bench.names(), ["notes"]);
    assert_eq!(
        snapshot(&folder),
        before,
        "the folder and its git data are byte for byte unchanged"
    );
    assert!(!mark.exists(), "a program the repository names ran");
}

// Previous and Next Repository (BD-004), built beside BD-006: ⌃⌘↑ and ⌃⌘↓ open their neighbour at once, retiring the
// clicks before them as any change of the open repository does, and then check the folder they opened.

#[test]
fn a_click_whose_check_ends_after_next_repository_does_not_open_its_item() {
    let bench = Bench::new(
        "removing-click-before-next",
        &["notes", "factory-app", "design"],
    );
    let (held, check) = Held::of(bench.folder("notes"));
    let dock = bench.checking(check);
    dock.open(1);
    let click = {
        let dock = Arc::clone(&dock);
        held.hold(move || dock.open(0))
    };
    dock.menu_item_chosen(NEXT_REPOSITORY.id);
    assert_eq!(open_name(&dock).as_deref(), Some("design"));
    held.let_go(click);
    assert_eq!(
        open_name(&dock).as_deref(),
        Some("design"),
        "the click from before ⌃⌘↓, whose check ended after it, opened its item"
    );
}

#[test]
fn previous_repository_checks_the_folder_it_opens_on_another_thread() {
    let bench = Bench::new(
        "removing-previous-checks",
        &["notes", "factory-app", "design"],
    );
    std::fs::remove_dir(bench.folder("factory-app")).unwrap();
    let (checked, checks) = mpsc::channel();
    let dock = bench.checking(move |folders| {
        let _ = checked.send((folders.clone(), std::thread::current().id()));
        adding::check(folders)
    });
    dock.menu_item_chosen(PREVIOUS_REPOSITORY.id);
    assert_eq!(open_name(&dock).as_deref(), Some("factory-app"));
    let (folders, thread) = checks
        .recv_timeout(Duration::from_secs(10))
        .expect("the folder that ⌃⌘↑ opened was never checked");
    assert_eq!(folders, [bench.folder("factory-app")]);
    assert_ne!(
        thread,
        std::thread::current().id(),
        "the menu's thread waited on the disk"
    );
    let until = Instant::now() + Duration::from_secs(10);
    while dock.current().view.repositories[1].folder != Presence::Missing && Instant::now() < until
    {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        dock.current()
            .view
            .repositories
            .iter()
            .map(|item| item.folder)
            .collect::<Vec<_>>(),
        [Presence::Found, Presence::Missing, Presence::Found]
    );
}

/// Each press opens its neighbour before the next press asks which one is beside the open one, however slow the disk.
#[test]
fn two_quick_presses_of_previous_repository_go_two_rows_up_while_the_disk_is_slow() {
    let bench = Bench::new("removing-two-presses", &["notes", "factory-app", "design"]);
    let slow = Arc::new(AtomicBool::new(true));
    let dock = {
        let slow = Arc::clone(&slow);
        bench.checking(move |folders| {
            let until = Instant::now() + Duration::from_secs(10);
            while slow.load(Ordering::SeqCst) && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(10));
            }
            adding::check(folders)
        })
    };
    dock.menu_item_chosen(PREVIOUS_REPOSITORY.id);
    dock.menu_item_chosen(PREVIOUS_REPOSITORY.id);
    let opened = open_name(&dock);
    slow.store(false, Ordering::SeqCst);
    assert_eq!(
        opened.as_deref(),
        Some("notes"),
        "the second press didn't go on from the first one's neighbour"
    );
}

/// Runs git in `folder` for a test's setup or check, with the home folder `home` and a fixed author, which must
/// succeed. Its output, trimmed.
fn run_git(folder: &Path, home: &Path, args: &[&str]) -> String {
    let git = Git::find(&Search::this_mac(), Some(home.to_path_buf())).expect("the test needs git");
    let output = Command::new(git.program())
        .args(args)
        .current_dir(folder)
        .env_clear()
        .env("HOME", home)
        .env("PATH", "/usr/bin:/bin")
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
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// A git repository in `folder`, with a home folder of its own, whose committed `filtered.txt` goes through the filter
/// `slow` of its own settings. The smudge command adds a line to `STARTED` and waits while `HOLD` is there, beside it.
/// The filters, which the test says yes to.
fn held_repository(folder: &Path, home: &Path, held: &Path) -> Vec<Filter> {
    let git = |args: &[&str]| {
        run_git(folder, home, args);
    };
    let smudge = held.join("smudge.sh");
    std::fs::write(
        &smudge,
        format!(
            "#!/bin/sh\necho $$ >> '{started}'\nwhile [ -e '{hold}' ]; do /bin/sleep 0.05; done\nexec /bin/cat\n",
            started = held.join("STARTED").display(),
            hold = held.join("HOLD").display(),
        ),
    )
    .unwrap();
    std::fs::set_permissions(&smudge, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(held.join("HOLD"), b"").unwrap();
    git(&["init", "--quiet", "-b", "main"]);
    std::fs::write(folder.join(".gitattributes"), b"filtered.txt filter=slow\n").unwrap();
    std::fs::write(folder.join("filtered.txt"), b"filtered\n").unwrap();
    git(&["add", "--all"]);
    git(&["commit", "--quiet", "-m", "First"]);
    let smudge = smudge.to_str().unwrap();
    git(&["config", "filter.slow.clean", "/bin/cat"]);
    git(&["config", "filter.slow.smudge", smudge]);
    git(&["config", "filter.slow.required", "true"]);
    [(FilterKey::Clean, "/bin/cat"), (FilterKey::Smudge, smudge)]
        .into_iter()
        .map(|(key, command)| Filter {
            driver: "slow".to_owned(),
            key,
            command: command.to_owned(),
        })
        .collect()
}

/// Waits up to a minute for the held smudge command to have started `runs` times, while no making has `ended`.
fn wait_for_starts(held: &Path, runs: usize, ended: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let started = std::fs::read_to_string(held.join("STARTED")).unwrap_or_default();
        if started.lines().count() >= runs {
            return;
        }
        assert!(
            !ended(),
            "making a worktree ended before its filter started"
        );
        assert!(Instant::now() < deadline, "the filter never started");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// When dropped, also by a failed check, stops each make and lets the held smudge command go, so that the threads
/// that make worktrees end and the test ends instead of waiting for them.
struct Release<'a> {
    stops: &'a [&'a Stop],
    held: &'a Path,
}

impl Drop for Release<'_> {
    fn drop(&mut self) {
        for stop in self.stops {
            stop.stop();
        }
        let _ = std::fs::remove_file(self.held.join("HOLD"));
    }
}

/// BD-012 criterion 16: while a worktree is made in a repository, Remove from E6 Code… is off for it, in the window,
/// the menu bar's Repository menu and its item's menu, and choosing it does nothing. A confirmation that showed before
/// removes nothing when answered meanwhile. Other repositories can still be removed. Remove is on again once every
/// worktree being made there is made or stopped. (Scripts come with a later slice.)
#[test]
fn remove_is_off_in_a_repository_while_a_worktree_is_made_there() {
    let bench = Bench::new("removing-worktree", &["notes", "factory-app"]);
    let home = TempFolder::new("removing-worktree-home");
    let home = std::fs::canonicalize(home.path()).unwrap();
    let held = TempFolder::new("removing-worktree-held");
    let held = std::fs::canonicalize(held.path()).unwrap();
    let repository = bench.folder("factory-app");
    let filters = held_repository(&repository, &home, &held);
    bench.dock.agree(&repository, filters).unwrap();
    let finder = home.clone();
    let worktrees = Worktrees::new(&home, false, bench.data.path(), move || {
        Git::find(&Search::this_mac(), Some(finder.clone()))
    });
    let request = |task: &str, branch: &str| Request {
        task: task.to_owned(),
        repository: repository.clone(),
        branch: branch.to_owned(),
        base: Base::Branch("main".to_owned()),
    };
    let remove_on = |index: usize| {
        let shown = bench.window.last();
        let now = bench.dock.current().view;
        bench.dock.repository_menu(index);
        let in_menu = bench.window.seen().menus.last().unwrap().remove;
        let on = actions(&now, Some(index)).remove;
        assert_eq!(
            actions(&shown, Some(index)).remove,
            on,
            "the window shows what the dock has"
        );
        assert_eq!(in_menu, on, "the item's menu shows what the dock has");
        on
    };

    bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    assert_eq!(bench.window.seen().asked, ["factory-app"]);

    let first_stop = Stop::new();
    let second_stop = Stop::new();
    std::thread::scope(|scope| {
        let _release = Release {
            stops: &[&first_stop, &second_stop],
            held: &held,
        };
        let first = scope.spawn(|| {
            bench
                .dock
                .make_worktree(&worktrees, &request("task-1", "first"), &first_stop)
        });
        wait_for_starts(&held, 1, || first.is_finished());
        assert!(!remove_on(1), "Remove is off while a worktree is made");
        assert!(remove_on(0), "another repository can still be removed");

        bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
        bench.dock.repository_menu(1);
        bench
            .dock
            .menu_item_chosen(&bench.window.in_last_menu(&DOCK_REMOVE));
        assert_eq!(
            bench.window.seen().asked,
            ["factory-app"],
            "choosing Remove does nothing"
        );
        bench.window.answer(true);
        assert_eq!(bench.names(), ["notes", "factory-app"]);
        assert_eq!(bench.restarted(), ["notes", "factory-app"]);

        let shows = bench.window.seen().shown.len();
        let second = scope.spawn(|| {
            bench
                .dock
                .make_worktree(&worktrees, &request("task-2", "second"), &second_stop)
        });
        // The second make waits for the repository's turn while the first one's filter runs (decision 0013). The
        // window is shown again once it has started.
        let deadline = Instant::now() + Duration::from_secs(60);
        while bench.window.seen().shown.len() == shows {
            assert!(!second.is_finished(), "the second make ended at once");
            assert!(Instant::now() < deadline, "the second make never started");
            std::thread::sleep(Duration::from_millis(20));
        }
        first_stop.stop();
        assert_eq!(first.join().unwrap(), Made::Stopped);
        assert!(
            !remove_on(1),
            "Remove is on between the first make and the second"
        );
        wait_for_starts(&held, 2, || second.is_finished());
        assert!(
            !remove_on(1),
            "Remove stays off while another worktree is made there"
        );
        std::fs::remove_file(held.join("HOLD")).unwrap();
        assert!(matches!(second.join().unwrap(), Made::Ready(_)));
    });
    assert!(remove_on(1), "Remove is on again");

    let third_stop = Stop::new();
    std::fs::write(held.join("HOLD"), b"").unwrap();
    std::thread::scope(|scope| {
        let _release = Release {
            stops: &[&third_stop],
            held: &held,
        };
        let third = scope.spawn(|| {
            bench
                .dock
                .make_worktree(&worktrees, &request("task-3", "third"), &third_stop)
        });
        wait_for_starts(&held, 3, || third.is_finished());
        assert!(!remove_on(1));
        third_stop.stop();
        assert_eq!(third.join().unwrap(), Made::Stopped);
    });
    assert!(remove_on(1), "Remove is on again after a Stop");

    bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    bench.window.answer(true);
    assert_eq!(bench.names(), ["notes"]);
}

/// BD-012 criterion 25: removing a repository leaves its worktrees and their branches, and forgets the yes for its
/// filters.
#[test]
fn removing_a_repository_leaves_its_worktrees_and_branches_and_forgets_its_yes() {
    let bench = Bench::new("removing-keeps-worktrees", &["notes", "factory-app"]);
    let home = TempFolder::new("removing-keeps-worktrees-home");
    let home = std::fs::canonicalize(home.path()).unwrap();
    let held = TempFolder::new("removing-keeps-worktrees-held");
    let held = std::fs::canonicalize(held.path()).unwrap();
    let repository = bench.folder("factory-app");
    let filters = held_repository(&repository, &home, &held);
    std::fs::remove_file(held.join("HOLD")).unwrap();
    let smudge = filters[1].command.clone();
    bench.dock.agree(&repository, filters).unwrap();
    let finder = home.clone();
    let worktrees = Worktrees::new(&home, false, bench.data.path(), move || {
        Git::find(&Search::this_mac(), Some(finder.clone()))
    });
    let request = Request {
        task: "task-1".to_owned(),
        repository: repository.clone(),
        branch: "feature".to_owned(),
        base: Base::Branch("main".to_owned()),
    };
    let Made::Ready(worktree) = bench.dock.make_worktree(&worktrees, &request, &Stop::new()) else {
        panic!("the worktree wasn't made");
    };
    let branches = run_git(
        &repository,
        &home,
        &["for-each-ref", "--format=%(refname) %(objectname)"],
    );
    let listed = run_git(&repository, &home, &["worktree", "list", "--porcelain"]);

    bench.dock.menu_item_chosen(REMOVE_REPOSITORY.id);
    bench.window.answer(true);
    assert_eq!(bench.names(), ["notes"]);
    assert_eq!(bench.restarted(), ["notes"]);

    assert_eq!(
        std::fs::read_to_string(worktree.folder.join("filtered.txt")).unwrap(),
        "filtered\n"
    );
    let found = worktrees
        .find("task-1")
        .expect("the worktree's record is gone");
    assert_eq!(found.worktree, worktree);
    assert!(found.present);
    assert_eq!(
        run_git(
            &repository,
            &home,
            &["for-each-ref", "--format=%(refname) %(objectname)"]
        ),
        branches
    );
    assert_eq!(
        run_git(&repository, &home, &["worktree", "list", "--porcelain"]),
        listed
    );
    let stored = std::fs::read_to_string(bench.data.path().join(REPOSITORIES_FILE)).unwrap();
    assert!(
        !stored.contains(&smudge),
        "the yes for the filters is still stored"
    );
}
