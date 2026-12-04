//! Bringing the app's window to the front, whatever state the app and the window are in.
//!
//! On macOS a request to focus a window does nothing while the window can't be seen: while its app is hidden (⌘H),
//! while it is minimized, or before it is shown. Showing a window doesn't show its hidden app. So the app is shown
//! first, then the window comes back from the Dock and is shown, and only then is it focused.

use tauri::{Manager, Runtime, WebviewWindow};

/// The calls that bring a window to the front. The app's window implements them; tests implement them on a model.
pub trait Front {
    type Error;

    /// Shows the app, if it is hidden. On macOS, ⌘H hides an app.
    fn show_app(&self) -> Result<(), Self::Error>;
    /// Brings the window back from the Dock, if it is minimized.
    fn unminimize(&self) -> Result<(), Self::Error>;
    /// Shows the window.
    fn show(&self) -> Result<(), Self::Error>;
    /// Focuses the window.
    fn focus(&self) -> Result<(), Self::Error>;
}

/// Brings the window to the front: shows the app if it is hidden, brings the window back from the Dock if it is
/// minimized, shows it, and focuses it.
pub fn bring_to_front<F: Front>(window: &F) -> Result<(), F::Error> {
    window.show_app()?;
    window.unminimize()?;
    window.show()?;
    window.focus()
}

impl<R: Runtime> Front for WebviewWindow<R> {
    type Error = tauri::Error;

    /// Only macOS hides an app as a whole.
    fn show_app(&self) -> tauri::Result<()> {
        #[cfg(target_os = "macos")]
        return self.app_handle().show();
        #[cfg(not(target_os = "macos"))]
        Ok(())
    }

    fn unminimize(&self) -> tauri::Result<()> {
        WebviewWindow::unminimize(self)
    }

    fn show(&self) -> tauri::Result<()> {
        WebviewWindow::show(self)
    }

    fn focus(&self) -> tauri::Result<()> {
        self.set_focus()
    }
}
