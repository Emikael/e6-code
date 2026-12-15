//! BD-002, "Menus and shortcuts" and criterion 9, as macOS gets them: the menu bar the app installs has every menu,
//! item and key that `MENUS` lists, and its Window menu is the app's windows menu, the one macOS fills with the open
//! windows and its own window items. BD-006: the Repository menu's items follow the open repository from the start,
//! through the main window the app shows the dock in.
//!
//! BD-004 criterion 4, as macOS gets it: the Repository menu's items are off until they can act, and they follow the
//! dock as it opens one repository after another. An off item is drawn grey, and macOS sends no shortcut to it.
//!
//! Tauri's mock app builds the menu bar with `menu::build` and installs it as the app's main menu, as the app does at
//! launch, and the dock starts with `manage_dock`, which the app's launch calls. The checks read the result back from
//! AppKit. AppKit menus are made on the main thread only, so this file
//! has its own `main`, which runs there, instead of the test harness.

#[cfg(target_os = "macos")]
#[allow(dead_code, reason = "not every test program uses every helper")]
mod common;

fn main() {
    #[cfg(target_os = "macos")]
    macos::run();
}

#[cfg(target_os = "macos")]
mod macos {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::{Arc, Mutex};

    use e6_code::adding::{Flow, Tools};
    use e6_code::agents::{
        self,
        app::{Alerts, Answer},
        roster::{Roster, Start, Started},
    };
    use e6_code::coding_tools::Tool;
    use e6_code::coding_tools::view::{RowView, Shown};
    use e6_code::dock::{self, Actions, Dock, MainWindow, PLACE_EVENT, Window};
    use e6_code::manage_dock;
    use e6_code::menu::{self, FOLDER_NOT_FOUND, Item, MENUS, REMOVE_REPOSITORY, SHOW_IN_FINDER};
    use e6_code::repositories::Repositories;
    use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
    use objc2_foundation::MainThreadMarker;
    use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
    use tauri::{App, Listener};

    use super::common::TempFolder;

    /// Each menu as its title and its entries. An entry is an item's title and its key, as macOS shows them, or
    /// `SEPARATOR`.
    type Menus = Vec<(String, Vec<String>)>;

