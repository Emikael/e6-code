//! The user's theme choice (BD-005): System, Light or Dark, kept between runs in a file of its own. The core holds the
//! choice and macOS's own appearance, and marks the page with both: once the app draws in a chosen theme, the page
//! can't read macOS's appearance itself. The app asks macOS to draw its own parts (menus, alerts, the About window,
//! the folder chooser) in the chosen theme, and paints the window's background in the theme shown.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Runtime};

use crate::appearance::Appearance;
use crate::store::{Found, Store};
use crate::{MAIN_WINDOW, paint_background};

/// The stored file that holds the theme choice.
pub const SETTINGS_FILE: &str = "settings.json";

/// The theme the user chose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Choice {
    /// Follows macOS's appearance.
    #[default]
    System,
    Light,
    Dark,
}

impl Choice {
    /// The theme the window shows for this choice while macOS's appearance is `macos`.
    pub fn shown(self, macos: Appearance) -> Appearance {
        match self {
            Choice::System => macos,
            Choice::Light => Appearance::Light,
            Choice::Dark => Appearance::Dark,
        }
    }

    /// The theme the app asks macOS to draw its own parts in: none for System, so they follow macOS.
    pub fn app_theme(self) -> Option<tauri::Theme> {
        match self {
            Choice::System => None,
            Choice::Light => Some(tauri::Theme::Light),
            Choice::Dark => Some(tauri::Theme::Dark),
        }
    }
}

/// What the settings file holds.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    theme: Choice,
}

/// The theme choice of one run, and where it is kept.
#[derive(Debug)]
pub struct ThemeChoice {
    store: Option<Store>,
    choice: Choice,
}

impl ThemeChoice {
    /// Reads the choice kept in `folder`. With no folder, nothing stored or nothing readable, the choice is System.
    /// With `fresh`, the stored choice is set aside first.
    pub fn start(folder: Option<&Path>, fresh: bool) -> ThemeChoice {
        let Some(folder) = folder else {
            return ThemeChoice {
                store: None,
                choice: Choice::System,
            };
        };
        // The settings file is new in data version 2, so there is no older one to upgrade.
        let (store, found) = if fresh {
            Store::open_fresh::<Settings>(folder, SETTINGS_FILE)
        } else {
            Store::open::<Settings>(folder, SETTINGS_FILE)
        };
        let choice = match found {
            Found::Data(settings) | Found::Upgraded { data: settings, .. } => settings.theme,
            Found::Nothing
            | Found::SetAside { .. }
            | Found::Newer { .. }
            | Found::LeftAlone { .. } => Choice::System,
        };
        ThemeChoice {
            store: Some(store),
            choice,
        }
    }

    /// The current choice.
    pub fn choice(&self) -> Choice {
        self.choice
    }

    /// Makes `choice` the current one, then saves it. A choice that can't be saved still applies for this run, and
    /// the user sees no message.
    pub fn choose(&mut self, choice: Choice) {
        self.choice = choice;
        if let Some(store) = &self.store
            && let Err(err) = store.save(&Settings { theme: choice })
        {
            eprintln!("E6 Code couldn't save the theme choice: {err}");
        }
    }
}

/// The theme of one run: the choice, and macOS's own appearance.
#[derive(Debug)]
pub struct Theme {
    choice: ThemeChoice,
    macos: Appearance,
}

impl Theme {
    /// Reads the choice kept in `folder` (see `ThemeChoice::start`), with macOS's appearance `macos` at start.
    pub fn start(folder: Option<&Path>, fresh: bool, macos: Appearance) -> Theme {
        Theme {
            choice: ThemeChoice::start(folder, fresh),
            macos,
        }
    }

    pub fn choice(&self) -> Choice {
        self.choice.choice()
    }

    /// macOS's own appearance, whatever the choice.
    pub fn macos(&self) -> Appearance {
        self.macos
    }

    /// The theme the window shows.
    pub fn shown(&self) -> Appearance {
        self.choice().shown(self.macos)
    }

    /// Makes `choice` the current one and saves it (see `ThemeChoice::choose`).
    pub fn choose(&mut self, choice: Choice) {
        self.choice.choose(choice);
    }

    /// Records that macOS's appearance is now `macos`.
    pub fn macos_changed(&mut self, macos: Appearance) {
        self.macos = macos;
    }

    /// The window's own theme changed to `window`. With System chosen, the window draws in macOS's appearance, so this
    /// is macOS's appearance now; with Light or Dark chosen it says nothing about macOS. Returns whether macOS's
    /// appearance changed.
    pub fn window_theme_changed(&mut self, window: Appearance) -> bool {
        if self.choice() != Choice::System || self.macos == window {
            return false;
        }
        self.macos = window;
        true
    }

    /// The script that marks the page with this theme (see `page_script`).
    pub fn page_script(&self) -> String {
        page_script(self.choice(), self.macos)
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            choice: self.choice(),
            shown: self.shown(),
            script: self.page_script(),
        }
    }
}

/// What the calls into Tauri need from the run's theme, copied out so that no lock is held across them. macOS can tell
/// the window of a theme change while `set_theme` runs, on the same thread, and that handler takes the lock too.
pub(crate) struct Snapshot {
    choice: Choice,
    shown: Appearance,
    script: String,
}

