//! One run of the app, without the window itself: the start reads the stored window place, moves and resizes update
//! it, and the quit saves it.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

use crate::store::{Found, Store, Upgrade};
use crate::window_place::{Place, Rect, Size, fit};

/// The identifier of development runs. Only they can start fresh.
pub const DEV_IDENTIFIER: &str = "com.e6code.desktop.dev";

/// The variable that asks a development run to start with no stored data, when set to `1`.
pub const FRESH_START_VAR: &str = "E6_CODE_FRESH_START";

/// The stored file that holds the window's place.
pub const WINDOW_FILE: &str = "window.json";

/// How the window's place is upgraded from each older data version. Versions 2, 3 and 4 keep it as it is.
const WINDOW_UPGRADES: &[Upgrade] = &[
    Upgrade {
        from: 1,
        step: Some,
    },
    Upgrade {
        from: 2,
        step: Some,
    },
    Upgrade {
        from: 3,
        step: Some,
    },
];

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

/// The identifier a run uses, given the one in the app's config and whether this is a debug build. A debug build is
/// always a development run, also when its program runs outside the development bundle, so it never uses a release
/// build's data. A release build uses the identifier in its config.
pub fn run_identifier(configured: &str, debug_build: bool) -> &str {
    if debug_build {
        DEV_IDENTIFIER
    } else {
        configured
    }
}

/// The app's data folder for `identifier`, in the home folder `home`: the folder named after the identifier in
/// `Library/Application Support`, where macOS apps keep the data they write for themselves.
pub fn data_folder(home: &Path, identifier: &str) -> PathBuf {
    home.join("Library")
        .join("Application Support")
        .join(identifier)
}

/// Whether a run with this identifier, and this value of the fresh start variable, starts with no stored data.
pub fn fresh_start_requested(identifier: &str, value: Option<&OsStr>) -> bool {
    identifier == DEV_IDENTIFIER && value == Some(OsStr::new("1"))
}

/// One run of the app.
#[derive(Debug)]
pub struct Session {
    store: Store,
    /// Where the window is now.
    place: Place,
    /// The place last read or saved.
    stored: Option<Place>,
}

impl Session {
    /// Starts a run that keeps its data in `folder`. With `fresh`, stored data is set aside first.
    pub fn start(folder: &Path, screens: &Screens, fresh: bool) -> Session {
        let (store, found) = if fresh {
            Store::open_fresh(folder, WINDOW_FILE, WINDOW_UPGRADES)
        } else {
            Store::open_upgrading(folder, WINDOW_FILE, WINDOW_UPGRADES)
        };
        let stored = match found {
            Found::Data(place) | Found::Upgraded { data: place, .. } => Some(place),
            Found::Nothing
            | Found::SetAside { .. }
            | Found::Newer { .. }
            | Found::LeftAlone { .. } => None,
        };
        Session {
            store,
            place: fit(stored, screens.main, &screens.all, screens.frame),
            stored,
        }
    }

    /// Where the window is now.
    pub fn place(&self) -> Place {
        self.place
    }

    /// Records that the window moved or was resized.
    pub fn window_changed(&mut self, place: Place) {
        self.place = place;
    }

    /// Saves the window's place, unless it is the one last read or saved, or the stored data must not be saved over.
    /// Returns whether it wrote.
    pub fn save(&mut self) -> io::Result<bool> {
        if self.stored == Some(self.place) {
            return Ok(false);
        }
        let wrote = self.store.save(&self.place)?;
        if wrote {
            self.stored = Some(self.place);
        }
        Ok(wrote)
    }
}
