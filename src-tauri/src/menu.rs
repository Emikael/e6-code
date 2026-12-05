//! The menu bar (BD-002, "Menus and shortcuts"): the standard macOS menus and items with their standard keys, and the
//! app's own File item for ⌘O (BD-003). Every key combination the app reacts to is one of these items' key
//! equivalents; the page listens for no key combination.

use tauri::menu::{
    AboutMetadata, Menu as MenuBar, MenuItem, MenuItemKind, PredefinedMenuItem, Submenu,
    WINDOW_SUBMENU_ID,
};
use tauri::{AppHandle, Runtime};

/// One entry in a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// The app's own item, which opens the folder chooser (BD-003).
    AddRepository,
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
            Item::Hide,
            Item::HideOthers,
            Item::ShowAll,
            Item::Separator,
            Item::Quit,
        ],
    },
    Menu {
        title: "File",
        items: &[Item::AddRepository, Item::Separator, Item::CloseWindow],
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

/// The id the Add Repository item sends when it is chosen.
const ADD_REPOSITORY_ID: &str = "add-repository";

impl Item {
    /// The item's title in its menu.
    pub fn title(self) -> &'static str {
        match self {
            Self::AddRepository => "Add Repository…",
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

    /// The item's key equivalent, as macOS shows it in the menu. The standard items have the keys the menu library,
    /// muda 0.22.1, gives them on macOS; the app sets only its own item's key.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Self::AddRepository => Some("⌘O"),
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
            Self::About | Self::ShowAll | Self::Zoom | Self::BringAllToFront | Self::Separator => {
                None
            }
        }
    }

    /// The id the app's own item sends when it is chosen. macOS does the standard items' actions itself, so they
    /// have none.
    pub fn id(self) -> Option<&'static str> {
        match self {
            Self::AddRepository => Some(ADD_REPOSITORY_ID),
            _ => None,
        }
    }

    /// The app's own item that sends `id`.
    pub fn from_id(id: &str) -> Option<Item> {
        MENUS
            .iter()
            .flat_map(|menu| menu.items)
            .copied()
            .find(|item| item.id() == Some(id))
    }

    /// The app's own item, or the standard macOS item, which does the system's own action for it.
    fn build<R: Runtime>(self, app: &AppHandle<R>) -> tauri::Result<MenuItemKind<R>> {
        let title = Some(self.title());
        let standard = match self {
            // "CmdOrCtrl" is ⌘ on macOS, as `key` shows it.
            Self::AddRepository => {
                return MenuItem::with_id(
                    app,
                    ADD_REPOSITORY_ID,
                    self.title(),
                    true,
                    Some("CmdOrCtrl+O"),
                )
                .map(MenuItemKind::MenuItem);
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
        };
        standard.map(MenuItemKind::Predefined)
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
            submenu.append(&item.build(app)?)?;
        }
        bar.append(&submenu)?;
    }
    Ok(bar)
}
