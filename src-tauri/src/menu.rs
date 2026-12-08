//! The menu bar (BD-002, "Menus and shortcuts"): the standard macOS menus and items with their standard keys, and the
//! app's own items, each with its key: Settings… (BD-005) and File's Add Repository… for ⌘O (BD-003). Every key
//! combination the app reacts to is one of these items' key equivalents; the page listens for no key but Esc (BD-005).
//! Settings lists the app's own items' keys (BD-005, "Keyboard shortcuts"). The Repository menu's items act on the open
//! repository and have no key (BD-006); the dock item's menu holds the same items, with ids of its own.

use serde::Serialize;
use tauri::menu::{
    AboutMetadata, Menu as MenuBar, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
    WINDOW_SUBMENU_ID,
};
use tauri::{AppHandle, Runtime};

use crate::screen::Screen;

/// A group of Settings' shortcut list, in the order the list shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    App,
    Repositories,
}

/// A menu item of the app's own: what it shows in its menu, and how Settings' shortcut list names it.
#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    /// The item's id, which its menu events carry.
    pub id: &'static str,
    /// The item's title in its menu.
    pub title: &'static str,
    /// The item's key, as macOS shows it in the menu.
    pub key: &'static str,
    /// The same key as the menu library takes it.
    pub key_equivalent: &'static str,
    /// The row's name in the shortcut list, as screen 7 draws it.
    pub name: &'static str,
    pub group: Group,
}

/// Settings… (BD-005).
pub const SETTINGS: Command = Command {
    id: "settings",
    title: "Settings…",
    key: "⌘,",
    key_equivalent: "CmdOrCtrl+,",
    name: "Open settings",
    group: Group::App,
};

/// Add Repository… in the File menu, which opens the folder chooser (BD-003). Its title is decision 0004's.
pub const ADD_REPOSITORY: Command = Command {
    id: "add-repository",
    title: "Add Repository…",
    key: "⌘O",
    key_equivalent: "CmdOrCtrl+O",
    name: "Add a repository folder",
    group: Group::App,
};

/// A menu item of the app's own with no key, which the core acts on: the Repository menu's (BD-006).
#[derive(Debug, PartialEq, Eq)]
pub struct Action {
    pub id: &'static str,
    pub title: &'static str,
}

impl Action {
    /// The item's id in the dock item menu numbered `menu`, as "dock-remove-repository:3".
    pub fn numbered(&self, menu: u64) -> String {
        format!("{}:{menu}", self.id)
    }

    /// The number of the dock item menu that the item `id` came from, when `id` is this item's numbered id.
    pub fn menu_number(&self, id: &str) -> Option<u64> {
        let number = id.strip_prefix(self.id)?.strip_prefix(':')?;
        if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        number.parse().ok()
    }
}

/// Show in Finder, for the open repository.
pub const SHOW_IN_FINDER: Action = Action {
    id: "show-in-finder",
    title: "Show in Finder",
};

/// Remove from E6 Code…, for the open repository.
pub const REMOVE_REPOSITORY: Action = Action {
    id: "remove-repository",
    title: "Remove from E6 Code…",
};

/// Show in Finder, in a dock item's menu, for that item.
pub const DOCK_SHOW_IN_FINDER: Action = Action {
    id: "dock-show-in-finder",
    title: SHOW_IN_FINDER.title,
};

/// Remove from E6 Code…, in a dock item's menu, for that item.
pub const DOCK_REMOVE: Action = Action {
    id: "dock-remove-repository",
    title: REMOVE_REPOSITORY.title,
};

/// What Show in Finder says, off, while the folder is missing (decision 0006).
pub const FOLDER_NOT_FOUND: &str = "Folder not found";

/// The script that tells the page to open Settings.
pub const OPEN_SETTINGS_SCRIPT: &str = r#"window.dispatchEvent(new Event("e6-open-settings"));"#;

