//! What the measuring build does differently (RNF-PRF-01, RNF-PRF-02). Everything else is the
//! app people use.

// Here and not in `main.rs`: the permanent test skips a file only when it has this line.
#![cfg(feature = "bench")]

use std::{
    env,
    io::{self, Write},
};

use tauri::{Builder, Context, LogicalSize, Window, Wry, plugin};

use crate::apart;

/// Runs the script in `E6_BENCH_SCRIPT` before the page's code, and gives it the commands
/// `report` and `resize`.
pub fn prepare(
    builder: Builder<Wry>,
    mut context: Context<Wry>,
) -> tauri::Result<(Builder<Wry>, Context<Wry>)> {
    let script = env::var("E6_BENCH_SCRIPT")
        .map_err(|error| io::Error::other(format!("E6_BENCH_SCRIPT: {error}")))?;
    let builder = apart::prepare(builder, &mut context, "com.e6code.bench");
    for window in &mut context.config_mut().app.windows {
        // Behind another window, the page is hidden and gets no frame.
        window.always_on_top = true;
    }
    apart::end_with_stdin();
    let builder = builder
        .plugin(
            plugin::Builder::<Wry>::new("bench")
                .js_init_script(script)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![report, resize]);
    Ok((builder, context))
}

#[tauri::command]
fn report(line: String) -> tauri::Result<()> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{line}")?;
    stdout.flush()?;
    Ok(())
}

/// In logical pixels, without the frame of the window: the same numbers the page sees.
#[tauri::command]
fn resize(window: Window, width: f64, height: f64) -> tauri::Result<()> {
    window.set_size(LogicalSize::new(width, height))
}
