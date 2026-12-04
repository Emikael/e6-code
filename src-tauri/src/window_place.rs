//! Where the window opens: the place it had when the app quit, fitted to the screens connected now.
//!
//! All values are logical points, the units macOS uses to place windows. A screen is its work area: the part the
//! menu bar and the Dock leave free.

use serde::{Deserialize, Serialize};

/// The size of the window's content at the first start, and when its saved place is on no screen. It is wider than
/// 1120 points, the width from which the full dock shows (BD-002), and a main screen narrower than it gets a window as
/// wide as the screen.
pub const DEFAULT_SIZE: Size = Size {
    width: 1280.0,
    height: 800.0,
};

/// The smallest size of the window's content. The shell's layout holds at this size, with the narrow dock.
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
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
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
/// Otherwise it stays on the screen it overlaps most; a saved size below the minimum counts as the minimum when the
/// overlap is measured. Its size is kept between the minimum and that screen's size, and it moves just enough to lie
/// wholly on that screen. On a screen smaller than the minimum, the minimum wins, and the window starts at the
/// screen's top-left corner.
pub fn fit(saved: Option<Place>, main: Rect, screens: &[Rect], frame: Size) -> Place {
    let on_screen = saved.and_then(|place| {
        // A window is never smaller than the minimum, so its place is judged at that size or more.
        let place = Place {
            width: place.width.max(MIN_SIZE.width),
            height: place.height.max(MIN_SIZE.height),
            ..place
        };
        let outer = outer_rect(place, frame);
        screens
            .iter()
            .map(|&screen| (screen, overlap(outer, screen)))
            .filter(|&(_, area)| area > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(screen, _)| (place, screen))
    });
    match on_screen {
        Some((place, screen)) => fit_to(place, screen, frame),
        None => {
            let centred = Place {
                x: main.x + (main.width - (DEFAULT_SIZE.width + frame.width)) / 2.0,
                y: main.y + (main.height - (DEFAULT_SIZE.height + frame.height)) / 2.0,
                width: DEFAULT_SIZE.width,
                height: DEFAULT_SIZE.height,
            };
            fit_to(centred, main, frame)
        }
    }
}

/// The window's whole frame, title bar included.
fn outer_rect(place: Place, frame: Size) -> Rect {
    Rect {
        x: place.x,
        y: place.y,
        width: place.width + frame.width,
        height: place.height + frame.height,
    }
}

/// The area two rectangles share, 0 when they don't meet.
fn overlap(a: Rect, b: Rect) -> f64 {
    let width = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    let height = (a.y + a.height).min(b.y + b.height) - a.y.max(b.y);
    if width > 0.0 && height > 0.0 {
        width * height
    } else {
        0.0
    }
}

/// Keeps the size between the minimum and the screen's size, then moves the window onto the screen.
fn fit_to(place: Place, screen: Rect, frame: Size) -> Place {
    let width = place.width.clamp(
        MIN_SIZE.width,
        (screen.width - frame.width).max(MIN_SIZE.width),
    );
    let height = place.height.clamp(
        MIN_SIZE.height,
        (screen.height - frame.height).max(MIN_SIZE.height),
    );
    let right_most = screen.x + screen.width - (width + frame.width);
    let lowest = screen.y + screen.height - (height + frame.height);
    Place {
        x: place.x.clamp(screen.x, right_most.max(screen.x)),
        y: place.y.clamp(screen.y, lowest.max(screen.y)),
        width,
        height,
    }
}
