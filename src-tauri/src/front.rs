//! Bringing the app's window to the front, whatever state the app and the window are in.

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

/// Brings the window to the front: back from the Dock if it is minimized, shown, and focused.
pub fn bring_to_front<F: Front>(window: &F) -> Result<(), F::Error> {
    window.unminimize()?;
    window.show()?;
    window.focus()
}
