//! The Rust core of E6 Code.

pub mod adding;
#[cfg(target_os = "macos")]
pub mod alert;
pub mod appearance;
pub mod branch;
pub mod dock;
pub mod folder;
pub mod front;
pub mod git;
pub mod menu;
pub mod navigation;
pub mod one_copy;
mod program;
pub mod repositories;
pub mod screen;
pub mod session;
pub mod shell;
pub mod store;
pub mod theme;
pub mod title_bar;
pub mod transparency;
pub mod window_place;

use std::error::Error;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use tauri::ipc::Invoke;
use tauri::menu::MenuEvent;
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, Monitor, RunEvent, Runtime, WebviewWindow,
    Window, WindowEvent,
};

use adding::{Flow, Tools};
use dock::{Clock, Dock, MainWindow, SystemClock};
use one_copy::{Claim, FirstCopy};
use repositories::Repositories;
use session::{
    FRESH_START_VAR, Screens, Session, data_folder, fresh_start_requested, run_identifier,
};
use shell::Shell;
use theme::Theme;
use window_place::{Place, Rect, Size};

/// The label of the app's one window.
pub(crate) const MAIN_WINDOW: &str = "main";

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
    let fresh = fresh_start_requested(
        &context.config().identifier,
        std::env::var_os(FRESH_START_VAR).as_deref(),
    );
    // Read before the window is made, so it never draws in the theme that isn't chosen.
    let theme = Theme::start(folder.as_deref(), fresh, theme::macos_now());
    tauri::Builder::default()
        .plugin(shell::plugin(Shell::of_this_build(
            context.config().build.dev_url.clone(),
            transparency::reduced_now,
            transparency::follow_changes,
        )))
        .plugin(theme::plugin(&theme, theme::follow_macos))
        .manage(Mutex::new(theme))
        .plugin(tauri_plugin_dialog::init())
        .menu(menu::build)
        .on_menu_event(menu_event)
        .invoke_handler(commands())
        .setup(move |app| {
            if let Some(folder) = folder.as_deref() {
                let flow = Flow::new(Repositories::load(folder, fresh));
                let window = MainWindow(app.handle().clone());
                start_dock(
                    app.handle(),
                    Dock::new(flow, window, Tools::this_mac),
                    SystemClock,
                );
            }
            open_main_window(app.handle(), folder.as_deref(), fresh);
            if let Some(mut first) = first {
                let handle = app.handle().clone();
                if let Err(err) = first.answer(move || bring_to_front(&handle)) {
                    eprintln!("E6 Code could not listen for other copies of itself: {err}");
                }
                app.manage(first);
            }
            Ok(())
        })
        .on_window_event(main_window_event)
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

/// An item of the app's menu was chosen: the dock acts on its own items, and the page on its own.
fn menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    if let Some(dock) = app.try_state::<Arc<Dock>>() {
        let id = event.id().as_ref().to_owned();
        // Show in Finder checks the folder first, which waits on the disk.
        if id == menu::SHOW_IN_FINDER.id || menu::DOCK_SHOW_IN_FINDER.menu_number(&id).is_some() {
            dock.in_background(move |dock| dock.menu_item_chosen(&id));
        } else {
            dock.menu_item_chosen(&id);
        }
    }
    menu::on_menu_event(app, event);
}

/// Something happened to a window. For the main window, the app records its place, saves it when it closes, and keeps
/// what is dropped on it for the dock. When it gets focus, the dock checks the folders (BD-006) and reads the
/// repositories (BD-007); the dock's rounds of reading run only while it has focus. The theme follows the macOS
/// appearance on its own (see `theme::plugin`).
fn main_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    if window.label() != MAIN_WINDOW {
        return;
    }
    match event {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => track(window),
        WindowEvent::CloseRequested { .. } => save(window.app_handle()),
        WindowEvent::DragDrop(_) => dock::window_event(window, event),
        WindowEvent::Focused(focused) => {
            if let Some(dock) = window.try_state::<Arc<Dock>>() {
                dock.window_focused(*focused);
                if *focused {
                    dock.in_background(|dock| dock.check_folders());
                    dock.in_background(|dock| dock.read_all());
                }
            }
        }
        _ => {}
    }
}

