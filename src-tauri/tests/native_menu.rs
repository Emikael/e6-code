//! BD-002, "Menus and shortcuts" and criterion 9, as macOS gets them: the menu bar the app installs has every menu,
//! item and key that `MENUS` lists, and its Window menu is the app's windows menu, the one macOS fills with the open
//! windows and its own window items.
//!
//! Tauri's mock app builds the menu bar with `menu::build` and installs it as the app's main menu, as the app does at
//! launch. The checks read the result back from AppKit. AppKit menus are made on the main thread only, so this file
//! has its own `main`, which runs there, instead of the test harness.

fn main() {
    #[cfg(target_os = "macos")]
    macos::run();
}

#[cfg(target_os = "macos")]
mod macos {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use e6_code::menu::{self, Item, MENUS};
    use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenuItem};
    use objc2_foundation::MainThreadMarker;
    use tauri::test::{mock_builder, mock_context, noop_assets};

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

    pub fn run() {
        let _app = mock_builder()
            .menu(menu::build)
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        let main_thread = MainThreadMarker::new().expect("the checks don't run on the main thread");
        let app = NSApplication::sharedApplication(main_thread);
        let checks: [Check; 2] = [
            (
                "the_installed_menu_bar_has_every_listed_menu_item_and_key",
                the_installed_menu_bar_has_every_listed_menu_item_and_key,
            ),
            (
                "the_window_menu_is_the_apps_windows_menu",
                the_window_menu_is_the_apps_windows_menu,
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
