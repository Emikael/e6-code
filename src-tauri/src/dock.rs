//! The dock's side in the core (BD-003): the File menu's ⌘O item, "Choose folder…" and "Add a repository" open the
//! folder chooser; the chosen or dropped folder is checked on another thread; and the window is shown every change.
//!
//! A drop is taken from macOS, not from the page: the core keeps what was last dropped on the main window, and
//! `add_dropped` adds that, once. So a script in the page can't name a folder the user never dropped (decision 0004).
//!
//! The flow is locked only to change it and show the change, never while the chooser is open or a job runs, so the
//! window stays usable while a folder is added. Each change is shown with a revision one higher than the last, so the
//! window can tell an older view that reaches it late.
//!
//! The Repository menu (BD-004) opens the previous or the next repository, as a click on its dock item does, and sends
//! the page to a place. Each change also turns the menu's items on or off, on the main thread, where menus are changed.

use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, Runtime, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

use crate::MAIN_WINDOW;
use crate::adding::{Flow, Job, Tools, View};
use crate::menu::{self, Action, Place};

/// The event that carries each change to the window.
pub const REPOSITORIES_EVENT: &str = "repositories";

/// The event that sends the page to one of the open repository's places.
pub const PLACE_EVENT: &str = "place";

/// The folder chooser's answer: the folder the user chose, or `None` when they cancelled.
pub type Chosen = Box<dyn FnOnce(Option<PathBuf>) + Send>;

/// What the dock needs from the window.
pub trait Window: Send + Sync + 'static {
    /// Opens the folder chooser, which takes one folder. An answer dropped without being called counts as cancelled.
    fn choose_folder(&self, chosen: Chosen);

    /// Shows a change. The dock is locked meanwhile, so this must not call the dock.
    fn show(&self, shown: Shown);

    /// Goes to one of the open repository's places. The dock is locked meanwhile, so this must not call the dock.
    fn go_to(&self, place: Place);
}

/// A view of the dock, with its revision.
#[derive(Clone, Debug, Serialize)]
pub struct Shown {
    pub revision: u64,
    #[serde(flatten)]
    pub view: View,
}

/// The repositories and adding one, for the window.
pub struct Dock {
    state: Mutex<Revised>,
    window: Box<dyn Window>,
    /// What adding needs from the Mac, read again for each job.
    tools: Box<dyn Fn() -> Tools + Send + Sync>,
}

struct Revised {
    flow: Flow,
    revision: u64,
    /// What was last dropped on the main window, until the page asks for it to be added.
    dropped: Option<Vec<PathBuf>>,
}

impl Dock {
    pub fn new(
        flow: Flow,
        window: impl Window,
        tools: impl Fn() -> Tools + Send + Sync + 'static,
    ) -> Arc<Dock> {
        Arc::new(Dock {
            state: Mutex::new(Revised {
                flow,
                revision: 0,
                dropped: None,
            }),
            window: Box::new(window),
            tools: Box::new(tools),
        })
    }

    /// The view the window shows now.
    pub fn current(&self) -> Shown {
        let state = self.lock();
        Shown {
            revision: state.revision,
            view: state.flow.view(),
        }
    }

    /// A menu item of the app's own was chosen. An item that is off can't be chosen, but macOS may say it was before it
    /// shows the item off, so each item is checked again here, and does nothing when it can't act. While a dialog shows,
    /// the Repository items do nothing too: the dialog is answered first, as "Settings…" waits for it (decision 0007).
    pub fn menu_item_chosen(self: &Arc<Self>, id: &str) {
        let Some(command) = menu::command(id) else {
            return;
        };
        match command.action {
            Action::AddRepository => self.add(),
            Action::OpenSettings => {}
            Action::GoTo(_) | Action::PreviousRepository | Action::NextRepository => {
                let mut state = self.lock();
                let view = state.flow.view();
                if view.prompt.is_some() || !command.can_act(view.repositories.len(), view.open) {
                    return;
                }
                if let Action::GoTo(place) = command.action {
                    self.window.go_to(place);
                } else if let Some(index) =
                    command.action.beside(view.repositories.len(), view.open)
                {
                    let opened = state.flow.open(index);
                    self.show(&mut state);
                    if let Err(err) = opened {
                        eprintln!("E6 Code could not keep that repository {index} is open: {err}");
                    }
                }
            }
        }
    }

