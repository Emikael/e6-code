//! Checks the order in which the app brings its window to the front, on a model of the app and its window.
//!
//! The model follows what the macOS code of the window library does: a request to focus a window does nothing while
//! the window can't be seen, and a window can't be seen while its app is hidden (⌘H), while it is minimized, or before
//! it is shown. Showing the window doesn't show a hidden app. The model proves the order of the calls; how a live
//! window behaves is tried by hand.

use std::cell::Cell;
use std::convert::Infallible;

use e6_code::front::{Front, bring_to_front};

#[derive(Clone, Copy, Debug, PartialEq)]
struct State {
    app_hidden: bool,
    shown: bool,
    minimized: bool,
    focused: bool,
}

impl State {
    fn can_be_seen(self) -> bool {
        !self.app_hidden && self.shown && !self.minimized
    }
}

struct Model(Cell<State>);

impl Model {
    fn change(&self, change: impl FnOnce(&mut State)) -> Result<(), Infallible> {
        let mut state = self.0.get();
        change(&mut state);
        self.0.set(state);
        Ok(())
    }
}

impl Front for Model {
    type Error = Infallible;

    fn show_app(&self) -> Result<(), Infallible> {
        self.change(|state| state.app_hidden = false)
    }

    fn unminimize(&self) -> Result<(), Infallible> {
        self.change(|state| state.minimized = false)
    }

    fn show(&self) -> Result<(), Infallible> {
        self.change(|state| state.shown = true)
    }

    fn focus(&self) -> Result<(), Infallible> {
        self.change(|state| {
            if state.can_be_seen() {
                state.focused = true;
            }
        })
    }
}

#[test]
fn the_window_comes_to_the_front_from_any_state() {
    let mut failures = Vec::new();
    for app_hidden in [false, true] {
        for shown in [false, true] {
            for minimized in [false, true] {
                let before = State {
                    app_hidden,
                    shown,
                    minimized,
                    focused: false,
                };
                let model = Model(Cell::new(before));
                let Ok(()) = bring_to_front(&model);
                let after = model.0.get();
                if !(after.can_be_seen() && after.focused) {
                    failures.push(format!("{before:?} became {after:?}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
