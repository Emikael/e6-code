//! BD-002, "Menus and shortcuts" and criterion 6: the menu bar has the standard macOS menus and items with their
//! standard keys, and every key combination the app reacts to is a menu item's key equivalent. BD-005 adds Settings…
//! (⌘,) to the E6 Code menu, and the list of shortcuts that Settings shows, built from the menus.

#[path = "common/screen.rs"]
mod screen;

use std::path::{Path, PathBuf};

use e6_code::menu::{
    self, Command, Group, Item, MENUS, Menu, OPEN_SETTINGS_SCRIPT, SETTINGS, Shortcut,
    shortcut_list,
};

/// A menu as a title and its items, each with its key when it has one. Separators aren't items.
type Menus = Vec<(String, Vec<(String, Option<String>)>)>;

fn path(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(file)
}

fn read_path(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
}

fn read(file: &str) -> String {
    read_path(&path(file))
}

/// The menus as the description lists them, in lines such as "  - File: Close Window (⌘W)". Its items are parted by
/// semicolons in one menu and by commas in the others.
fn described_menus() -> Menus {
    let description = read("../docs/behaviour/BD-002-shell.md");
    let (_, section) = description
        .split_once("## Menus and shortcuts")
        .expect("the description has no menus section");
    let (list, _) = section
        .split_once("- **Every shortcut is a menu item.**")
        .expect("the menus section has no shortcut rule after its list");
    list.lines()
        .filter_map(|line| line.strip_prefix("  - "))
        .map(|line| {
            let (title, items) = line
                .split_once(": ")
                .unwrap_or_else(|| panic!("no menu title in {line:?}"));
            let items = items
                .split([';', ','])
                .map(str::trim)
                .map(|item| {
                    match item
                        .strip_suffix(')')
                        .and_then(|rest| rest.rsplit_once(" ("))
                    {
                        Some((name, key)) => (name.to_owned(), Some(key.to_owned())),
                        None => (item.to_owned(), None),
                    }
                })
                .collect();
            (title.to_owned(), items)
        })
        .collect()
}

fn built_menus() -> Menus {
    MENUS
        .iter()
        .map(|menu| {
            let items = menu
                .items
                .iter()
                .filter(|item| **item != Item::Separator)
                .map(|item| (item.title().to_owned(), item.key().map(str::to_owned)))
                .collect();
            (menu.title.to_owned(), items)
        })
        .collect()
}

/// BD-002's list, with BD-005's Settings… (⌘,) in the E6 Code menu. BD-005 says only "in the E6 Code menu"; it
/// stands after About, between separators, where Mac apps put it.
#[test]
fn the_menu_bar_has_the_described_menus_items_and_keys() {
    let mut described = described_menus();
    assert_eq!(
        described.len(),
        4,
        "the description's list wasn't read: {described:?}"
    );
    let (title, app_items) = &mut described[0];
    assert_eq!(title, "E6 Code");
    assert_eq!(app_items[0].0, "About E6 Code");
    app_items.insert(1, ("Settings…".to_owned(), Some("⌘,".to_owned())));
    assert_eq!(built_menus(), described);
}

#[test]
fn settings_stands_after_about_between_separators() {
    assert_eq!(
        MENUS[0].items[..4],
        [
            Item::About,
            Item::Separator,
            Item::Own(&SETTINGS),
            Item::Separator
        ]
    );
}

/// BD-005: Esc closes Settings, and isn't a menu item.
#[test]
fn no_menu_item_has_esc() {
    for item in MENUS.iter().flat_map(|menu| menu.items) {
        let key = item.key().unwrap_or_default();
        assert!(
            !key.contains("Esc") && !key.contains('⎋'),
            "{} has Esc",
            item.title()
        );
    }
}