    /// A check by its name, run on the app with the installed menu bar.
    type Check = (&'static str, fn(&NSApplication));

    const SEPARATOR: &str = "(separator)";

    fn entry(title: &str, key: Option<&str>) -> String {
        match key {
            Some(key) => format!("{title} {key}"),
            None => title.to_owned(),
        }
    }

    fn listed_menus() -> Menus {
        MENUS
            .iter()
            .map(|menu| {
                let entries = menu
                    .items
                    .iter()
                    .map(|item| match item {
                        Item::Separator => SEPARATOR.to_owned(),
                        item => entry(item.title(), item.key()),
                    })
                    .collect();
                (menu.title.to_owned(), entries)
            })
            .collect()
    }

    /// The item's key as macOS shows it: the modifiers in macOS's order, then the key in upper case, or the arrow macOS
    /// draws for an arrow key's character. macOS reads an upper-case letter as Shift and that letter.
    fn shown_key(item: &NSMenuItem) -> Option<String> {
        let key = item.keyEquivalent().to_string();
        if key.is_empty() {
            return None;
        }
        let mask = item.keyEquivalentModifierMask();
        let shift =
            mask.contains(NSEventModifierFlags::Shift) || key.chars().any(char::is_uppercase);
        let mut shown = String::new();
        for (on, sign) in [
            (mask.contains(NSEventModifierFlags::Control), "⌃"),
            (mask.contains(NSEventModifierFlags::Option), "⌥"),
            (shift, "⇧"),
            (mask.contains(NSEventModifierFlags::Command), "⌘"),
        ] {
            if on {
                shown.push_str(sign);
            }
        }
        shown.push_str(&match key.as_str() {
            "\u{F700}" => "↑".to_owned(),
            "\u{F701}" => "↓".to_owned(),
            key => key.to_uppercase(),
        });
        Some(shown)
    }

    fn installed_menus(app: &NSApplication) -> Menus {
        let bar = app.mainMenu().expect("the app has no main menu");
        bar.itemArray()
            .iter()
            .map(|menu_item| {
                let title = menu_item.title().to_string();
                let menu = menu_item
                    .submenu()
                    .unwrap_or_else(|| panic!("{title} in the menu bar has no menu"));
                let entries = menu
                    .itemArray()
                    .iter()
                    .map(|item| {
                        if item.isSeparatorItem() {
                            SEPARATOR.to_owned()
                        } else {
                            entry(&item.title().to_string(), shown_key(&item).as_deref())
                        }
                    })
                    .collect();
                (title, entries)
            })
            .collect()
    }

    fn the_installed_menu_bar_has_every_listed_menu_item_and_key(app: &NSApplication) {
        assert_eq!(installed_menus(app), listed_menus());
    }

    fn the_window_menu_is_the_apps_windows_menu(app: &NSApplication) {
        let bar = app.mainMenu().expect("the app has no main menu");
        let window_menu = bar
            .itemArray()
            .iter()
            .find(|item| item.title().to_string() == "Window")
            .and_then(|item| item.submenu())
            .expect("the menu bar has no Window menu");
        let windows_menu = app.windowsMenu();
        assert!(
            windows_menu
                .as_deref()
                .is_some_and(|menu| std::ptr::eq(menu, &*window_menu)),
            "the app's windows menu is {:?}, not the Window menu, so macOS adds no window entries to it",
            windows_menu.map(|menu| menu.title().to_string())
        );
    }

    /// What `look` reads from the Repository menu.
    fn in_repository_menu<T>(app: &NSApplication, look: impl FnOnce(&NSMenu) -> T) -> T {
        let bar = app.mainMenu().expect("the app has no main menu");
        let menu = bar
            .itemArray()
            .iter()
            .find(|item| item.title().to_string() == "Repository")
            .and_then(|item| item.submenu())
            .expect("the menu bar has no Repository menu");
        look(&menu)
    }

    /// The titles of the Repository menu's items that are on.
    fn on(app: &NSApplication) -> Vec<String> {
        in_repository_menu(app, |menu| {
            menu.itemArray()
                .iter()
                .filter(|item| !item.isSeparatorItem() && item.isEnabled())
                .map(|item| item.title().to_string())
                .collect()
        })
    }

    const PLACES: [&str; 5] = [
        "Go to Overview",
        "Go to Pull Requests",
        "Go to Code",
        "Go to Agents at Work",
        "Go to Branches",
    ];

    fn places_and(others: &[&str]) -> Vec<String> {
        PLACES
            .iter()
            .chain(others)
            .map(|title| (*title).to_owned())
            .collect()
    }

    /// Until the dock is there, no repository is open, so no Repository item can act. macOS doesn't turn them on
    /// itself.
    fn the_repository_items_are_off_until_the_dock_starts(app: &NSApplication) {
        assert_eq!(on(app), Vec::<String>::new());
        assert!(
            !in_repository_menu(app, |menu| menu.autoenablesItems()),
            "macOS turns the Repository items on and off itself"
        );
    }

    /// The app starts with three repositories stored, the first open, and the menu follows its dock: as the app starts,
    /// as "next" opens the second and the third. A place item sends its place to the page. BD-006's items, for the
    /// open repository, are on throughout.
    fn the_repository_items_follow_the_dock(app: &NSApplication) {
        let folders = TempFolder::new("native-menu-dock");
        let data = TempFolder::new("native-menu-dock-data");
        three_stored(&folders, &data);
        let (started, dock) = started(&data);
        let actions = [SHOW_IN_FINDER.title, REMOVE_REPOSITORY.title];
        assert_eq!(
            on(app),
            places_and(&[&["Next Repository"][..], &actions].concat()),
            "as the app starts"
        );

        dock.menu_item_chosen("next-repository");
        assert_eq!(
            on(app),
            places_and(&[&["Previous Repository", "Next Repository"][..], &actions].concat()),
            "with the second open"
        );
        dock.menu_item_chosen("next-repository");
        assert_eq!(
            on(app),
            places_and(&[&["Previous Repository"][..], &actions].concat()),
            "with the last open"
        );

        let heard = Arc::new(Mutex::new(Vec::new()));
        let hearing = Arc::clone(&heard);
        started.listen_any(PLACE_EVENT, move |event| {
            hearing.lock().unwrap().push(event.payload().to_owned());
        });
        dock.menu_item_chosen("go-to-code");
        assert_eq!(*heard.lock().unwrap(), [r#""code""#]);
    }

    /// BD-004 beside BD-006 (criterion 12): the dock posts each change's items to the main thread, where a post can run
    /// after a later one. BD-004's items are skipped with BD-006's then, so an older view never sets them back.
    fn an_older_post_never_sets_previous_and_next_back(app: &NSApplication) {
        let folders = TempFolder::new("native-menu-older-post");
        let data = TempFolder::new("native-menu-older-post-data");
        three_stored(&folders, &data);
        let (started, dock) = started(&data);
        let first_open = dock.current();
        dock.menu_item_chosen("next-repository");
        MainWindow(started.handle().clone()).show(first_open);
        let actions = [SHOW_IN_FINDER.title, REMOVE_REPOSITORY.title];
        assert_eq!(
            on(app),
            places_and(&[&["Previous Repository", "Next Repository"][..], &actions].concat()),
            "the post of the view with the first open, older than the one with the second, was set"
        );
    }

    /// BD-010 criterion 10, as macOS gets it: while "Who works for you?" waits for the choice, the places are off and
    /// the rest of the Repository menu works; a start turns the places on.
    fn while_the_agents_choice_waits_the_places_are_off(app: &NSApplication) {
        let folders = TempFolder::new("native-menu-agents");
        let data = TempFolder::new("native-menu-agents-data");
        three_stored(&folders, &data);
        let started = mock_builder()
            .menu(menu::build)
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        agents::app::manage_with(
            started.handle(),
            Roster::load(Some(data.path()), false),
            NoAlerts,
        );
        let flow = Flow::new(Repositories::load(data.path(), false));
        let dock = Dock::new(flow, MainWindow(started.handle().clone()), Tools::this_mac);
        manage_dock(started.handle(), Arc::clone(&dock));
        let actions = [SHOW_IN_FINDER.title, REMOVE_REPOSITORY.title];
        let waiting: Vec<String> = [&["Next Repository"][..], &actions]
            .concat()
            .iter()
            .map(|title| (*title).to_owned())
            .collect();
        assert_eq!(on(app), waiting, "as the app starts");
        dock.menu_item_chosen("next-repository");
        assert_eq!(
            on(app),
            [&["Previous Repository", "Next Repository"][..], &actions].concat(),
            "with the second open"
        );

        let ready = Tool::ALL
            .into_iter()
            .map(|tool| RowView {
                tool,
                state: Shown::Ready,
                version: None,
            })
            .collect::<Vec<_>>();
        agents::app::tools_told(started.handle(), &ready);
        assert_eq!(
            agents::app::start(started.handle(), Start::Team),
            Started::Created
        );
        assert_eq!(
            on(app),
            places_and(&[&["Previous Repository", "Next Repository"][..], &actions].concat()),
            "after the start"
        );
    }

    /// Alerts that show nothing, and leave each question unanswered, which counts as Cancel.
    struct NoAlerts;

    impl Alerts for NoAlerts {
        fn confirm_removal(&self, _name: String, _answer: Answer) {}
        fn tell_not_created(&self) {}
        fn tell_not_saved(&self) {}
    }

    /// Three repositories stored in `data`, `first`, `second` and `third`, each a folder in `folders`, with the first
    /// open.
    fn three_stored(folders: &TempFolder, data: &TempFolder) {
        let mut stored = Repositories::load(data.path(), false);
        for name in ["first", "second", "third"] {
            let folder = folders.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            stored.add(folder).unwrap();
        }
        stored.open_at(0).unwrap();
    }

    /// The app as it starts, with the menu bar installed and the repositories stored in `data`: setup builds the dock
    /// with the main window and keeps it.
    fn started(data: &TempFolder) -> (App<MockRuntime>, Arc<Dock>) {
        let app = mock_builder()
            .menu(menu::build)
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        let flow = Flow::new(Repositories::load(data.path(), false));
        let dock = Dock::new(flow, MainWindow(app.handle().clone()), Tools::this_mac);
        manage_dock(app.handle(), Arc::clone(&dock));
        (app, dock)
    }

    /// A stored list with one repository, `notes`, open, in `folders`.
    fn one_stored(folders: &TempFolder, data: &TempFolder) -> std::path::PathBuf {
        let notes = folders.path().join("notes");
        std::fs::create_dir(&notes).unwrap();
        Repositories::load(data.path(), false)
            .add(notes.clone())
            .unwrap();
        notes
    }

    /// BD-006's Repository items, as macOS shows them: each one's title and whether it is on. They follow BD-004's
    /// items in the one Repository menu, after its last separator.
    fn repository_items(app: &NSApplication) -> Vec<(String, bool)> {
        in_repository_menu(app, |menu| {
            let items: Vec<_> = menu.itemArray().iter().collect();
            let after = items
                .iter()
                .rposition(|item| item.isSeparatorItem())
                .map_or(0, |separator| separator + 1);
            items[after..]
                .iter()
                .map(|item| (item.title().to_string(), item.isEnabled()))
                .collect()
        })
    }

    fn items(show_in_finder: (&str, bool), remove: bool) -> Vec<(String, bool)> {
        vec![
            (show_in_finder.0.to_owned(), show_in_finder.1),
            (REMOVE_REPOSITORY.title.to_owned(), remove),
        ]
    }

    /// With no data folder, setup keeps no dock, so the menu bar stays as it was built.
    fn with_no_data_folder_the_repository_items_are_off(app: &NSApplication) {
        let _app = mock_builder()
            .menu(menu::build)
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        assert_eq!(
            repository_items(app),
            items((SHOW_IN_FINDER.title, false), false)
        );
    }

    fn with_no_repository_the_repository_items_are_off(app: &NSApplication) {
        let data = TempFolder::new("menu-bar-none");
        let _started = started(&data);
        assert_eq!(
            repository_items(app),
            items((SHOW_IN_FINDER.title, false), false)
        );
    }

    fn after_a_relaunch_with_a_repository_open_the_repository_items_are_on(app: &NSApplication) {
        let folders = TempFolder::new("menu-bar-relaunch");
        let data = TempFolder::new("menu-bar-relaunch-data");
        one_stored(&folders, &data);
        let _started = started(&data);
        assert_eq!(
            repository_items(app),
            items((SHOW_IN_FINDER.title, true), true)
        );
    }

    fn the_repository_items_follow_the_open_repositorys_folder(app: &NSApplication) {
        let folders = TempFolder::new("menu-bar-follows");
        let data = TempFolder::new("menu-bar-follows-data");
        let notes = one_stored(&folders, &data);
        let (_app, dock) = started(&data);
        std::fs::remove_dir(&notes).unwrap();
        dock.check_folders();
        assert_eq!(
            repository_items(app),
            items((FOLDER_NOT_FOUND, false), true),
            "with the folder missing"
        );
        std::fs::create_dir(&notes).unwrap();
        dock.check_folders();
        assert_eq!(
            repository_items(app),
            items((SHOW_IN_FINDER.title, true), true),
            "with the folder back"
        );
    }

    /// The dock posts each change's menu bar items to the main thread from the thread that made the change, so a post
    /// can run after a later one: it is skipped.
    fn a_menu_bar_post_older_than_the_last_one_set_is_skipped(app: &NSApplication) {
        let folders = TempFolder::new("menu-bar-order");
        let data = TempFolder::new("menu-bar-order-data");
        one_stored(&folders, &data);
        let (started, _dock) = started(&data);
        let missing = Actions {
            show_in_finder: false,
            folder_not_found: true,
            remove: true,
        };
        let found = Actions {
            show_in_finder: true,
            folder_not_found: false,
            remove: true,
        };
        dock::bar_actions_at(started.handle(), 2, missing);
        dock::bar_actions_at(started.handle(), 1, found);
        assert_eq!(
            repository_items(app),
            items((FOLDER_NOT_FOUND, false), true),
            "the older post was set last"
        );
    }

    /// The dock's own posts carry the revision it showed, so an older post that comes after one is skipped.
    fn the_dock_posts_the_menu_bar_items_with_the_revision_it_showed(app: &NSApplication) {
        let folders = TempFolder::new("menu-bar-dock-revision");
        let data = TempFolder::new("menu-bar-dock-revision-data");
        let notes = one_stored(&folders, &data);
        let (started, dock) = started(&data);
        std::fs::remove_dir(&notes).unwrap();
        dock.check_folders();
        let revision = dock.current().revision;
        assert!(revision > 0, "the check showed nothing");
        let found = Actions {
            show_in_finder: true,
            folder_not_found: false,
            remove: true,
        };
        dock::bar_actions_at(started.handle(), revision - 1, found);
        assert_eq!(
            repository_items(app),
            items((FOLDER_NOT_FOUND, false), true),
            "a post older than the dock's last one was set"
        );
    }

    pub fn run() {
        let _app = mock_builder()
            .menu(menu::build)
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        let main_thread = MainThreadMarker::new().expect("the checks don't run on the main thread");
        let app = NSApplication::sharedApplication(main_thread);
        // The Repository checks after the first three build their own app, which installs its own menu bar, so they
        // come last.
        let checks: [Check; 12] = [
            (
                "the_installed_menu_bar_has_every_listed_menu_item_and_key",
                the_installed_menu_bar_has_every_listed_menu_item_and_key,
            ),
            (
                "the_window_menu_is_the_apps_windows_menu",
                the_window_menu_is_the_apps_windows_menu,
            ),
            (
                "the_repository_items_are_off_until_the_dock_starts",
                the_repository_items_are_off_until_the_dock_starts,
            ),
            (
                "with_no_data_folder_the_repository_items_are_off",
                with_no_data_folder_the_repository_items_are_off,
            ),
            (
                "with_no_repository_the_repository_items_are_off",
                with_no_repository_the_repository_items_are_off,
            ),
            (
                "after_a_relaunch_with_a_repository_open_the_repository_items_are_on",
                after_a_relaunch_with_a_repository_open_the_repository_items_are_on,
            ),
            (
                "the_repository_items_follow_the_open_repositorys_folder",
                the_repository_items_follow_the_open_repositorys_folder,
            ),
            (
                "a_menu_bar_post_older_than_the_last_one_set_is_skipped",
                a_menu_bar_post_older_than_the_last_one_set_is_skipped,
            ),
            (
                "the_dock_posts_the_menu_bar_items_with_the_revision_it_showed",
                the_dock_posts_the_menu_bar_items_with_the_revision_it_showed,
            ),
            (
                "the_repository_items_follow_the_dock",
                the_repository_items_follow_the_dock,
            ),
            (
                "an_older_post_never_sets_previous_and_next_back",
                an_older_post_never_sets_previous_and_next_back,
            ),
            (
                "while_the_agents_choice_waits_the_places_are_off",
                while_the_agents_choice_waits_the_places_are_off,
            ),
        ];
        let mut failed = 0;
        for (name, check) in checks {
            let passed = catch_unwind(AssertUnwindSafe(|| check(&app))).is_ok();
            println!("test {name} ... {}", if passed { "ok" } else { "FAILED" });
            failed += usize::from(!passed);
        }
        let outcome = if failed == 0 { "ok" } else { "FAILED" };
        println!(
            "\ntest result: {outcome}. {} passed; {failed} failed",
            checks.len() - failed
        );
        if failed > 0 {
            std::process::exit(101);
        }
    }
}
