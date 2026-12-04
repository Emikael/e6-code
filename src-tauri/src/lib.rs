//! The Rust core of E6 Code.

pub mod appearance;
pub mod front;
pub mod menu;
pub mod navigation;
pub mod one_copy;
pub mod session;
pub mod store;
pub mod title_bar;
pub mod transparency;
pub mod window_place;

use std::error::Error;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use tauri::plugin::TauriPlugin;
use tauri::window::Color;
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, Monitor, RunEvent, Theme, Url, WebviewWindow,
    Window, WindowEvent, Wry,
};

use one_copy::{Claim, FirstCopy};
use session::{
    FRESH_START_VAR, Screens, Session, data_folder, fresh_start_requested, run_identifier,
};
use window_place::{Place, Rect, Size};

/// The label of the app's one window.
const MAIN_WINDOW: &str = "main";

/// Starts the app and runs it until it quits. When another copy runs for the same identifier, asks it for its window
/// and quits before it writes or opens anything.
pub fn run() {
    let mut context = tauri::generate_context!();
    // Set once, before anything reads it, so the data folder, the fresh start check and Tauri agree.
    let identifier =
        run_identifier(&context.config().identifier, cfg!(debug_assertions)).to_owned();
    context.config_mut().identifier = identifier;
    let folder = std::env::home_dir().map(|home| data_folder(&home, &context.config().identifier));
    let Start::Run(first) = start(folder.as_deref()) else {
        return;
    };
    // Only a development build loads the development server's page.
    let dev_server = context
        .config()
        .build
        .dev_url
        .clone()
        .filter(|_| cfg!(debug_assertions));
    tauri::Builder::default()
        .plugin(shell_plugin(dev_server))
        .menu(menu::build)
        .invoke_handler(tauri::generate_handler![title_bar::title_bar_double_click])
        .setup(move |app| {
            open_main_window(app.handle(), folder.as_deref());
            follow_transparency(app.handle());
            if let Some(mut first) = first {
                let handle = app.handle().clone();
                if let Err(err) = first.answer(move || bring_to_front(&handle)) {
                    eprintln!("E6 Code could not listen for other copies of itself: {err}");
                }
                app.manage(first);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != MAIN_WINDOW {
                return;
            }
            match event {
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => track(window),
                WindowEvent::CloseRequested { .. } => save(window.app_handle()),
                WindowEvent::ThemeChanged(theme) => {
                    if let Some(webview) = window.app_handle().get_webview_window(MAIN_WINDOW) {
                        paint_background(&webview, *theme);
                    }
                }
                _ => {}
            }
        })
        .build(context)
        .expect("could not set up the E6 Code window and event loop")
        .run(|app, event| match event {
            RunEvent::Exit => save(app),
            // The app was opened again from the Finder or the Dock while it runs.
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => bring_to_front(app),
            _ => {}
        });
}

/// The core's own plugin. It marks the page for Reduce Transparency before the page's own scripts run, so the first
/// frame already follows the setting, and it keeps the window on the app's own page (BD-002, "A Mac app, not a web
/// page").
fn shell_plugin(dev_server: Option<Url>) -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("e6-shell")
        .js_init_script(transparency::transparency_script(
            transparency::reduced_now(),
        ))
        .on_navigation(move |_, url| {
            let allowed = navigation::is_app_page(url, dev_server.as_ref());
            if !allowed {
                eprintln!("E6 Code kept its page and did not load another address");
            }
            allowed
        })
        .build()
}

/// Marks the page again each time Reduce Transparency changes while the app runs.
fn follow_transparency(app: &AppHandle) {
    let app = app.clone();
    transparency::follow_changes(move |reduced| {
        let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
            return;
        };
        if let Err(err) = window.eval(transparency::transparency_script(reduced)) {
            eprintln!("E6 Code could not follow the Reduce Transparency setting: {err}");
        }
    });
}

/// What this start of the app does.
enum Start {
    /// Runs the app, with the claim on the data folder when it could be taken.
    Run(Option<FirstCopy>),
    /// Quits at once: another copy runs.
    Quit,
}

/// Claims the data folder for this copy, or asks the copy that has it for its window. When the check itself fails,
/// the app runs without it rather than not at all.
fn start(folder: Option<&Path>) -> Start {
    let Some(folder) = folder else {
        eprintln!(
            "E6 Code could not find the home folder, so it can't check for another copy of itself"
        );
        return Start::Run(None);
    };
    match one_copy::claim(folder) {
        Ok(Claim::First(first)) => Start::Run(Some(first)),
        Ok(Claim::Running { asked }) => {
            if let Err(err) = asked {
                eprintln!(
                    "E6 Code is already running, but could not ask it to show its window: {err}"
                );
            }
            Start::Quit
        }
        Err(err) => {
            eprintln!("E6 Code could not check for another copy of itself: {err}");
            Start::Run(None)
        }
    }
}

/// Brings the window to the front: shows the app if it is hidden, brings the window back from the Dock if it is
/// minimized, shows it, and focuses it.
fn bring_to_front(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Err(err) = front::bring_to_front(&window) {
        eprintln!("E6 Code could not bring its window to the front: {err}");
    }
}

/// Starts the run, moves the window to its place and paints its background, then shows it. The window starts
/// hidden, so it never shows at the default place or without its background first, and it shows even when its place
/// can't be read or set.
fn open_main_window(app: &AppHandle, folder: Option<&Path>) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Err(err) = start_session(app, &window, folder) {
        eprintln!("E6 Code could not restore the window's place: {err}");
    }
    match window.theme() {
        Ok(theme) => paint_background(&window, theme),
        Err(err) => eprintln!("E6 Code could not read the window's appearance: {err}"),
    }
    if let Err(err) = window.show() {
        eprintln!("E6 Code could not show its window: {err}");
    }
}

/// Paints the window's own background, under the page, in the appearance's `bg-base` (BD-002, "No flash"). The
/// window paints it again whenever the macOS appearance changes.
fn paint_background(window: &WebviewWindow, theme: Theme) {
    let Some([red, green, blue]) = appearance::window_background(theme.into()) else {
        eprintln!("E6 Code found no window background in its shared set");
        return;
    };
    if let Err(err) = window.set_background_color(Some(Color(red, green, blue, u8::MAX))) {
        eprintln!("E6 Code could not paint the window's background: {err}");
    }
}

fn start_session(
    app: &AppHandle,
    window: &WebviewWindow,
    folder: Option<&Path>,
) -> Result<(), Box<dyn Error>> {
    let folder = folder.ok_or("the home folder is unknown")?;
    let screens = screens(window)?;
    let fresh = fresh_start_requested(
        &app.config().identifier,
        std::env::var_os(FRESH_START_VAR).as_deref(),
    );
    let session = Session::start(folder, &screens, fresh);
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

/// Saves the window's place, unless it is the place last read from the file or saved (see `Session::save`).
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
