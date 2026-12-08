//! BD-002, "Menus and shortcuts" and criterion 9, as macOS gets them: the menu bar the app installs has every menu,
//! item and key that `MENUS` lists, and its Window menu is the app's windows menu, the one macOS fills with the open
//! windows and its own window items.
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

    use e6_code::dock::{Dock, MainWindow, PLACE_EVENT};
    use e6_code::menu::{self, Item, MENUS};
    use e6_code::repositories::Repositories;
    use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
    use objc2_foundation::MainThreadMarker;
    use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
    use tauri::{AppHandle, Listener, Manager};

    use crate::common::TempFolder;

    /// Each menu as its title and its entries. An entry is an item's title and its key, as macOS shows them, or
    /// `SEPARATOR`.
    type Menus = Vec<(String, Vec<String>)>;

    /// A check by its name, run in order on the app with the installed menu bar: AppKit's side, and Tauri's.
    type Check = (&'static str, fn(&NSApplication, &AppHandle<MockRuntime>));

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

    fn the_installed_menu_bar_has_every_listed_menu_item_and_key(
        app: &NSApplication,
        _: &AppHandle<MockRuntime>,
    ) {
        assert_eq!(installed_menus(app), listed_menus());
    }

    fn the_window_menu_is_the_apps_windows_menu(app: &NSApplication, _: &AppHandle<MockRuntime>) {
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
    fn the_repository_items_are_off_until_the_dock_starts(
        app: &NSApplication,
        _: &AppHandle<MockRuntime>,
    ) {
        assert_eq!(on(app), Vec::<String>::new());
        assert!(
            !in_repository_menu(app, |menu| menu.autoenablesItems()),
            "macOS turns the Repository items on and off itself"
        );
    }

    /// The app starts with three repositories stored, the first open, and the menu follows its dock: as the app starts,
    /// as "next" opens the second and the third. A place item sends its place to the page.
    fn the_repository_items_follow_the_dock(app: &NSApplication, handle: &AppHandle<MockRuntime>) {
        let data = TempFolder::new("native-menu-dock");
        let mut stored = Repositories::load(data.path(), false);
        for name in ["first", "second", "third"] {
            stored.add(data.path().join(name)).unwrap();
        }
        stored.open_at(0).unwrap();
        drop(stored);
        // As the app starts (`run` in src/lib.rs), it keeps the dock with the repositories stored in its data folder.
        e6_code::manage_dock(handle, data.path(), false, MainWindow(handle.clone()));
        let dock = handle.state::<Arc<Dock>>();
        assert_eq!(
            on(app),
            places_and(&["Next Repository"]),
            "as the app starts"
        );

        dock.menu_item_chosen("next-repository");
        assert_eq!(
            on(app),
            places_and(&["Previous Repository", "Next Repository"]),
            "with the second open"
        );
        dock.menu_item_chosen("next-repository");
        assert_eq!(
            on(app),
            places_and(&["Previous Repository"]),
            "with the last open"
        );

        let heard = Arc::new(Mutex::new(Vec::new()));
        let hearing = Arc::clone(&heard);
        handle.listen_any(PLACE_EVENT, move |event| {
            hearing.lock().unwrap().push(event.payload().to_owned());
        });
        dock.menu_item_chosen("go-to-code");
        assert_eq!(*heard.lock().unwrap(), [r#""code""#]);
    }

    pub fn run() {
        let app = mock_builder()
            .menu(menu::build)
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        let main_thread = MainThreadMarker::new().expect("the checks don't run on the main thread");
        let ns_app = NSApplication::sharedApplication(main_thread);
        let checks: [Check; 4] = [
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
                "the_repository_items_follow_the_dock",
                the_repository_items_follow_the_dock,
            ),
        ];
        let mut failed = 0;
        for (name, check) in checks {
            let passed = catch_unwind(AssertUnwindSafe(|| check(&ns_app, app.handle()))).is_ok();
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