/// One entry in a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// An item of the app's own.
    Own(&'static Command),
    /// An item of the app's own with no key. It starts off; the core turns it on while it applies.
    Action(&'static Action),
    About,
    Hide,
    HideOthers,
    ShowAll,
    Quit,
    CloseWindow,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Minimize,
    Zoom,
    BringAllToFront,
    /// A line between two groups of items.
    Separator,
}

/// A menu in the menu bar: its title and its entries, in order.
#[derive(Clone, Copy, Debug)]
pub struct Menu {
    pub title: &'static str,
    pub items: &'static [Item],
}

/// The menu bar, menu by menu. The first menu is the app's own; macOS shows it under the app's name.
pub const MENUS: &[Menu] = &[
    Menu {
        title: "E6 Code",
        items: &[
            Item::About,
            Item::Separator,
            Item::Own(&SETTINGS),
            Item::Separator,
            Item::Hide,
            Item::HideOthers,
            Item::ShowAll,
            Item::Separator,
            Item::Quit,
        ],
    },
    Menu {
        title: "File",
        items: &[
            Item::Own(&ADD_REPOSITORY),
            Item::Separator,
            Item::CloseWindow,
        ],
    },
    Menu {
        title: "Edit",
        items: &[
            Item::Undo,
            Item::Redo,
            Item::Separator,
            Item::Cut,
            Item::Copy,
            Item::Paste,
            Item::SelectAll,
        ],
    },
    Menu {
        title: "Repository",
        items: &[
            Item::Action(&SHOW_IN_FINDER),
            Item::Action(&REMOVE_REPOSITORY),
        ],
    },
    Menu {
        title: "Window",
        items: &[
            Item::Minimize,
            Item::Zoom,
            Item::Separator,
            Item::BringAllToFront,
        ],
    },
];

/// The title of the Window menu, which macOS fills with the open windows.
const WINDOW_MENU: &str = "Window";

impl Item {
    /// The item's title in its menu.
    pub fn title(self) -> &'static str {
        match self {
            Self::Own(command) => command.title,
            Self::Action(action) => action.title,
            Self::About => "About E6 Code",
            Self::Hide => "Hide E6 Code",
            Self::HideOthers => "Hide Others",
            Self::ShowAll => "Show All",
            Self::Quit => "Quit E6 Code",
            Self::CloseWindow => "Close Window",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Cut => "Cut",
            Self::Copy => "Copy",
            Self::Paste => "Paste",
            Self::SelectAll => "Select All",
            Self::Minimize => "Minimize",
            Self::Zoom => "Zoom",
            Self::BringAllToFront => "Bring All to Front",
            Self::Separator => "",
        }
    }

    /// The item's key equivalent, as macOS shows it in the menu. For the standard items, these are the keys the menu
    /// library, muda 0.22.1, gives each on macOS. The app's own items have the keys they name.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Self::Own(command) => Some(command.key),
            Self::Hide => Some("⌘H"),
            Self::HideOthers => Some("⌥⌘H"),
            Self::Quit => Some("⌘Q"),
            Self::CloseWindow => Some("⌘W"),
            Self::Undo => Some("⌘Z"),
            Self::Redo => Some("⇧⌘Z"),
            Self::Cut => Some("⌘X"),
            Self::Copy => Some("⌘C"),
            Self::Paste => Some("⌘V"),
            Self::SelectAll => Some("⌘A"),
            Self::Minimize => Some("⌘M"),
            Self::Action(_)
            | Self::About
            | Self::ShowAll
            | Self::Zoom
            | Self::BringAllToFront
            | Self::Separator => None,
        }
    }

    /// The id the app's own items send when they are chosen. macOS does the standard items' actions itself, so they
    /// have none.
    pub fn id(self) -> Option<&'static str> {
        match self {
            Self::Own(command) => Some(command.id),
            Self::Action(action) => Some(action.id),
            _ => None,
        }
    }

    /// Adds the item to `submenu`: a standard item does the system's own action for it, and the app's own items send
    /// their id with a menu event.
    fn append_to<R: Runtime>(self, app: &AppHandle<R>, submenu: &Submenu<R>) -> tauri::Result<()> {
        match self {
            Self::Own(command) => submenu.append(&MenuItem::with_id(
                app,
                command.id,
                command.title,
                true,
                Some(command.key_equivalent),
            )?),
            Self::Action(action) => submenu.append(&MenuItem::with_id(
                app,
                action.id,
                action.title,
                false,
                None::<&str>,
            )?),
            item => submenu.append(&item.build_standard(app)?),
        }
    }

    /// The standard macOS item, which does the system's own action for it.
    fn build_standard<R: Runtime>(
        self,
        app: &AppHandle<R>,
    ) -> tauri::Result<PredefinedMenuItem<R>> {
        let title = Some(self.title());
        match self {
            Self::Own(_) | Self::Action(_) => {
                unreachable!("an item of the app's own isn't a standard item")
            }
            Self::About => {
                let about = AboutMetadata {
                    name: Some(app.package_info().name.clone()),
                    version: Some(app.package_info().version.to_string()),
                    ..AboutMetadata::default()
                };
                PredefinedMenuItem::about(app, title, Some(about))
            }
            Self::Hide => PredefinedMenuItem::hide(app, title),
            Self::HideOthers => PredefinedMenuItem::hide_others(app, title),
            Self::ShowAll => PredefinedMenuItem::show_all(app, title),
            Self::Quit => PredefinedMenuItem::quit(app, title),
            Self::CloseWindow => PredefinedMenuItem::close_window(app, title),
            Self::Undo => PredefinedMenuItem::undo(app, title),
            Self::Redo => PredefinedMenuItem::redo(app, title),
            Self::Cut => PredefinedMenuItem::cut(app, title),
            Self::Copy => PredefinedMenuItem::copy(app, title),
            Self::Paste => PredefinedMenuItem::paste(app, title),
            Self::SelectAll => PredefinedMenuItem::select_all(app, title),
            Self::Minimize => PredefinedMenuItem::minimize(app, title),
            Self::Zoom => PredefinedMenuItem::zoom(app, title),
            Self::BringAllToFront => PredefinedMenuItem::bring_all_to_front(app, title),
            Self::Separator => PredefinedMenuItem::separator(app),
        }
    }
}

