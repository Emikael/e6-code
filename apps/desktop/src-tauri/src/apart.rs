//! Keeps a build made for `just` away from the app people use: its data and their keyboard.

use std::{io, process, thread};

use tauri::{Builder, Context, Wry};

pub fn prepare(
    builder: Builder<Wry>,
    context: &mut Context<Wry>,
    identifier: &str,
) -> Builder<Wry> {
    let config = context.config_mut();
    config.identifier = identifier.into();
    for window in &mut config.app.windows {
        window.incognito = true;
        window.focus = false;
    }
    // With `focus` above, the person keeps typing where they were.
    builder.activate_ignoring_other_apps(false)
}

/// Ends the app when its standard input closes, so it never outlives who started it.
pub fn end_with_stdin() {
    thread::spawn(|| {
        // An error also means that nobody holds the other end.
        let _ = io::copy(&mut io::stdin(), &mut io::sink());
        process::exit(0);
    });
}
