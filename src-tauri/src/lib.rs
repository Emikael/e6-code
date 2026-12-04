//! The Rust core of E6 Code.

pub mod one_copy;
pub mod session;
pub mod store;
pub mod window_place;

use std::error::Error;
use std::sync::{Mutex, PoisonError};

use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, Monitor, RunEvent, WebviewWindow, Window,
    WindowEvent,
};

use session::{FRESH_START_VAR, Screens, Session, fresh_start_requested};
use window_place::{Place, Rect, Size};

/// The label of the app's one window.
const MAIN_WINDOW: &str = "main";

/// Starts the app and runs it until it quits.
pub fn run() {
    if another_copy_runs() {
        return;
    }
    tauri::Builder::default()
        .setup(|app| {
            open_main_window(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != MAIN_WINDOW {
                return;
            }
            match event {
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => track(window),
                WindowEvent::CloseRequested { .. } => save(window.app_handle()),
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("could not set up the E6 Code window and event loop")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                save(app);
            }
        });
}

/// Whether another copy of the app runs, so this one quits at once. Not built yet.
fn another_copy_runs() -> bool {
    todo!("check for a running copy")
}

/// Starts the run and moves the window to its place, then shows it. The window starts hidden, so it never shows at
/// the default place first, and it shows even when its place can't be read or set.
fn open_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Err(err) = start_session(app, &window) {
        eprintln!("E6 Code could not restore the window's place: {err}");
    }
    if let Err(err) = window.show() {
        eprintln!("E6 Code could not show its window: {err}");
    }
}

fn start_session(app: &AppHandle, window: &WebviewWindow) -> Result<(), Box<dyn Error>> {
    let folder = app.path().app_data_dir()?;
    let screens = screens(window)?;
    let fresh = fresh_start_requested(
        &app.config().identifier,
        std::env::var_os(FRESH_START_VAR).as_deref(),
    );
    let session = Session::start(&folder, &screens, fresh);
    let place = session.place();
    app.manage(Mutex::new(session));
    window.set_size(LogicalSize::new(place.width, place.height))?;
    window.set_position(LogicalPosition::new(place.x, place.y))?;
    Ok(())
}

/// The connected screens, and the size of the window's frame, in logical points.
fn screens(window: &WebviewWindow) -> Result<Screens, Box<dyn Error>> {
    let all: Vec<Rect> = window.available_monitors()?.iter().map(work_area).collect();
    let main = match window.primary_monitor()? {
        Some(monitor) => work_area(&monitor),
        None => *all.first().ok_or("no screen is connected")?,
    };
    let scale = window.scale_factor()?;
    let outer = window.outer_size()?.to_logical::<f64>(scale);
    let inner = window.inner_size()?.to_logical::<f64>(scale);
    Ok(Screens {
        main,
        all,
        frame: Size {
            width: outer.width - inner.width,
            height: outer.height - inner.height,
        },
    })
}

/// The part of a screen the menu bar and the Dock leave free. Each screen converts with its own scale factor.
fn work_area(monitor: &Monitor) -> Rect {
    let area = monitor.work_area();
    let position = area.position.to_logical::<f64>(monitor.scale_factor());
    let size = area.size.to_logical::<f64>(monitor.scale_factor());
    Rect {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    }
}

/// Records where the window is now. A minimized or full-screen window keeps the place it had before.
fn track(window: &Window) {
    let Some(session) = window.try_state::<Mutex<Session>>() else {
        return;
    };
    if let Ok(Some(place)) = place_of(window) {
        session
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .window_changed(place);
    }
}

fn place_of(window: &Window) -> tauri::Result<Option<Place>> {
    if window.is_minimized()? || window.is_fullscreen()? {
        return Ok(None);
    }
    let scale = window.scale_factor()?;
    let position = window.outer_position()?.to_logical::<f64>(scale);
    let size = window.inner_size()?.to_logical::<f64>(scale);
    Ok(Some(Place {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    }))
}

/// Saves the window's place, if it changed since the start or the last save.
fn save(app: &AppHandle) {
    let Some(session) = app.try_state::<Mutex<Session>>() else {
        return;
    };
    let result = session
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .save();
    if let Err(err) = result {
        eprintln!("E6 Code could not save the window's place: {err}");
    }
}