    /// ⌘O, "Choose folder…" or "Add a repository": opens the folder chooser, unless it is open or a folder is being
    /// added.
    pub fn add(self: &Arc<Self>) {
        self.open_chooser(Flow::choose);
    }

    /// "Choose another folder": the message goes and the folder chooser opens.
    pub fn choose_another(self: &Arc<Self>) {
        self.open_chooser(Flow::choose_another);
    }

    /// macOS says that `paths` were dropped on the main window. They are kept, in place of any drop before, until the
    /// page asks for them to be added.
    pub fn window_dropped(&self, paths: Vec<PathBuf>) {
        self.lock().dropped = Some(paths);
    }

    /// The last drop on the main window landed on first run's drop zone: adds it. Each drop is added once; with none
    /// kept, nothing changes.
    pub fn dropped(self: &Arc<Self>) {
        let Some(paths) = self.lock().dropped.take() else {
            return;
        };
        let job = self.change(|flow| flow.dropped(paths));
        self.run(job);
    }

    /// Accepts the offer that shows.
    pub fn accept(self: &Arc<Self>) {
        let job = self.change(Flow::accept);
        self.run(job);
    }

    /// Leaves the offer, or closes the message, that shows.
    pub fn leave(&self) {
        self.change(Flow::leave);
    }

    /// "Open it", on the "already in E6 Code" message.
    pub fn open_it(&self) {
        if let Err(err) = self.change(Flow::open_it) {
            eprintln!("E6 Code could not keep which repository is open: {err}");
        }
    }

    /// A click on the dock item at `index`.
    pub fn open(&self, index: usize) {
        if let Err(err) = self.change(|flow| flow.open(index)) {
            eprintln!("E6 Code could not open repository {index}, or keep that it is open: {err}");
        }
    }

    fn open_chooser(self: &Arc<Self>, open: fn(&mut Flow) -> bool) {
        if self.change(open) {
            let answer = Answer(Some(Arc::clone(self)));
            self.window
                .choose_folder(Box::new(move |folder| answer.give(folder)));
        }
    }

    fn chosen(self: &Arc<Self>, folder: Option<PathBuf>) {
        let job = self.change(|flow| flow.chosen(folder));
        self.run(job);
    }

    /// Runs `job` on another thread, then shows what it found. A job that stops before it is done still ends.
    fn run(self: &Arc<Self>, job: Option<Job>) {
        let Some(job) = job else {
            return;
        };
        let not_started = job.stopped();
        let dock = Arc::clone(self);
        let started = std::thread::Builder::new()
            .name("adding a repository".to_owned())
            .spawn(move || {
                let done = panic::catch_unwind(AssertUnwindSafe(|| job.run(&(dock.tools)())))
                    .unwrap_or_else(|_| job.stopped());
                dock.change(|flow| flow.finish(done));
            });
        if let Err(err) = started {
            eprintln!("E6 Code could not start checking the folder: {err}");
            self.change(|flow| flow.finish(not_started));
        }
    }

    /// Changes the flow, then shows the change, with the flow locked so that changes show in order.
    fn change<T>(&self, change: impl FnOnce(&mut Flow) -> T) -> T {
        let mut state = self.lock();
        let result = change(&mut state.flow);
        self.show(&mut state);
        result
    }

    /// Shows a change made to the locked `state`, with the next revision.
    fn show(&self, state: &mut Revised) {
        state.revision += 1;
        self.window.show(Shown {
            revision: state.revision,
            view: state.flow.view(),
        });
    }

