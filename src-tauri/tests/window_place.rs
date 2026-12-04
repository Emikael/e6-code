//! Checks where the window opens for a saved place and a set of screens.

use e6_code::window_place::{Place, Rect, Size, fit};

/// The main screen's work area: 1440 × 900 points, less a 25-point menu bar.
const MAIN: Rect = Rect {
    x: 0.0,
    y: 25.0,
    width: 1440.0,
    height: 875.0,
};

/// A second screen, to the left of the main one and a little higher.
const LEFT: Rect = Rect {
    x: -1920.0,
    y: -200.0,
    width: 1920.0,
    height: 1080.0,
};

/// A title bar 28 points high.
const FRAME: Size = Size {
    width: 0.0,
    height: 28.0,
};

fn place(x: f64, y: f64, width: f64, height: f64) -> Place {
    Place {
        x,
        y,
        width,
        height,
    }
}

/// Where the window opens for a saved place, with both screens connected.
fn open_at(saved: Place) -> Place {
    fit(Some(saved), MAIN, &[MAIN, LEFT], FRAME)
}

/// The default size, 800 × 600, centred on the main screen's work area, title bar included.
fn centred_default() -> Place {
    place(
        (1440.0 - 800.0) / 2.0,
        25.0 + (875.0 - 628.0) / 2.0,
        800.0,
        600.0,
    )
}

#[test]
fn with_no_saved_place_the_window_opens_centred_on_the_main_screen_at_the_default_size() {
    assert_eq!(fit(None, MAIN, &[MAIN, LEFT], FRAME), centred_default());
}

#[test]
fn a_saved_place_on_a_screen_is_kept() {
    let saved = place(100.0, 100.0, 900.0, 700.0);
    assert_eq!(open_at(saved), saved);
}

#[test]
fn a_saved_place_on_a_screen_other_than_the_main_one_is_kept() {
    let saved = place(-1800.0, -100.0, 1000.0, 700.0);
    assert_eq!(open_at(saved), saved);
}

#[test]
fn a_saved_place_on_no_screen_opens_centred_on_the_main_screen_at_the_default_size() {
    let beyond_the_right_edge = place(5000.0, 100.0, 1000.0, 700.0);
    assert_eq!(
        fit(Some(beyond_the_right_edge), MAIN, &[MAIN, LEFT], FRAME),
        centred_default()
    );

    let on_the_unplugged_screen = place(-1800.0, -100.0, 1000.0, 700.0);
    assert_eq!(
        fit(Some(on_the_unplugged_screen), MAIN, &[MAIN], FRAME),
        centred_default()
    );
}

#[test]
fn a_saved_size_below_the_minimum_opens_at_the_minimum() {
    assert_eq!(
        open_at(place(100.0, 100.0, 200.0, 100.0)),
        place(100.0, 100.0, 600.0, 400.0)
    );
    assert_eq!(
        open_at(place(100.0, 100.0, -5.0, 0.0)),
        place(100.0, 100.0, 600.0, 400.0)
    );
}

#[test]
fn a_saved_size_larger_than_the_screen_is_fitted_to_that_screen() {
    let fitted = place(0.0, 25.0, 1440.0, 875.0 - 28.0);
    assert_eq!(open_at(place(-50.0, 0.0, 3000.0, 2000.0)), fitted);
    assert_eq!(open_at(place(10.0, 30.0, 1e300, 1e300)), fitted);
}

#[test]
fn a_window_partly_off_its_screen_moves_just_enough_to_lie_on_it() {
    assert_eq!(
        open_at(place(1000.0, 200.0, 800.0, 600.0)),
        place(640.0, 200.0, 800.0, 600.0)
    );
    assert_eq!(
        open_at(place(100.0, 0.0, 800.0, 600.0)),
        place(100.0, 25.0, 800.0, 600.0)
    );
}

#[test]
fn a_window_across_two_screens_stays_on_the_one_it_overlaps_most() {
    // 700 points wide on the left screen, 300 on the main one.
    assert_eq!(
        open_at(place(-700.0, 100.0, 1000.0, 600.0)),
        place(-1000.0, 100.0, 1000.0, 600.0)
    );
}

#[test]
fn on_a_screen_smaller_than_the_minimum_the_minimum_wins() {
    let small = Rect {
        x: 0.0,
        y: 0.0,
        width: 500.0,
        height: 300.0,
    };
    assert_eq!(
        fit(
            Some(place(10.0, 10.0, 800.0, 600.0)),
            small,
            &[small],
            FRAME
        ),
        place(0.0, 0.0, 600.0, 400.0)
    );
    assert_eq!(
        fit(None, small, &[small], FRAME),
        place(0.0, 0.0, 600.0, 400.0)
    );
}