/// The commands the page sends, by the names it sends them.
fn commands<R: Runtime>() -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        title_bar::title_bar_double_click,
        dock::repositories,
        dock::add_repository,
        dock::choose_another_folder,
        dock::add_dropped,
        dock::accept_offer,
        dock::leave_offer,
        dock::open_added,
        dock::open_repository,
        dock::repository_menu,
        theme::choose_theme,
        menu::shortcuts,
    ]
}

/// Starts the dock at setup: keeps it, with the menu bar set, then checks the listed folders and reads their
/// repositories on other threads, so the window first draws the stored list. The rounds of reading run on `clock`.
/// Runs on the main thread.
pub fn start_dock<R: Runtime>(app: &AppHandle<R>, dock: Arc<Dock>, clock: impl Clock) {
    manage_dock(app, Arc::clone(&dock));
    dock.in_background(|dock| dock.check_folders());
    dock.in_background(|dock| dock.read_all());
    dock.keep_reading(clock);
}

/// Keeps `dock` for the page's commands, the window's events and the menu's, and sets the menu bar's Repository items
/// for the dock at the start: each place and previous and next on or off (BD-004), and the open repository's actions
/// (BD-006). Runs on the main thread, at setup. It is public so that tests/native_menu.rs starts the dock the same way.
pub fn manage_dock<R: Runtime>(app: &AppHandle<R>, dock: Arc<Dock>) {
    let shown = dock.current();
    app.manage(dock);
    let actions = dock::actions(&shown.view, shown.view.open);
    if dock::bar_actions_at(app, shown.revision, actions) {
        menu::show_repository_items(app, shown.view.repositories.len(), shown.view.open);
    }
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

/// Starts the run, moves the window to its place, applies the theme and paints the background in the theme shown,
/// then shows it. The window starts hidden, so it never shows at the default place, in the theme that isn't chosen, or
/// without its background first, and it shows even when its place can't be read or set.
fn open_main_window(app: &AppHandle, folder: Option<&Path>, fresh: bool) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Err(err) = start_session(app, &window, folder, fresh) {
        eprintln!("E6 Code could not restore the window's place: {err}");
    }
    theme::show_at_start(app, app);
    if let Err(err) = window.show() {
        eprintln!("E6 Code could not show its window: {err}");
    }
}