    fn lock(&self) -> MutexGuard<'_, Revised> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The folder chooser's answer for the dock. Dropped unanswered, as when the chooser couldn't open, it cancels.
struct Answer(Option<Arc<Dock>>);

impl Answer {
    fn give(mut self, folder: Option<PathBuf>) {
        if let Some(dock) = self.0.take() {
            dock.chosen(folder);
        }
    }
}

impl Drop for Answer {
    fn drop(&mut self) {
        if let Some(dock) = self.0.take() {
            dock.chosen(None);
        }
    }
}

/// Keeps what is dropped on the main window, for `add_dropped`. Other windows' drops, and drags that aren't dropped,
/// are left alone.
pub fn window_event<R: Runtime>(window: &tauri::Window<R>, event: &WindowEvent) {
    if window.label() != MAIN_WINDOW {
        return;
    }
    if let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = event
        && let Some(dock) = window.try_state::<Arc<Dock>>()
    {
        dock.window_dropped(paths.clone());
    }
}

/// Keeps `dock` for the app's commands and events, and turns the Repository menu's items on or off for it.
pub fn manage<R: Runtime>(app: &AppHandle<R>, dock: Arc<Dock>) {
    let view = dock.current().view;
    menu::show_repository_items(app, view.repositories.len(), view.open);
    app.manage(dock);
}

/// The app's window: the macOS folder chooser, as a sheet on it, and the page, which gets each change as an event. The
/// menu bar follows each change.
pub struct MainWindow<R: Runtime>(pub AppHandle<R>);

impl<R: Runtime> Window for MainWindow<R> {
    fn choose_folder(&self, chosen: Chosen) {
        let mut chooser = self.0.dialog().file();
        if let Some(window) = self.0.get_webview_window(MAIN_WINDOW) {
            chooser = chooser.set_parent(&window);
        }
        chooser.pick_folder(move |folder| {
            chosen(folder.and_then(|folder| folder.into_path().ok()));
        });
    }

    fn show(&self, shown: Shown) {
        // The dock is locked, so the menu is changed later, on the main thread, from what is shown now: changes are
        // shown in order, so the menu ends as the last one. Waiting here for the main thread could wait forever.
        let (count, open) = (shown.view.repositories.len(), shown.view.open);
        if let Err(err) = self.0.emit_to(MAIN_WINDOW, REPOSITORIES_EVENT, shown) {
            eprintln!("E6 Code could not show the repositories: {err}");
        }
        let app = self.0.clone();
        if let Err(err) = self
            .0
            .run_on_main_thread(move || menu::show_repository_items(&app, count, open))
        {
            eprintln!("E6 Code could not update the Repository menu: {err}");
        }
    }

    fn go_to(&self, place: Place) {
        if let Err(err) = self.0.emit_to(MAIN_WINDOW, PLACE_EVENT, place) {
            eprintln!("E6 Code could not go to a place: {err}");
        }
    }
}

/// The view the window shows now, for its first draw.
#[tauri::command]
pub fn repositories(dock: State<'_, Arc<Dock>>) -> Shown {
    dock.current()
}

#[tauri::command]
pub fn add_repository(dock: State<'_, Arc<Dock>>) {
    dock.add();
}

#[tauri::command]
pub fn choose_another_folder(dock: State<'_, Arc<Dock>>) {
    dock.choose_another();
}

/// The page saw the last drop land on the drop zone. It names no folder: the dock adds the one macOS gave it.
#[tauri::command]
pub fn add_dropped(dock: State<'_, Arc<Dock>>) {
    dock.dropped();
}

#[tauri::command]
pub fn accept_offer(dock: State<'_, Arc<Dock>>) {
    dock.accept();
}

#[tauri::command]
pub fn leave_offer(dock: State<'_, Arc<Dock>>) {
    dock.leave();
}

#[tauri::command]
pub fn open_added(dock: State<'_, Arc<Dock>>) {
    dock.open_it();
}

#[tauri::command]
pub fn open_repository(dock: State<'_, Arc<Dock>>, index: usize) {
    dock.open(index);
}