/// BD-005 criterion 9: the list holds each of E6 Code's own menu shortcuts once, with the keys the menu has, one
/// keycap per key, under the name and group screen 7 draws. The standard macOS items aren't listed.
#[test]
fn the_shortcut_list_holds_the_apps_own_menu_shortcuts() {
    assert_eq!(
        shortcut_list(MENUS),
        [Shortcut {
            name: "Open settings",
            group: Group::App,
            keys: vec!["⌘".to_owned(), ",".to_owned()],
        }]
    );
    let keys: Vec<String> = shortcut_list(MENUS)
        .iter()
        .map(|row| row.keys.concat())
        .collect();
    for standard in MENUS
        .iter()
        .flat_map(|menu| menu.items)
        .filter(|item| !matches!(item, Item::Own(_)))
        .filter_map(|item| item.key())
    {
        assert!(!keys.contains(&standard.to_owned()), "{standard} is listed");
    }
}

/// A shortcut a later slice adds to the menus shows in the list, without being written into it.
#[test]
fn a_shortcut_added_to_the_menus_is_in_the_list() {
    const ADDED: Command = Command {
        id: "test-added",
        title: "Added…",
        key: "⇧⌘K",
        key_equivalent: "CmdOrCtrl+Shift+K",
        name: "Added in a test",
        group: Group::Repositories,
    };
    let mut menus: Vec<Menu> = MENUS.to_vec();
    menus.push(Menu {
        title: "Test",
        items: &[Item::Own(&ADDED), Item::Separator, Item::Own(&ADDED)],
    });
    let list = shortcut_list(&menus);
    assert_eq!(list.len(), 2, "{list:?}");
    assert_eq!(
        list[1],
        Shortcut {
            name: "Added in a test",
            group: Group::Repositories,
            keys: vec!["⇧".to_owned(), "⌘".to_owned(), "K".to_owned()],
        }
    );
}

/// The page gets the list as JSON, with the groups as lower-case names.
#[test]
fn the_page_gets_the_list_as_json() {
    assert_eq!(
        serde_json::to_value(shortcut_list(MENUS)).unwrap(),
        serde_json::json!([{ "name": "Open settings", "group": "app", "keys": ["⌘", ","] }])
    );
}

/// Choosing Settings… in the menu, or pressing ⌘,, tells the page to open Settings. Other items tell the page nothing.
#[test]
fn the_settings_item_opens_settings_in_the_page() {
    assert_eq!(
        menu::page_script_for(SETTINGS.id),
        Some(OPEN_SETTINGS_SCRIPT)
    );
    assert_eq!(
        OPEN_SETTINGS_SCRIPT,
        r#"window.dispatchEvent(new Event("e6-open-settings"));"#
    );
    assert_eq!(menu::page_script_for("about"), None);
    let lib = read("src/lib.rs");
    assert!(lib.contains(".on_menu_event(menu::on_menu_event)"));
    assert!(lib.contains("menu::shortcuts"));
}

/// The Settings… item's script runs in the page when the item is chosen; other items run nothing there.
#[test]
fn choosing_settings_runs_its_script_in_the_page() {
    use screen::{Asked, Recorder};

    let screen = Recorder::default();
    menu::item_chosen(&screen, SETTINGS.id);
    assert_eq!(
        screen.take(),
        [Asked::Page(OPEN_SETTINGS_SCRIPT.to_owned())]
    );
    menu::item_chosen(&screen, "about");
    assert_eq!(screen.take(), []);
}

/// Separators only part groups of items, as in macOS's own menus.
#[test]
fn separators_only_part_groups_of_items() {
    for menu in MENUS {
        let separator = |at: Option<&Item>| at == Some(&Item::Separator);
        assert!(
            !separator(menu.items.first()) && !separator(menu.items.last()),
            "{} starts or ends with a separator",
            menu.title
        );
        assert!(
            !menu
                .items
                .windows(2)
                .any(|pair| pair.iter().all(|item| *item == Item::Separator)),
            "{} has two separators in a row",
            menu.title
        );
    }
}

/// The items are macOS's standard ones from the menu library, muda, and their keys are its defaults in version
/// 0.22.1, where they were read. Another version means reading its keys again.
#[test]
fn the_keys_are_those_of_the_menu_library_version_read() {
    let lock = read("../Cargo.lock");
    let muda = lock
        .split("[[package]]")
        .find(|package| package.contains("\nname = \"muda\"\n"))
        .expect("the app doesn't use muda");
    assert!(
        muda.contains("\nversion = \"0.22.1\"\n"),
        "muda isn't 0.22.1: {muda}"
    );
}

