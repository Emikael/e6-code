//! Where the window opens: the place it had when the app quit, fitted to the screens connected now.
//!
//! All values are logical points, the units macOS uses to place windows. A screen is its work area: the part the
//! menu bar and the Dock leave free.

/// The size of the window's content at the first start, and when its saved place is on no screen.
pub const DEFAULT_SIZE: Size = Size {
    width: 800.0,
    height: 600.0,
};

/// The smallest size of the window's content.
pub const MIN_SIZE: Size = Size {
    width: 600.0,
    height: 400.0,
};

/// A width and a height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

/// A rectangle: its top-left corner, then its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Where the window is: the top-left corner of its frame, title bar included, and the size of its content.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The place to open the window at.
///
/// - `saved`: the place stored when the app last quit, if any.
/// - `main`: the main screen, the one with the menu bar.
/// - `screens`: every connected screen, the main one included.
/// - `frame`: how much the window's frame adds to its content size (the title bar on macOS).
///
/// With no saved place, or one that overlaps no screen, the window gets the default size, centred on the main screen.
/// Otherwise it stays on the screen it overlaps most. Its size is kept between the minimum and that screen's size,
/// and it moves just enough to lie wholly on that screen. On a screen smaller than the minimum, the minimum wins, and
/// the window starts at the screen's top-left corner.
pub fn fit(saved: Option<Place>, main: Rect, screens: &[Rect], frame: Size) -> Place {
    let _ = (saved, main, screens, frame);
    todo!("fit the saved place to the screens")
}
