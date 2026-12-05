//! A `Screen` that records what the core asks of it, in order, for tests that drive the core with Tauri's mock app.

use std::cell::RefCell;

use e6_code::appearance::Appearance;
use e6_code::screen::Screen;

/// One thing the core asked of the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    AppTheme(Option<tauri::Theme>),
    Background(Appearance),
    Page(String),
}

#[derive(Default)]
pub struct Recorder(RefCell<Vec<Asked>>);

impl Recorder {
    /// What was asked since the last call, in order.
    pub fn take(&self) -> Vec<Asked> {
        self.0.take()
    }
}

impl Screen for Recorder {
    fn set_app_theme(&self, theme: Option<tauri::Theme>) {
        self.0.borrow_mut().push(Asked::AppTheme(theme));
    }

    fn paint_background(&self, appearance: Appearance) {
        self.0.borrow_mut().push(Asked::Background(appearance));
    }

    fn run_in_page(&self, script: &str) {
        self.0.borrow_mut().push(Asked::Page(script.to_owned()));
    }
}
