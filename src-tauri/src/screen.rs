//! What the core changes on the screen: how macOS draws the app's own parts, and the main window's background and
//! page. The app's handle does it for real; a test passes its own `Screen` to see what was asked.

use tauri::window::Color;
use tauri::{AppHandle, Manager, Runtime};

use crate::MAIN_WINDOW;
use crate::appearance::{self, Appearance};

pub trait Screen {
    /// Asks macOS to draw the app's own parts (menus, alerts, the About window, the folder chooser) in `theme`, or in
    /// macOS's appearance with none.
    fn set_app_theme(&self, theme: Option<tauri::Theme>);

    /// Paints the main window's own background, under the page, in the appearance's `bg-base` (BD-002, "No flash").
    fn paint_background(&self, appearance: Appearance);

    /// Runs `script` in the main window's page.
    fn run_in_page(&self, script: &str);
}

impl<R: Runtime> Screen for AppHandle<R> {
    fn set_app_theme(&self, theme: Option<tauri::Theme>) {
        self.set_theme(theme);
    }

    fn paint_background(&self, appearance: Appearance) {
        let Some(window) = self.get_webview_window(MAIN_WINDOW) else {
            return;
        };
        let Some([red, green, blue]) = appearance::window_background(appearance) else {
            eprintln!("E6 Code found no window background in its shared set");
            return;
        };
        if let Err(err) = window.set_background_color(Some(Color(red, green, blue, u8::MAX))) {
            eprintln!("E6 Code could not paint the window's background: {err}");
        }
    }

    fn run_in_page(&self, script: &str) {
        let Some(window) = self.get_webview_window(MAIN_WINDOW) else {
            return;
        };
        if let Err(err) = window.eval(script) {
            eprintln!("E6 Code could not run a script in its page: {err}");
        }
    }
}
