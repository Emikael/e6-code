//! BD-002, "Menus and shortcuts" and criterion 9, as macOS gets them: the menu bar the app installs has every menu,
//! item and key that `MENUS` lists, and its Window menu is the app's windows menu, the one macOS fills with the open
//! windows and its own window items. BD-006: the Repository menu's items follow the open repository from the start,
//! through the main window the app shows the dock in.
//!
//! Tauri's mock app builds the menu bar with `menu::build` and installs it as the app's main menu, as the app does at
//! launch. The checks read the result back from AppKit. AppKit menus are made on the main thread only, so this file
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
    use std::sync::Arc;

    use e6_code::adding::{Flow, Tools};
    use e6_code::dock::{self, Actions, Dock, MainWindow};
    use e6_code::manage_dock;
    use e6_code::menu::{self, FOLDER_NOT_FOUND, Item, MENUS, REMOVE_REPOSITORY, SHOW_IN_FINDER};
    use e6_code::repositories::Repositories;
    use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenuItem};
    use objc2_foundation::MainThreadMarker;
    use tauri::App;
    use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};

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

    /// The item's key as macOS shows it: the modifiers in macOS's order, then the key in upper case. macOS reads an
    /// upper-case letter as Shift and that letter.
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
        shown.push_str(&key.to_uppercase());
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

    /// The Repository menu's items, as macOS shows them: each one's title and whether it is on.
    fn repository_items(app: &NSApplication) -> Vec<(String, bool)> {
        let bar = app.mainMenu().expect("the app has no main menu");
        let menu = bar
            .itemArray()
            .iter()
            .find(|item| item.title().to_string() == "Repository")
            .and_then(|item| item.submenu())
            .expect("the menu bar has no Repository menu");
        menu.itemArray()
            .iter()
            .map(|item| (item.title().to_string(), item.isEnabled()))
            .collect()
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
        // The Repository checks build their own app, which installs its own menu bar, so they come last.
        let checks: [Check; 8] = [
            (
                "the_installed_menu_bar_has_every_listed_menu_item_and_key",
                the_installed_menu_bar_has_every_listed_menu_item_and_key,
            ),
            (
                "the_window_menu_is_the_apps_windows_menu",
                the_window_menu_is_the_apps_windows_menu,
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