fn start_session(
    app: &AppHandle,
    window: &WebviewWindow,
    folder: Option<&Path>,
    fresh: bool,
) -> Result<(), Box<dyn Error>> {
    let folder = folder.ok_or("the home folder is unknown")?;
    let screens = screens(window)?;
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
fn track<R: Runtime>(window: &Window<R>) {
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

fn place_of<R: Runtime>(window: &Window<R>) -> tauri::Result<Option<Place>> {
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
fn save<R: Runtime>(app: &AppHandle<R>) {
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

/// Starts the dock as the app does, in Tauri's mock runtime. Sends it each command the page sends (`Commands` in
/// src/repositories.ts, and the title bar's), by its name and with the page's arguments, and the window's and the menu's
/// events as the app hears them.
#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
    use std::sync::{Arc, Condvar, Mutex, mpsc};
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::menu::{MenuEvent, MenuId};
    use tauri::test::{
        INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
    };
    use tauri::webview::InvokeRequest;
    use tauri::{
        App, DragDropEvent, Manager, PhysicalPosition, WebviewUrl, WebviewWindow,
        WebviewWindowBuilder, WindowEvent,
    };

    use super::{MAIN_WINDOW, commands, main_window_event, menu_event, start_dock};
    use crate::adding::{self, Flow, Tools};
    use crate::branch::{self, Reading};
    use crate::dock::{self, Actions, Chosen, Clock, Confirmed, Dock, Shown};
    use crate::folder::{Places, Presence};
    use crate::git::{Git, Search, TIME_LIMIT};
    use crate::menu::{
        self, ADD_REPOSITORY, DOCK_SHOW_IN_FINDER, PREVIOUS_REPOSITORY, SHOW_IN_FINDER,
    };
    use crate::repositories::Repositories;

    /// The window for the test. Its folder chooser closes at once, as when it can't open, and counts how often it
    /// was asked to open. It keeps the number of the last dock item menu it was asked to open.
    struct StandIn(Arc<AtomicUsize>, Arc<AtomicU64>);

    impl dock::Window for StandIn {
        fn choose_folder(&self, chosen: Chosen) {
            self.0.fetch_add(1, Ordering::SeqCst);
            drop(chosen);
        }

        fn show(&self, _shown: Shown) {}

        fn go_to(&self, _place: menu::Place) {}

        fn confirm_removal(&self, _name: String, answer: Confirmed) {
            drop(answer);
        }

        fn tell_not_removed(&self, _name: String) {}

        fn show_in_finder(&self, _folder: PathBuf) {}

        fn repository_menu(&self, _actions: Actions, menu: u64) {
            self.1.store(menu, Ordering::SeqCst);
        }
    }

    /// A new folder under the system's temporary folder, removed when dropped.
    struct TempFolder(PathBuf);

    impl TempFolder {
        fn new(label: &str) -> TempFolder {
            let path =
                std::env::temp_dir().join(format!("e6-code-test-{label}-{}", std::process::id()));
            std::fs::create_dir(&path).unwrap();
            TempFolder(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The page in `window` sends `command` with `args`, as Tauri's `invoke` does: `{}` when it gives none.
    fn page_sends(
        window: &WebviewWindow<MockRuntime>,
        command: &str,
        args: Value,
    ) -> Result<Value, Value> {
        let request = InvokeRequest {
            cmd: command.to_owned(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "tauri://localhost".parse().unwrap(),
            body: InvokeBody::Json(args),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_owned(),
        };
        get_ipc_response(window, request).map(|body| body.deserialize().unwrap())
    }

    /// The app as it starts, with the repositories stored in `data`, and its main window. The folder chooser counts in
    /// `chooser_opened`.
    fn started(
        data: &Path,
        chooser_opened: &Arc<AtomicUsize>,
    ) -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
        started_checking(data, chooser_opened, adding::check)
    }

    /// As `started`, with the folders checked by `check`.
    fn started_checking(
        data: &Path,
        chooser_opened: &Arc<AtomicUsize>,
        check: impl Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + Send + Sync + 'static,
    ) -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
        started_with(data, chooser_opened, check, &Arc::default())
    }

    /// As `started_checking`, with the number of the last dock item menu opened kept in `menu`.
    fn started_with(
        data: &Path,
        chooser_opened: &Arc<AtomicUsize>,
        check: impl Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + Send + Sync + 'static,
        menu: &Arc<AtomicU64>,
    ) -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
        let flow = Flow::new(Repositories::load(data, false));
        let window = StandIn(Arc::clone(chooser_opened), Arc::clone(menu));
        launched(Dock::checking(flow, window, Tools::this_mac, check), Still)
    }

    /// The app as it starts with `dock`, which reads in rounds on `clock`, and its main window.
    fn launched(
        dock: Arc<Dock>,
        clock: impl Clock,
    ) -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
        let app = mock_builder()
            .invoke_handler(commands())
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        start_dock(app.handle(), dock, clock);
        let main = WebviewWindowBuilder::new(&app, MAIN_WINDOW, WebviewUrl::default())
            .build()
            .expect("the mock window doesn't build");
        (app, main)
    }

    /// A clock that stands still: no round of reading ever begins.
    struct Still;

    impl Clock for Still {
        fn wait(&self, _period: Duration) {
            loop {
                std::thread::park();
            }
        }
    }

    /// A clock whose rounds the test begins: each wait ends when the test sends a tick, which waits for it. Once the
    /// test is done, it stands still.
    struct Ticks(Mutex<mpsc::Receiver<()>>);

    impl Clock for Ticks {
        fn wait(&self, period: Duration) {
            if self.0.lock().unwrap().recv().is_err() {
                Still.wait(period);
            }
        }
    }

    /// A folder check that waits for the gate to open before it looks, up to 2 s, as a slow or asleep disk would.
    #[derive(Default)]
    struct Gate {
        open: Mutex<bool>,
        opened: Condvar,
        waited_out: AtomicBool,
        checks: AtomicUsize,
    }

    impl Gate {
        fn check(self: &Arc<Self>) -> impl Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + use<> {
            let gate = Arc::clone(self);
            move |folders| {
                let open = gate.open.lock().unwrap();
                let (_open, waited) = gate
                    .opened
                    .wait_timeout_while(open, Duration::from_secs(2), |open| !*open)
                    .unwrap();
                if waited.timed_out() {
                    gate.waited_out.store(true, Ordering::SeqCst);
                }
                let found = adding::check(folders);
                // Counted once it has looked, so a test that waits for the count can change the disk after.
                gate.checks.fetch_add(1, Ordering::SeqCst);
                found
            }
        }

        fn open(&self) {
            *self.open.lock().unwrap() = true;
            self.opened.notify_all();
        }
    }

    /// Waits up to 10 s for `done`.
    fn eventually(what: &str, done: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(Instant::now() < deadline, "never {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// A data folder in which `notes` is stored, and the folder of `notes`.
    fn notes_stored(label: &str) -> (TempFolder, PathBuf) {
        let data = TempFolder::new(label);
        let notes = data.path().join("notes");
        std::fs::create_dir(&notes).unwrap();
        Repositories::load(data.path(), false)
            .add(notes.clone())
            .unwrap();
        (data, notes)
    }

    /// Sets git up in `folder`, with the git the app finds, and `home` as the home folder.
    fn git_init(folder: &Path, home: &Path) {
        let git = Git::find(&Search::this_mac(), None).expect("the tests need git on this Mac");
        let output = Command::new(git.program())
            .args(["init", "--quiet"])
            .current_dir(folder)
            .env_clear()
            .env("HOME", home)
            .env("PATH", "/usr/bin:/bin")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git init failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn the_page_reaches_the_dock_with_each_command_it_sends_by_its_name_and_arguments() {
        let data = TempFolder::new("startup");
        let mut stored = Repositories::load(data.path(), false);
        for name in ["notes", "factory-app"] {
            let folder = data.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            stored.add(folder).unwrap();
        }
        let chooser_opened = Arc::new(AtomicUsize::new(0));
        let (app, main) = started(data.path(), &chooser_opened);
        let sends = |command: &str, args: Value| {
            page_sends(&main, command, args).unwrap_or_else(|err| {
                panic!("the page sent {command}, and the core refused: {err}")
            })
        };

        // The first draw: the stored list, with the last one added open.
        let first = sends("repositories", json!({}));
        assert_eq!((&first["revision"], &first["open"]), (&json!(0), &json!(1)));
        assert_eq!(first["repositories"].as_array().map(Vec::len), Some(2));
        let dock = app.try_state::<Arc<Dock>>().expect("the app keeps no dock");
        let revision = || dock.current().revision;

        // A click on the first dock item. It opens once its folder is checked, on another thread.
        sends("open_repository", json!({ "index": 0 }));
        eventually("opened", || dock.current().view.open == Some(0));

        // ⌘O or "Add a repository", then "Choose another folder": each opens the chooser, which closes at once.
        sends("add_repository", json!({}));
        sends("choose_another_folder", json!({}));
        assert_eq!(chooser_opened.load(Ordering::SeqCst), 2);

        // The buttons of offers and messages. None shows, so each only shows the view again.
        for command in ["accept_offer", "leave_offer", "open_added"] {
            let before = revision();
            sends(command, json!({}));
            assert_eq!(revision(), before + 1, "{command} didn't reach the dock");
        }

        // A drop on first run's drop zone. The dock has repositories, so the drop is taken and nothing is added.
        dock.window_dropped(vec![data.path().join("notes")]);
        let before = revision();
        sends("add_dropped", json!({}));
        assert_eq!(revision(), before + 1, "add_dropped didn't reach the dock");
        assert_eq!(dock.current().view.repositories.len(), 2);

        // A double-click on a drag strip.
        sends("title_bar_double_click", json!({}));
    }

    /// macOS tells the main window that a repository was dropped on it, and the page, on first run, asks for the drop.
    #[test]
    fn a_repository_dropped_on_the_main_window_on_first_run_is_added() {
        dropped_on_first_run("drop", Tools::this_mac);
    }

    /// A git that ends on a signal while the drop is added, here one that it sends itself. E6 Code stops git only after
    /// the time limit, and then says that git gave no answer, so the drop test can't tell whether adding works, and
    /// says so.
    #[test]
    #[should_panic(expected = "git ended on a signal")]
    fn a_drop_whose_git_ends_on_a_signal_fails_saying_so() {
        let bin = TempFolder::new("killed-git");
        let git = bin.path().join("git");
        std::fs::write(&git, "#!/bin/sh\nkill -KILL $$\n").unwrap();
        std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = bin.path().as_os_str().to_owned();
        dropped_on_first_run("drop-killed", move || {
            let search = Search {
                path: Some(path.clone()),
                usual_places: Vec::new(),
                developer_dir: None,
            };
            Tools::new(search, Places::this_mac(), TIME_LIMIT)
        });
    }

    /// A repository set up with this Mac's git, dropped on the main window on first run, is added by an app that finds
    /// git with `tools`. The data folder is labelled `label`.
    fn dropped_on_first_run(label: &str, tools: impl Fn() -> Tools + Send + Sync + 'static) {
        let data = TempFolder::new(label);
        let folder = data.path().join("notes");
        std::fs::create_dir(&folder).unwrap();
        git_init(&folder, data.path());
        let flow = Flow::new(Repositories::load(data.path(), false));
        let window = StandIn(Arc::default(), Arc::default());
        let (app, main) = launched(Dock::checking(flow, window, tools, adding::check), Still);

        let dropped = WindowEvent::DragDrop(DragDropEvent::Drop {
            paths: vec![folder.clone()],
            position: PhysicalPosition::new(120.0, 80.0),
        });
        main_window_event(&main.as_ref().window(), &dropped);
        page_sends(&main, "add_dropped", json!({})).expect("the core refused add_dropped");

        let dock = app.state::<Arc<Dock>>();
        let deadline = Instant::now() + Duration::from_secs(30);
        let view = loop {
            let view = dock.current().view;
            if view.busy.is_none() {
                break view;
            }
            assert!(
                Instant::now() < deadline,
                "the drop was never added: {view:?}"
            );
            std::thread::sleep(Duration::from_millis(10));
        };
        if let Some(adding::Prompt::Failed { message, .. }) = &view.prompt {
            assert!(
                !message.starts_with("git stopped with signal"),
                "git was stopped from outside E6 Code ({message}). E6 Code stops git only after the time limit, \
                 saying that git gave no answer, so this run can't tell whether adding works"
            );
        }
        let real = std::fs::canonicalize(&folder).unwrap();
        let added: Vec<&str> = view
            .repositories
            .iter()
            .map(|item| item.path.as_str())
            .collect();
        assert_eq!(added, [real.to_str().unwrap()], "{view:?}");
    }

    /// "Add Repository…" in the app's menu, as the app hears it, opens the folder chooser.
    #[test]
    fn the_menu_s_add_repository_item_opens_the_folder_chooser() {
        let data = TempFolder::new("menu");
        let chooser_opened = Arc::new(AtomicUsize::new(0));
        let (app, _main) = started(data.path(), &chooser_opened);
        let id = ADD_REPOSITORY.id;
        menu_event(
            app.handle(),
            MenuEvent {
                id: MenuId::new(id),
            },
        );
        assert_eq!(chooser_opened.load(Ordering::SeqCst), 1);
    }

    /// "Previous Repository" in the app's menu, as the app hears it, opens the repository before the open one.
    #[test]
    fn the_menu_s_previous_repository_item_opens_the_one_before() {
        let data = TempFolder::new("menu-previous");
        let mut stored = Repositories::load(data.path(), false);
        for name in ["notes", "factory-app"] {
            let folder = data.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            stored.add(folder).unwrap();
        }
        let (app, _main) = started(data.path(), &Arc::new(AtomicUsize::new(0)));
        menu_event(
            app.handle(),
            MenuEvent {
                id: MenuId::new(PREVIOUS_REPOSITORY.id),
            },
        );
        assert_eq!(app.state::<Arc<Dock>>().current().view.open, Some(0));
    }

    /// BD-006: the folders are checked again when the window gets focus, and an item's folder when the page opens its
    /// menu.
    #[test]
    fn focus_and_an_items_menu_check_the_folders_again() {
        let (data, notes) = notes_stored("checks");
        let gate = Arc::new(Gate::default());
        gate.open();
        let (app, main) =
            started_checking(data.path(), &Arc::new(AtomicUsize::new(0)), gate.check());
        let dock = app.state::<Arc<Dock>>();
        let folder = || dock.current().view.repositories[0].folder;
        eventually("checked at start", || {
            gate.checks.load(Ordering::SeqCst) == 1
        });
        assert_eq!(folder(), Presence::Found);

        std::fs::remove_dir(&notes).unwrap();
        main_window_event(&main.as_ref().window(), &WindowEvent::Focused(false));
        assert_eq!(folder(), Presence::Found, "losing focus checks nothing");
        main_window_event(&main.as_ref().window(), &WindowEvent::Focused(true));
        eventually("checked on focus", || folder() == Presence::Missing);

        std::fs::create_dir(&notes).unwrap();
        page_sends(&main, "repository_menu", json!({ "index": 0 }))
            .expect("the core refused repository_menu");
        eventually("checked as the item's menu opens", || {
            folder() == Presence::Found
        });
    }

    /// BD-006, design §4: the window's thread never waits on a disk. Each folder check runs on another thread: at
    /// start, as the page opens an item or its menu, as the window gets focus, and before Show in Finder.
    #[test]
    fn the_folder_checks_wait_on_no_thread_that_asks_for_them() {
        let (data, _notes) = notes_stored("off-window");
        let gate = Arc::new(Gate::default());
        let (app, main) =
            started_checking(data.path(), &Arc::new(AtomicUsize::new(0)), gate.check());
        for command in ["open_repository", "repository_menu"] {
            page_sends(&main, command, json!({ "index": 0 }))
                .unwrap_or_else(|err| panic!("the core refused {command}: {err}"));
        }
        main_window_event(&main.as_ref().window(), &WindowEvent::Focused(true));
        menu_event(
            app.handle(),
            MenuEvent {
                id: MenuId::new(SHOW_IN_FINDER.id),
            },
        );
        gate.open();
        eventually("checked five times", || {
            gate.checks.load(Ordering::SeqCst) == 5
        });
        assert!(
            !gate.waited_out.load(Ordering::SeqCst),
            "a check held up the thread that asked for it"
        );
    }

    /// A dock item menu's Show in Finder carries its menu's number, and its check too runs off the thread that chose it.
    #[test]
    fn a_dock_item_menus_show_in_finder_checks_off_the_thread_that_chose_it() {
        let (data, _notes) = notes_stored("off-window-dock-menu");
        let asking = std::thread::current().id();
        let on_asking = Arc::new(AtomicBool::new(false));
        let checks = Arc::new(AtomicUsize::new(0));
        let check = {
            let (on_asking, checks) = (Arc::clone(&on_asking), Arc::clone(&checks));
            move |folders| {
                if std::thread::current().id() == asking {
                    on_asking.store(true, Ordering::SeqCst);
                }
                checks.fetch_add(1, Ordering::SeqCst);
                adding::check(folders)
            }
        };
        let menu = Arc::new(AtomicU64::new(0));
        let (app, main) = started_with(data.path(), &Arc::new(AtomicUsize::new(0)), check, &menu);
        page_sends(&main, "repository_menu", json!({ "index": 0 }))
            .expect("the core refused repository_menu");
        eventually("the item's menu opened", || {
            menu.load(Ordering::SeqCst) != 0
        });
        let before = checks.load(Ordering::SeqCst);
        menu_event(
            app.handle(),
            MenuEvent {
                id: MenuId::new(DOCK_SHOW_IN_FINDER.numbered(menu.load(Ordering::SeqCst))),
            },
        );
        eventually("checked before Show in Finder", || {
            checks.load(Ordering::SeqCst) > before
        });
        assert!(
            !on_asking.load(Ordering::SeqCst),
            "the check ran on the thread that chose Show in Finder"
        );
    }

    /// The window first draws the stored list, each folder counted as there, and the start check then shows one that
    /// is gone.
    #[test]
    fn a_folder_gone_at_launch_shows_as_missing_once_the_start_check_ends() {
        let (data, notes) = notes_stored("launch-check");
        std::fs::remove_dir(&notes).unwrap();
        let gate = Arc::new(Gate::default());
        let (app, _main) =
            started_checking(data.path(), &Arc::new(AtomicUsize::new(0)), gate.check());
        let dock = app.state::<Arc<Dock>>();
        let folder = || dock.current().view.repositories[0].folder;
        assert_eq!(folder(), Presence::Found, "the first draw");
        gate.open();
        eventually("shown missing", || folder() == Presence::Missing);
    }

    /// BD-007 criterion 1: the app reads the repositories at start and again when the window gets focus, and in rounds
    /// on the clock it starts the dock with, but none while the window has no focus.
    #[test]
    fn the_repositories_are_read_at_start_on_focus_and_in_rounds_only_with_focus() {
        let (data, _notes) = notes_stored("reads");
        let (sent, reads) = mpsc::channel();
        let read = move |tools: &Tools, folder: &Path, seen: &branch::Seen| -> Reading {
            let _ = sent.send(());
            adding::read(tools, folder, seen)
        };
        let (ticks, clock) = mpsc::sync_channel(0);
        let flow = Flow::new(Repositories::load(data.path(), false));
        let window = StandIn(Arc::default(), Arc::default());
        let dock = Dock::reading(flow, window, Tools::this_mac, adding::check, read);
        let (_app, main) = launched(dock, Ticks(Mutex::new(clock)));
        let window = main.as_ref().window();
        let patience = Duration::from_secs(10);
        reads.recv_timeout(patience).expect("not read at start");

        // A round may find the start's read still going, which it leaves be; a later round reads.
        let read_in_a_round = (0..100).any(|_| {
            ticks.send(()).unwrap();
            reads.recv_timeout(Duration::from_millis(100)).is_ok()
        });
        assert!(read_in_a_round, "not read in a round on the clock");

        main_window_event(&window, &WindowEvent::Focused(false));
        // The second tick waits until the round of the first is done.
        for _ in 0..2 {
            ticks.send(()).unwrap();
        }
        assert_eq!(
            reads.recv_timeout(Duration::from_millis(300)),
            Err(mpsc::RecvTimeoutError::Timeout),
            "read in a round while the window had no focus"
        );

        main_window_event(&window, &WindowEvent::Focused(true));
        reads.recv_timeout(patience).expect("not read on focus");
    }
}

/// Sends commands to an app that has the permissions the build gives the real one: those of the capabilities the
/// config turns on, for the commands the build lists. Each command the app answers, so a command that fails was
/// refused by the permission check.
#[cfg(test)]
mod permissions {
    use serde_json::json;
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
    use tauri::webview::InvokeRequest;
    use tauri::{App, Manager, WebviewUrl, WebviewWindowBuilder};

    use super::MAIN_WINDOW;

    /// The commands the page sends, as `commands` registers them.
    const COMMANDS: [&str; 12] = [
        "title_bar_double_click",
        "repositories",
        "add_repository",
        "choose_another_folder",
        "add_dropped",
        "accept_offer",
        "leave_offer",
        "open_added",
        "open_repository",
        "repository_menu",
        "choose_theme",
        "shortcuts",
    ];

    /// The app with the build's permissions. It answers every command it is let through to.
    fn app() -> App<MockRuntime> {
        mock_builder()
            .invoke_handler(|invoke| {
                invoke.resolver.resolve(());
                true
            })
            .build(tauri::generate_context!(test = true))
            .expect("the mock app doesn't build")
    }

    /// Whether the page in the window labelled `label` may send `command`. The app makes the main window from its
    /// config, and the test makes any other.
    fn allowed(app: &App<MockRuntime>, label: &str, command: &str) -> bool {
        let window = app.get_webview_window(label).unwrap_or_else(|| {
            WebviewWindowBuilder::new(app, label, WebviewUrl::default())
                .build()
                .expect("the mock window doesn't build")
        });
        let request = InvokeRequest {
            cmd: command.to_owned(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "tauri://localhost".parse().unwrap(),
            body: InvokeBody::Json(json!({})),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_owned(),
        };
        get_ipc_response(&window, request).is_ok()
    }

    #[test]
    fn the_main_window_may_send_each_of_the_app_commands() {
        let app = app();
        for command in COMMANDS {
            assert!(
                allowed(&app, MAIN_WINDOW, command),
                "the main window may not send {command}"
            );
        }
    }

    #[test]
    fn a_command_with_no_permission_is_refused() {
        let app = app();
        assert!(allowed(&app, MAIN_WINDOW, "shortcuts"));
        assert!(
            !allowed(&app, MAIN_WINDOW, "left_off_the_list"),
            "a command the build doesn't list was let through"
        );
    }

    #[test]
    fn another_window_may_send_none_of_the_app_commands() {
        let app = app();
        for command in COMMANDS {
            assert!(
                !allowed(&app, "another", command),
                "a window that isn't the main window may send {command}"
            );
        }
    }
}
