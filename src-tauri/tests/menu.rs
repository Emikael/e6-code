//! BD-002, "Menus and shortcuts" and criterion 6: the menu bar has the standard macOS menus and items with their
//! standard keys, and every key combination the app reacts to is a menu item's key equivalent. BD-005 adds Settings…
//! (⌘,) to the E6 Code menu, and the list of shortcuts that Settings shows, built from the menus. BD-004 adds the
//! Repository menu, whose items are on only when they can act, and BD-006 adds Show in Finder and Remove to it.

#[path = "common/screen.rs"]
mod screen;

use std::path::{Path, PathBuf};

use e6_code::menu::{
    self, ADD_REPOSITORY, Command, Group, Item, MENUS, Menu, OPEN_SETTINGS_SCRIPT, Place, SETTINGS,
    Shortcut, shortcut_list,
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

/// BD-003, "Changes to earlier slices": the File menu gains the item for ⌘O. Its title is decision 0004's.
const ADD_ITEM: (&str, &str) = ("Add Repository…", "⌘O");

/// BD-004, "Menus and shortcuts": the Repository menu's items, the five places in order, then the previous and the next
/// repository. The titles are decision 0007's: screen 7's row names, in the Mac's title style.
const REPOSITORY_ITEMS: [(&str, &str); 7] = [
    ("Go to Overview", "⌘1"),
    ("Go to Pull Requests", "⌘2"),
    ("Go to Code", "⌘3"),
    ("Go to Agents at Work", "⌘4"),
    ("Go to Branches", "⌘5"),
    ("Previous Repository", "⌃⌘↑"),
    ("Next Repository", "⌃⌘↓"),
];

/// BD-002's list, with BD-005's Settings… (⌘,) in the E6 Code menu, BD-003's ⌘O item in the File menu, and one
/// Repository menu holding BD-004's items and BD-006's (BD-004, "Built beside BD-006"). BD-005 says only "in the E6
/// Code menu"; it stands after About, between separators, where Mac apps put it. Neither BD-004 nor BD-006 places the
/// Repository menu; it stands after Edit, before Window, where Mac apps put their own menus (decisions 0006 and 0007).
/// BD-006's items follow BD-004's (decision 0007).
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
    assert!(
        read("../docs/behaviour/BD-003-add-repository.md")
            .contains("The File menu gains the item for ⌘O"),
        "BD-003 no longer adds the ⌘O item to the File menu"
    );
    let (_, file) = described
        .iter_mut()
        .find(|(title, _)| title == "File")
        .expect("the description has no File menu");
    file.insert(0, (ADD_ITEM.0.to_owned(), Some(ADD_ITEM.1.to_owned())));
    assert!(
        read("../docs/behaviour/BD-004-dock-and-places.md")
            .contains("Each is a menu item in the **Repository** menu in the menu bar."),
        "BD-004 no longer adds the Repository menu"
    );
    assert!(
        read("../docs/behaviour/BD-006-remove-repository.md").contains(
            "Both hold **Show in Finder** and **Remove from E6 Code…**. Neither has a shortcut."
        ),
        "BD-006 no longer gives the Repository menu these items"
    );
    assert!(
        read("../docs/behaviour/BD-004-dock-and-places.md")
            .contains("The menu bar has one Repository menu, holding the items of both slices."),
        "BD-004 no longer asks for one Repository menu"
    );
    let edit = described
        .iter()
        .position(|(title, _)| title == "Edit")
        .expect("the description has no Edit menu");
    let mut repository: Vec<(String, Option<String>)> = REPOSITORY_ITEMS
        .iter()
        .map(|(title, key)| ((*title).to_owned(), Some((*key).to_owned())))
        .collect();
    repository.extend([
        ("Show in Finder".to_owned(), None),
        ("Remove from E6 Code…".to_owned(), None),
    ]);
    described.insert(edit + 1, ("Repository".to_owned(), repository));
    assert_eq!(built_menus(), described);
}