/// Builds the menu bar from `MENUS`. It replaces the default menu bar the app would have otherwise. The About item
/// names the app and its version; macOS adds the app's icon.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<MenuBar<R>> {
    let bar = MenuBar::new(app)?;
    for menu in MENUS {
        // macOS takes a windows menu only from the installed menu bar, so the app can't name it while building the
        // bar. Tauri names the submenu with this id once it has installed the bar.
        let submenu = if menu.title == WINDOW_MENU {
            Submenu::with_id(app, WINDOW_SUBMENU_ID, menu.title, true)?
        } else {
            Submenu::new(app, menu.title, true)?
        };
        for item in menu.items {
            item.append_to(app, &submenu)?;
        }
        bar.append(&submenu)?;
    }
    Ok(bar)
}

/// A row of Settings' shortcut list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Shortcut {
    pub name: &'static str,
    pub group: Group,
    /// The keys, one keycap each: the modifiers, then the key.
    pub keys: Vec<String>,
}

/// The shortcut list of `menus`: each of the app's own items once, in menu order, with the keys its menu shows. The
/// standard macOS items aren't listed.
pub fn shortcut_list(menus: &[Menu]) -> Vec<Shortcut> {
    let mut list: Vec<Shortcut> = Vec::new();
    let mut listed: Vec<&str> = Vec::new();
    for item in menus.iter().flat_map(|menu| menu.items) {
        let Item::Own(command) = item else {
            continue;
        };
        if listed.contains(&command.id) {
            continue;
        }
        listed.push(command.id);
        list.push(Shortcut {
            name: command.name,
            group: command.group,
            keys: keycaps(command.key),
        });
    }
    list
}

/// A key as macOS shows it, one keycap per key: each modifier sign, then the rest.
fn keycaps(key: &str) -> Vec<String> {
    let rest = key.trim_start_matches(['⌃', '⌥', '⇧', '⌘']);
    let mut caps: Vec<String> = key[..key.len() - rest.len()]
        .chars()
        .map(String::from)
        .collect();
    caps.push(rest.to_owned());
    caps
}

/// The app's shortcut list, for Settings.
#[tauri::command]
pub fn shortcuts() -> Vec<Shortcut> {
    shortcut_list(MENUS)
}

/// The script that tells the page that one of the app's own items was chosen, by the item's id; none for other items.
pub fn page_script_for(id: &str) -> Option<&'static str> {
    (id == SETTINGS.id).then_some(OPEN_SETTINGS_SCRIPT)
}

/// Passes the app's own menu items on to the page.
pub fn on_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    item_chosen(app, event.id().as_ref());
}

/// The menu item `id` was chosen: one of the app's own items is passed on to the page; others do nothing here.
pub fn item_chosen(screen: &impl Screen, id: &str) {
    if let Some(script) = page_script_for(id) {
        screen.run_in_page(script);
    }
}
