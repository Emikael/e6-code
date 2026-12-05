//! The double-click on a drag strip (BD-002, "Moving the window"): it does what macOS's setting for a double-click on a
//! title bar says, as a double-click on a real title bar does.

use tauri::{Runtime, WebviewWindow};

/// What a double-click on the title bar does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoubleClick {
    /// Zooms the window to fill the screen, or back to its size before.
    Zoom,
    /// Minimizes the window into the Dock.
    Minimize,
    /// Leaves the window as it is.
    Nothing,
}

/// The action macOS's settings ask for. `setting` is `AppleActionOnDoubleClick` in the global defaults: "Maximize"
/// (shown as Zoom), "Fill", "Minimize" or "None". When it isn't set, older systems' `AppleMiniaturizeOnDoubleClick`
/// switch decides between Minimize and Zoom. Fill zooms too: the window fills the screen, and a second double-click
/// brings it back. A value the core doesn't know zooms, as a title bar does by default.
pub fn double_click_action(setting: Option<&str>, minimize_switch: bool) -> DoubleClick {
    match setting {
        Some("Minimize") => DoubleClick::Minimize,
        Some("None") => DoubleClick::Nothing,
        Some(_) => DoubleClick::Zoom,
        None if minimize_switch => DoubleClick::Minimize,
        None => DoubleClick::Zoom,
    }
}

/// The page's drag strips send this on the second press of a double-click.
#[tauri::command]
pub fn title_bar_double_click<R: Runtime>(window: WebviewWindow<R>) -> Result<(), String> {
    let done = match action_from_settings() {
        DoubleClick::Zoom => window.is_maximized().and_then(|zoomed| {
            if zoomed {
                window.unmaximize()
            } else {
                window.maximize()
            }
        }),
        DoubleClick::Minimize => window.minimize(),
        DoubleClick::Nothing => Ok(()),
    };
    done.map_err(|err| format!("E6 Code could not zoom or minimize its window: {err}"))
}

/// Reads macOS's settings for a double-click on a title bar. They are read at each double-click, so a change in System
/// Settings counts at once.
#[cfg(target_os = "macos")]
fn action_from_settings() -> DoubleClick {
    use objc2_foundation::{NSUserDefaults, ns_string};

    let defaults = NSUserDefaults::standardUserDefaults();
    let setting = defaults
        .stringForKey(ns_string!("AppleActionOnDoubleClick"))
        .map(|value| value.to_string());
    let minimize_switch = defaults.boolForKey(ns_string!("AppleMiniaturizeOnDoubleClick"));
    double_click_action(setting.as_deref(), minimize_switch)
}

#[cfg(not(target_os = "macos"))]
fn action_from_settings() -> DoubleClick {
    DoubleClick::Zoom
}