/// BD-004 criterion 4: an item is off when it can't act. Every Repository item is off with no repository; "previous"
/// is off while the first repository in the dock is open, "next" while the last is, and both with only one. The app's
/// other items are always on.
#[test]
fn a_repository_item_is_on_only_when_it_can_act() {
    let repository = MENUS
        .iter()
        .find(|menu| menu.title == "Repository")
        .expect("there is no Repository menu");
    let on = |count: usize, open: Option<usize>| -> Vec<&str> {
        repository
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Own(command) if command.can_act(count, open) => Some(command.key),
                _ => None,
            })
            .collect()
    };
    let places = ["⌘1", "⌘2", "⌘3", "⌘4", "⌘5"];
    assert_eq!(on(0, None), Vec::<&str>::new(), "no repository");
    assert_eq!(on(1, Some(0)), places, "one repository");
    assert_eq!(
        on(3, Some(0)),
        [&places[..], &["⌃⌘↓"]].concat(),
        "the first"
    );
    assert_eq!(
        on(3, Some(1)),
        [&places[..], &["⌃⌘↑", "⌃⌘↓"]].concat(),
        "one in the middle"
    );
    assert_eq!(on(3, Some(2)), [&places[..], &["⌃⌘↑"]].concat(), "the last");
    for command in [&SETTINGS, &ADD_REPOSITORY] {
        assert!(command.can_act(0, None), "{} is off", command.title);
        assert!(command.can_act(2, Some(1)), "{} is off", command.title);
    }
}

/// The page hears each place by the name it uses for it.
#[test]
fn the_page_gets_each_place_by_name() {
    assert_eq!(
        serde_json::to_value([
            Place::Overview,
            Place::PullRequests,
            Place::Code,
            Place::AgentsAtWork,
            Place::Branches,
        ])
        .unwrap(),
        serde_json::json!([
            "overview",
            "pull-requests",
            "code",
            "agents-at-work",
            "branches"
        ])
    );
}

