//! One run of the app, without the window itself: the start reads the stored window place, moves and resizes update
//! it, and the quit saves it.

use std::ffi::OsStr;
use std::io;
use std::path::Path;

use crate::window_place::{Place, Rect, Size};

/// The identifier of development runs. Only they can start fresh.
pub const DEV_IDENTIFIER: &str = "com.e6code.desktop.dev";

/// The stored file that holds the window's place.
pub const WINDOW_FILE: &str = "window.json";

/// The screens connected at the start, in logical points.
#[derive(Clone, Debug, PartialEq)]
pub struct Screens {
    /// The main screen, the one with the menu bar.
    pub main: Rect,
    /// Every connected screen, the main one included.
    pub all: Vec<Rect>,
    /// How much the window's frame adds to its content size.
    pub frame: Size,
}

/// Whether a run with this identifier, and this value of the fresh start variable, starts with no stored data.
pub fn fresh_start_requested(identifier: &str, value: Option<&OsStr>) -> bool {
    let _ = (identifier, value);
    todo!("decide on a fresh start")
}

/// One run of the app.
#[derive(Debug)]
pub struct Session {}

impl Session {
    /// Starts a run that keeps its data in `folder`. With `fresh`, stored data is set aside first.
    pub fn start(folder: &Path, screens: &Screens, fresh: bool) -> Session {
        let _ = (folder, screens, fresh);
        todo!("start a run")
    }

    /// Where the window is now.
    pub fn place(&self) -> Place {
        todo!("the window's place")
    }

    /// Records that the window moved or was resized.
    pub fn window_changed(&mut self, place: Place) {
        let _ = place;
        todo!("record the window's place")
    }

    /// Saves the window's place, unless it is the one last read or saved, or the stored data must not be saved over.
    /// Returns whether it wrote.
    pub fn save(&mut self) -> io::Result<bool> {
        todo!("save the window's place")
    }
}