/// Changes the run's theme with `change` under its lock, and returns what `change` gave with a snapshot taken after.
/// The lock is released when this returns. `None` when the app keeps no theme.
pub(crate) fn update<R: Runtime, T>(
    app: &AppHandle<R>,
    change: impl FnOnce(&mut Theme) -> T,
) -> Option<(T, Snapshot)> {
    let state = app.try_state::<Mutex<Theme>>()?;
    let mut theme = state.lock().unwrap_or_else(PoisonError::into_inner);
    let given = change(&mut theme);
    Some((given, theme.snapshot()))
}

/// The script that marks the page's root with the choice, `data-theme-choice`, and macOS's own appearance,
/// `data-macos-appearance`, then tells the page with an `e6-theme` event on the window.
pub fn page_script(choice: Choice, macos: Appearance) -> String {
    let choice = match choice {
        Choice::System => "system",
        Choice::Light => "light",
        Choice::Dark => "dark",
    };
    let macos = match macos {
        Appearance::Light => "light",
        Appearance::Dark => "dark",
    };
    format!(
        "(() => {{ const root = document.documentElement; root.dataset.themeChoice = \"{choice}\"; \
         root.dataset.macosAppearance = \"{macos}\"; window.dispatchEvent(new Event(\"e6-theme\")); }})();"
    )
}

/// The plugin that marks the page with `theme` before the page's own scripts run, and follows macOS's appearance with
/// `follow_macos` while the app runs. The app keeps the run's `Theme` as `Mutex<Theme>` state.
pub fn plugin<R: Runtime>(
    theme: &Theme,
    follow_macos: impl FnOnce(Box<dyn Fn(Appearance) + Send>) + Send + 'static,
) -> TauriPlugin<R> {
    tauri::plugin::Builder::new("e6-theme")
        .js_init_script(theme.page_script())
        .setup(move |app, _| {
            let app = app.clone();
            follow_macos(Box::new(move |macos| {
                if let Some(((), now)) = update(&app, |theme| theme.macos_changed(macos)) {
                    apply(&app, &now);
                    mark_page(&app, &now);
                }
            }));
            Ok(())
        })
        .build()
}

/// The main window's theme changed. macOS tells the window at once, even while the app isn't active, when it holds back
/// its distributed notifications. With System chosen, the run's theme takes it as macOS's appearance and marks the page;
/// the window's background is painted in the theme shown either way.
pub fn window_theme_changed<R: Runtime>(app: &AppHandle<R>, window: Appearance) {
    let Some((changed, now)) = update(app, |theme| theme.window_theme_changed(window)) else {
        return;
    };
    if let Some(webview) = app.get_webview_window(MAIN_WINDOW) {
        paint_background(&webview, now.shown);
    }
    if changed {
        mark_page(app, &now);
    }
}

/// The page chose a theme: it applies at once, and is kept.
#[tauri::command]
pub fn choose_theme(app: AppHandle, choice: Choice) {
    if let Some(((), now)) = update(&app, |theme| theme.choose(choice)) {
        apply(&app, &now);
        mark_page(&app, &now);
    }
}

/// Asks macOS to draw the app's own parts in the chosen theme, and paints the window's background in the theme shown.
/// Takes no lock: the caller passes a snapshot (see `update`).
pub(crate) fn apply<R: Runtime>(app: &AppHandle<R>, now: &Snapshot) {
    app.set_theme(now.choice.app_theme());
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        paint_background(&window, now.shown);
    }
}

fn mark_page<R: Runtime>(app: &AppHandle<R>, now: &Snapshot) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Err(err) = window.eval(now.script.as_str()) {
        eprintln!("E6 Code could not mark the page with the theme: {err}");
    }
}

/// macOS's appearance now, from the user's setting: dark when the setting says so, light otherwise. The app's own
/// appearance can't tell, since it follows the choice.
#[cfg(target_os = "macos")]
pub fn macos_now() -> Appearance {
    use objc2_foundation::{NSUserDefaults, ns_string};

    let style =
        NSUserDefaults::standardUserDefaults().stringForKey(ns_string!("AppleInterfaceStyle"));
    match style {
        Some(style) if style.to_string().eq_ignore_ascii_case("dark") => Appearance::Dark,
        _ => Appearance::Light,
    }
}

#[cfg(not(target_os = "macos"))]
pub fn macos_now() -> Appearance {
    Appearance::Light
}

/// Calls `on_change` with macOS's appearance each time macOS says it changed, until the app quits. macOS holds these
/// notifications back while the app isn't active and gives them when it is active again. With System chosen,
/// `window_theme_changed` covers that time; with Light or Dark chosen, only the line that names macOS's appearance
/// waits.
#[cfg(target_os = "macos")]
pub fn follow_macos(on_change: Box<dyn Fn(Appearance) + Send>) {
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2_foundation::{NSDistributedNotificationCenter, NSNotification, ns_string};

    let changed = RcBlock::new(move |_: NonNull<NSNotification>| on_change(macos_now()));
    // SAFETY: the name is a constant string. No object and no queue are given, so the block runs on the thread that
    // delivers the notification, and it may: it captures only what is `Send`.
    let observer = unsafe {
        NSDistributedNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(ns_string!("AppleInterfaceThemeChangedNotification")),
            None,
            None,
            &changed,
        )
    };
    // The app follows macOS for as long as it runs, so the observer is kept for the whole run.
    std::mem::forget(observer);
}

#[cfg(not(target_os = "macos"))]
pub fn follow_macos(_on_change: Box<dyn Fn(Appearance) + Send>) {}