/// BD-006: the Repository menu's Show in Finder and Remove from E6 Code… have no shortcut, so Settings' shortcut list
/// doesn't name them. Since BD-004 shares the menu, the list holds BD-004's Repository items and nothing else from it.
#[test]
fn the_shortcut_list_holds_the_repository_items_with_keys_and_none_without() {
    let names: Vec<&str> = e6_code::menu::shortcuts()
        .iter()
        .map(|row| row.name)
        .collect();
    assert_eq!(
        names,
        [
            "Open settings",
            "Add a repository folder",
            "Go to a place: Overview, Pull requests, Code, Agents at work, Branches",
            "Previous repository",
            "Next repository",
        ]
    );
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

/// The keycaps of a row, from their text.
fn caps(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

/// BD-005 criterion 9: the list holds each of E6 Code's own menu shortcuts once, with the keys the menu has, one
/// keycap per key, under the name and group screen 7 draws. The standard macOS items aren't listed. BD-005, "Meeting
/// points": BD-003 merged first, so ⌘O, its Add Repository… item, is in the App group, in menu order. BD-004 changes
/// the criterion: the Repositories group's three rows as screen 7 draws them, where the five place shortcuts share one
/// row, which counts as each listed once.
#[test]
fn the_shortcut_list_holds_the_apps_own_menu_shortcuts() {
    assert_eq!(
        shortcut_list(MENUS),
        [
            Shortcut {
                name: "Open settings",
                group: Group::App,
                keys: caps(&["⌘", ","]),
            },
            Shortcut {
                name: "Add a repository folder",
                group: Group::App,
                keys: caps(&["⌘", "O"]),
            },
            Shortcut {
                name: "Go to a place: Overview, Pull requests, Code, Agents at work, Branches",
                group: Group::Repositories,
                keys: caps(&["⌘", "1–5"]),
            },
            Shortcut {
                name: "Previous repository",
                group: Group::Repositories,
                keys: caps(&["⌃", "⌘", "↑"]),
            },
            Shortcut {
                name: "Next repository",
                group: Group::Repositories,
                keys: caps(&["⌃", "⌘", "↓"]),
            },
        ]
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
        ..SETTINGS
    };
    let mut menus: Vec<Menu> = MENUS.to_vec();
    menus.push(Menu {
        title: "Test",
        items: &[Item::Own(&ADDED), Item::Separator, Item::Own(&ADDED)],
    });
    let list = shortcut_list(&menus);
    assert_eq!(list.len(), shortcut_list(MENUS).len() + 1, "{list:?}");
    assert_eq!(
        list[list.len() - 1],
        Shortcut {
            name: "Added in a test",
            group: Group::Repositories,
            keys: vec!["⇧".to_owned(), "⌘".to_owned(), "K".to_owned()],
        }
    );
}

/// BD-004, "Changes to earlier slices": items that share a row name share one row, with the modifiers they share and
/// their keys from the first to the last. Items whose modifiers differ keep their own rows.
#[test]
fn items_that_share_a_name_share_one_row() {
    const FIRST: Command = Command {
        id: "test-first",
        title: "First",
        key: "⌥⌘1",
        key_equivalent: "CmdOrCtrl+Alt+1",
        name: "Go to a test place",
        group: Group::Repositories,
        ..SETTINGS
    };
    const SECOND: Command = Command {
        id: "test-second",
        title: "Second",
        key: "⌥⌘2",
        key_equivalent: "CmdOrCtrl+Alt+2",
        ..FIRST
    };
    const THIRD: Command = Command {
        id: "test-third",
        title: "Third",
        key: "⌥⌘3",
        key_equivalent: "CmdOrCtrl+Alt+3",
        ..FIRST
    };
    const OTHER: Command = Command {
        id: "test-other",
        title: "Other",
        key: "⇧⌘4",
        key_equivalent: "CmdOrCtrl+Shift+4",
        ..FIRST
    };
    let mut menus: Vec<Menu> = MENUS.to_vec();
    menus.push(Menu {
        title: "Test",
        items: &[
            Item::Own(&FIRST),
            Item::Own(&SECOND),
            Item::Separator,
            Item::Own(&THIRD),
            Item::Own(&OTHER),
        ],
    });
    let list = shortcut_list(&menus);
    let added = &list[shortcut_list(MENUS).len()..];
    assert_eq!(
        added,
        [
            Shortcut {
                name: "Go to a test place",
                group: Group::Repositories,
                keys: caps(&["⌥", "⌘", "1–3"]),
            },
            Shortcut {
                name: "Go to a test place",
                group: Group::Repositories,
                keys: caps(&["⇧", "⌘", "4"]),
            },
        ]
    );
}

/// The page gets the list as JSON, with the groups as lower-case names.
#[test]
fn the_page_gets_the_list_as_json() {
    assert_eq!(
        serde_json::to_value(shortcut_list(MENUS)).unwrap(),
        serde_json::json!([
            { "name": "Open settings", "group": "app", "keys": ["⌘", ","] },
            { "name": "Add a repository folder", "group": "app", "keys": ["⌘", "O"] },
            {
                "name": "Go to a place: Overview, Pull requests, Code, Agents at work, Branches",
                "group": "repositories",
                "keys": ["⌘", "1–5"],
            },
            { "name": "Previous repository", "group": "repositories", "keys": ["⌃", "⌘", "↑"] },
            { "name": "Next repository", "group": "repositories", "keys": ["⌃", "⌘", "↓"] },
        ])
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
    assert!(lib.contains("menu::on_menu_event(app, event)"));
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

/// BD-003: ⌘O is a File menu item, the app's own rather than one of macOS's standard ones, so the core takes it.
#[test]
fn the_core_takes_the_file_menus_own_item_and_has_the_folder_chooser() {
    let lib = read("src/lib.rs");
    assert!(
        lib.contains(".on_menu_event("),
        "the core takes no menu item"
    );
    assert!(
        lib.contains(".plugin(tauri_plugin_dialog::init())"),
        "the core has no folder chooser"
    );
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

/// The one way the page may hear keys: a key-down prop on an element, which hears only the keys pressed while focus is
/// inside it. BD-002 doesn't count plain keys inside a focused control as shortcuts; the page's tests check that each
/// such handler does nothing with ⌘, ⌃ or ⌥ held.
const FOCUSED_KEY_PROP: &str = "onKeyDown={";

/// The page's files that may hear keys through such a prop, each with how many it has: the dock's list (↑, ↓ and
/// Return), an offer or message (Esc), the shell while Settings is open (Esc), the theme chip's menu, the space's
/// tabs (← and →, BD-004), 5b's options (the arrow keys, BD-010) and Settings › Agents' edits (Return and Esc in a
/// rename's field and its buttons, and in a new agent's row, BD-010). Another one, in these files or any other, is a
/// change to this list, for review.
const FOCUSED_KEY_SITES: [(&str, usize); 7] = [
    ("../src/dock-list.tsx", 1),
    ("../src/prompt.tsx", 1),
    ("../src/App.tsx", 1),
    ("../src/dock/ThemeChip.tsx", 1),
    ("../src/space.tsx", 1),
    ("../src/who-works.tsx", 1),
    ("../src/settings/Agents.tsx", 3),
];

/// The one listener on the document that the page may have: 5b's Return, as its lines read. BD-010 makes Return the
/// page's default key, "from anywhere on the page", focus on the page itself included, which no focused element's
/// prop hears. BD-002 asks only that ⌘, ⌃ and ⌥ combinations are menu items, and plain Return isn't one; the listener
/// does nothing with a modifier held (the page's tests check it). Any other such line, here or in another file, is
/// still found.
const RETURN_ON_5B: (&str, [&str; 2]) = (
    "../src/who-works.tsx",
    [
        r#"document.addEventListener("keydown", onKey);"#,
        r#"return () => document.removeEventListener("keydown", onKey);"#,
    ],
);

/// Whether a line of the page's code hears keys in another way: a listener on the window or the document, a key-up or
/// key-press, or a key-down named any other way.
fn hears_keys_beyond_focus(line: &str) -> bool {
    let lower = line.replace(FOCUSED_KEY_PROP, "").to_lowercase();
    ["keydown", "keyup", "keypress"]
        .iter()
        .any(|event| lower.contains(event))
}

#[test]
fn the_key_scan_lets_only_a_focused_elements_key_down_prop_through() {
    for line in [
        r#"<ul className="repository-list" onKeyDown={moveOrOpen}>"#,
        "      onKeyDown={leaveOnEsc}",
        "const label = 'Add a repository';",
    ] {
        assert!(!hears_keys_beyond_focus(line), "{line}");
    }
    for line in [
        r#"window.addEventListener("keydown", listener);"#,
        "document.addEventListener('keyup', listener);",
        "document.onkeydown = listener;",
        "<input onKeyPress={type} />",
        "<div onKeyUp={leave}>",
        "<div onKeyDownCapture={leave}>",
        "<div onKeyDown={a} onKeyUp={b}>",
        "useHotkeys('keydown', open);",
    ] {
        assert!(hears_keys_beyond_focus(line), "{line}");
    }
}

/// A line that hears keys in the page's code, other than through a focused element's key-down prop.
fn page_key_listeners() -> Vec<String> {
    page_files()
        .iter()
        .flat_map(|file| key_listeners_in(file, &read_path(file)))
        .collect()
}

/// The lines of the page's file `file`, whose code is `code`, that hear keys other than through a focused element's
/// key-down prop, and the file itself when it has a different number of key-down props than `FOCUSED_KEY_SITES` names.
fn key_listeners_in(file: &Path, code: &str) -> Vec<String> {
    // Each of 5b's two lines passes once; a second copy is found like any other listener.
    let mut excepted = [false; 2];
    let mut found: Vec<String> = code
        .lines()
        .enumerate()
        .filter(|(_, line)| hears_keys_beyond_focus(line))
        .filter(|(_, line)| {
            let Some(at) = RETURN_ON_5B
                .1
                .iter()
                .position(|named| *named == line.trim())
            else {
                return true;
            };
            if path(RETURN_ON_5B.0) != file || excepted[at] {
                return true;
            }
            excepted[at] = true;
            false
        })
        .map(|(number, line)| format!("page {}:{}: {}", file.display(), number + 1, line.trim()))
        .collect();
    let named = FOCUSED_KEY_SITES
        .iter()
        .find(|(site, _)| path(site) == file)
        .map_or(0, |(_, count)| *count);
    let props = code.matches(FOCUSED_KEY_PROP).count();
    if props != named {
        found.push(format!(
            "page {}: {props} key-down props, where FOCUSED_KEY_SITES names {named}",
            file.display()
        ));
    }
    found
}

#[test]
fn the_key_scan_lets_a_key_down_prop_through_only_where_one_is_named() {
    let named = "      onKeyDown={(event) => leaveOnEscape(event)}";
    assert!(key_listeners_in(&path("../src/prompt.tsx"), named).is_empty());
    let wrapper = r#"<div className="shell" onKeyDown={leave}>"#;
    assert_eq!(
        key_listeners_in(&path("../src/first-run.tsx"), wrapper).len(),
        1,
        "a key-down prop in a file that has none named"
    );
    let second = format!("{named}\n<p onKeyDown={{leave}}>");
    assert_eq!(
        key_listeners_in(&path("../src/prompt.tsx"), &second).len(),
        1,
        "a second key-down prop in a file that has one named"
    );
}

#[test]
fn the_key_scan_lets_through_only_5bs_return_listener() {
    // 5b's file has its options' key-down prop, named in FOCUSED_KEY_SITES, beside any listener.
    let in_5b = |code: &str| {
        let with_prop = format!("      onKeyDown={{onMove}}\n{code}");
        key_listeners_in(&path("../src/who-works.tsx"), &with_prop)
    };
    let listener = r#"    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);"#;
    assert!(in_5b(listener).is_empty(), "5b's Return listener");
    assert_eq!(
        key_listeners_in(&path("../src/first-run.tsx"), listener).len(),
        2,
        "the same listener in another file"
    );
    let window = r#"    window.addEventListener("keydown", onKey);"#;
    assert_eq!(in_5b(window).len(), 1, "a window listener in 5b's file");
    let other = r#"    document.addEventListener("keydown", onOther);"#;
    assert_eq!(
        in_5b(other).len(),
        1,
        "another document listener in 5b's file"
    );
    let twice = format!("{listener}\n{listener}");
    assert_eq!(
        in_5b(&twice).len(),
        2,
        "a second copy of 5b's Return listener in its file"
    );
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