/// The core replaces the default menu bar with its own.
#[test]
fn the_core_sets_its_own_menu_bar() {
    assert!(read("src/lib.rs").contains(".menu(menu::build)"));
}

/// Every key combination the app reacts to: the menu items' keys, and anything else that reacts to a key, each
/// listed as where it is. The page, the core and plugins are the places that could react to one.
fn keys_the_app_reacts_to() -> Vec<String> {
    let mut keys: Vec<String> = MENUS
        .iter()
        .flat_map(|menu| menu.items)
        .filter_map(|item| item.key().map(str::to_owned))
        .collect();
    keys.extend(page_key_listeners());
    keys.extend(core_key_handlers());
    keys.extend(shortcut_plugins());
    keys.extend(web_view_zoom_keys());
    keys
}

/// The web view's own zoom keys (⌘+, ⌘- and ⌘0), which a window's config can turn on. The development config is
/// laid over the main one, so both are read.
fn web_view_zoom_keys() -> Vec<String> {
    ["tauri.conf.json", "tauri.dev.conf.json"]
        .iter()
        .flat_map(|file| {
            let config: serde_json::Value = serde_json::from_str(&read(file))
                .unwrap_or_else(|err| panic!("{file} isn't JSON: {err}"));
            let windows = config["app"]["windows"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            windows
                .into_iter()
                .filter(|window| window["zoomHotkeysEnabled"] == serde_json::Value::Bool(true))
                .map(|window| format!("web view zoom keys {file}: window {}", window["title"]))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The files in a folder of the repository and in its subfolders.
fn files_under(folder: &str) -> Vec<PathBuf> {
    fn walk(folder: &Path, files: &mut Vec<PathBuf>) {
        let entries = std::fs::read_dir(folder)
            .unwrap_or_else(|err| panic!("cannot list {}: {err}", folder.display()));
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, files);
            } else {
                files.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(&path(folder), &mut files);
    files
}

/// The page's code, without its tests: `src/`, except test files and test support, and `index.html`.
fn page_files() -> Vec<PathBuf> {
    let mut files = vec![path("../index.html")];
    files.extend(files_under("../src").into_iter().filter(|file| {
        let name = file.to_string_lossy();
        !name.contains(".test.") && !name.contains("/test-support/")
    }));
    files
}

/// The `onKeyDown` props that review let through, each with the file it is in, as the file's path from the repository.
const KEY_DOWN_PROPS: [(&str, &str); 2] = [
    ("src/App.tsx", "onKeyDown={closeOnEscape}"),
    ("src/dock/ThemeChip.tsx", "onKeyDown={moveOrClose}"),
];

/// Whether a line of the page's code in `file`, its path from the repository, listens for keys.
fn listens_for_keys(file: &str, line: &str) -> bool {
    let mut line = line.to_owned();
    for (reviewed, prop) in KEY_DOWN_PROPS {
        if file == reviewed {
            line = line.replace(prop, "");
        }
    }
    let lower = line.to_lowercase();
    ["keydown", "keyup", "keypress"]
        .iter()
        .any(|event| lower.contains(event))
}

/// BD-005: Esc closing Settings is the one key outside the menus, and BD-002's rule lets it through, since it has no
/// ⌘, ⌃ or ⌥. A focused element's `onKeyDown={...}` prop hears keys only while focus is inside that element, and the
/// page's tests check that each such handler does nothing with ⌘, ⌃ or ⌥ held. Only the reviewed props are let through
/// (review S2), each in its own file: a new one fails until it is reviewed and added to `KEY_DOWN_PROPS`. Every other
/// way of listening counts: a window or document listener, key-up, key-press, and capture props.
#[test]
fn only_a_reviewed_key_down_prop_is_let_through() {
    for (file, line) in [
        ("src/App.tsx", "      onKeyDown={closeOnEscape}"),
        (
            "src/dock/ThemeChip.tsx",
            "          onKeyDown={moveOrClose}",
        ),
    ] {
        assert!(!listens_for_keys(file, line), "{file}: {line} counts");
    }
    for (file, line) in [
        (
            "src/settings/Settings.tsx",
            "<section onKeyDown={closeOnEscape}>",
        ),
        ("src/App.tsx", "<div onKeyDown={openPalette}>"),
        (
            "src/App.tsx",
            "      onKeyDown={(event) => closeOnEscape(event)}",
        ),
        ("src/dock/ThemeChip.tsx", "<div onKeyDown={closeOnEscape}>"),
        (
            "src/App.tsx",
            r#"window.addEventListener("keydown", close);"#,
        ),
        (
            "src/App.tsx",
            r#"document.addEventListener("keydown", close, true);"#,
        ),
        ("src/App.tsx", r#"root.addEventListener("keyup", close);"#),
        ("src/App.tsx", "document.onkeydown = close;"),
        ("src/App.tsx", "<section onKeyUp={close}>"),
        ("src/App.tsx", "<section onKeyPress={close}>"),
        ("src/App.tsx", "<section onKeyDownCapture={close}>"),
        ("src/App.tsx", "onKeyDown={closeOnEscape} onKeyUp={close}"),
        ("src/App.tsx", "function closeOnKeyDown() {}"),
    ] {
        assert!(listens_for_keys(file, line), "{file}: {line} doesn't count");
    }
}

/// Each reviewed prop is in its file once, so the list names only props the page has.
#[test]
fn each_reviewed_key_down_prop_is_in_its_file_once() {
    for (file, prop) in KEY_DOWN_PROPS {
        let text = read_path(&path(&format!("../{file}")));
        assert_eq!(text.matches(prop).count(), 1, "{file}: {prop}");
    }
}

/// A page file's path from the repository, such as `src/App.tsx`.
fn repository_path(file: &Path) -> String {
    let page = path("..");
    let file = file.strip_prefix(&page).unwrap_or(file);
    file.to_string_lossy().into_owned()
}

/// A line that listens for keys in the page's code.
fn page_key_listeners() -> Vec<String> {
    let mut found = Vec::new();
    for file in page_files() {
        for (number, line) in read_path(&file).lines().enumerate() {
            if listens_for_keys(&repository_path(&file), line) {
                found.push(format!(
                    "page {}:{}: {}",
                    file.display(),
                    number + 1,
                    line.trim()
                ));
            }
        }
    }
    found
}

/// A line of the core's code that handles a key or sets up a key of its own.
fn core_key_handlers() -> Vec<String> {
    let mut found = Vec::new();
    for file in files_under("src") {
        for (number, line) in read_path(&file).lines().enumerate() {
            let code = line.trim();
            if code.starts_with("//") {
                continue;
            }
            if [
                "KeyboardInput",
                "ModifiersChanged",
                "accelerator",
                "Accelerator",
                "global_shortcut",
                "GlobalShortcut",
            ]
            .iter()
            .any(|word| code.contains(word))
            {
                found.push(format!("core {}:{}: {code}", file.display(), number + 1));
            }
        }
    }
    found
}

/// A plugin or package for keys that work outside the menus, in the core's or the page's dependencies.
fn shortcut_plugins() -> Vec<String> {
    ["../Cargo.lock", "Cargo.toml", "../package.json"]
        .iter()
        .flat_map(|file| {
            read(file)
                .lines()
                .filter(|line| line.contains("global-shortcut") || line.contains("global_shortcut"))
                .map(|line| format!("plugin {file}: {}", line.trim()))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn every_key_the_app_reacts_to_is_a_menu_items_key() {
    let menu_keys: Vec<&str> = MENUS
        .iter()
        .flat_map(|menu| menu.items)
        .filter_map(|item| item.key())
        .collect();
    let keys = keys_the_app_reacts_to();
    assert_eq!(
        keys.len(),
        menu_keys.len(),
        "the app reacts to keys outside the menus: {keys:#?}"
    );
    for key in &keys {
        assert!(
            menu_keys.contains(&key.as_str()),
            "{key} isn't a menu item's key"
        );
    }
}
