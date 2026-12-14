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
//!
//! BD-006: the menu bar's Repository menu acts on the open repository, and a dock item's own menu on that item. Remove
//! asks first, in a native alert, and removes only on Remove. The listed folders are checked at start and when the
//! window gets focus, and an item's own folder as it or its menu opens, off the lock; a change shows only when a
//! folder's state changed. Only the latest click on an item opens it, and only the latest right-click opens a menu.
//!
//! BD-007: each repository's branch and remote are read on a thread of its own, so a slow one holds up no other, and
//! each is read once at a time. All are read in full at start and when the window gets focus; while it has focus, a
//! round every `READ_EVERY` reads again those whose git data changed (decision 0008). A read that finds the folder
//! there says so too, so the branch line returns at the next folder check or read, whichever comes first.

use std::collections::{HashMap, HashSet};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use serde::Serialize;
use tauri::menu::{Menu, MenuItem, MenuItemKind};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, Runtime, State, WindowEvent, Wry};
use tauri_plugin_dialog::DialogExt;

use crate::MAIN_WINDOW;
use crate::adding::{self, Flow, Job, Tools, View};
use crate::branch::{Reading, Seen};
use crate::folder::Presence;
use crate::menu::{
    self, DOCK_REMOVE, DOCK_SHOW_IN_FINDER, Effect, FOLDER_NOT_FOUND, Place, REMOVE_REPOSITORY,
    SHOW_IN_FINDER,
};
use crate::repositories::NotSaved;
use crate::worktree::{Filter, Made, Request as WorktreeRequest, Stop, Worktrees};

/// The event that carries each change to the window.
pub const REPOSITORIES_EVENT: &str = "repositories";

/// The event that sends the page to one of the open repository's places.
pub const PLACE_EVENT: &str = "place";

/// How the folder chooser ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// The user chose this folder.
    Folder(PathBuf),
    /// The user cancelled.
    Cancelled,
    /// macOS didn't open the chooser.
    DidntOpen,
}

/// The folder chooser's answer.
pub type Chosen = Box<dyn FnOnce(Choice) + Send>;

/// The removal confirmation's answer: true for Remove. An answer dropped without being called counts as Cancel.
pub type Confirmed = Box<dyn FnOnce(bool) + Send>;

/// Which of a repository's actions are on: Show in Finder, which says "Folder not found" while its folder is missing,
/// and Remove from E6 Code…, which waits while a folder is being added, the chooser is open, a prompt shows or a
/// worktree is being made in the repository. With no repository, all are off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Actions {
    pub show_in_finder: bool,
    pub folder_not_found: bool,
    pub remove: bool,
}

/// The actions of the repository at `index` in `view`.
pub fn actions(view: &View, index: Option<usize>) -> Actions {
    let Some(item) = index.and_then(|index| view.repositories.get(index)) else {
        return Actions::default();
    };
    let missing = item.folder == Presence::Missing;
    Actions {
        show_in_finder: !missing,
        folder_not_found: missing,
        remove: view.prompt.is_none()
            && view.busy.is_none()
            && !view.choosing
            && !item.making_worktree,
    }
}

/// What the dock needs from the window.
pub trait Window: Send + Sync + 'static {
    /// Opens the folder chooser, which takes one folder. An answer dropped without being called counts as cancelled.
    fn choose_folder(&self, chosen: Chosen);

    /// Shows a change. The dock is locked meanwhile, so this must not call the dock.
    fn show(&self, shown: Shown);

    /// Goes to one of the open repository's places. The dock is locked meanwhile, so this must not call the dock.
    fn go_to(&self, place: Place);

    /// Asks whether to remove the repository `name` from E6 Code.
    fn confirm_removal(&self, name: String, answer: Confirmed);

    /// Says the repository `name` couldn't be removed.
    fn tell_not_removed(&self, name: String);

    /// Shows `folder` selected in a Finder window.
    fn show_in_finder(&self, folder: PathBuf);

    /// Opens a dock item's menu, under the pointer, with `actions`. Its items' ids carry the menu's number, `menu`.
    fn repository_menu(&self, actions: Actions, menu: u64);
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
    /// Checks whether each folder is there: `adding::check`, or a test's stand-in.
    check: Box<Check>,
    /// Reads a repository's branch and remote: `adding::read`, or a test's stand-in.
    read: Box<Read>,
    /// Whether the window has focus. The rounds read only while it has.
    focused: AtomicBool,
    /// The dock itself, for the threads that read a repository.
    me: Weak<Dock>,
}

/// A click or right-click on a dock item: its number among its kind, and the item's folder when it came.
#[derive(Debug)]
pub struct Request {
    number: u64,
    folder: PathBuf,
}

/// What checks the listed folders, as `adding::check` does.
pub type Check = dyn Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + Send + Sync;

/// What reads a listed repository's branch and remote, as `branch::read` does, with what adding needs from the Mac.
pub type Read = dyn Fn(&Tools, &Path, &Seen) -> Reading + Send + Sync;

/// How often the repositories are read while the window has focus. A change shows within 5 seconds (BD-007).
pub const READ_EVERY: Duration = Duration::from_secs(2);

/// What the rounds of reading are timed by: each round waits on it first.
pub trait Clock: Send + 'static {
    /// Returns once `period` has passed.
    fn wait(&self, period: Duration);
}

/// The Mac's own clock.
pub struct SystemClock;

impl Clock for SystemClock {
    fn wait(&self, period: Duration) {
        std::thread::sleep(period);
    }
}

struct Revised {
    flow: Flow,
    revision: u64,
    /// What was last dropped on the main window, until the page asks for it to be added.
    dropped: Option<Vec<PathBuf>>,
    /// The number of the dock item menu that opened last, and its item's folder, which that menu's items act on. An
    /// item of an earlier menu acts on nothing.
    menu_target: Option<(u64, PathBuf)>,
    /// The number of the latest click on a dock item. Only the latest opens its repository, and anything else that
    /// changes which repository is open takes a new number, which retires the clicks before it.
    opening: u64,
    /// The number of the latest right-click on a dock item. Only the latest opens its item's menu.
    menu_asked: u64,
    /// How many folder checks have begun, and for each listed folder the number of the last check taken for it. What
    /// a check found for a folder is dropped when a later check of that folder was taken first.
    checks_begun: u64,
    checked_by: HashMap<PathBuf, u64>,
    /// The listed repositories being read now. Each is read once at a time.
    reading: HashSet<PathBuf>,
    /// What each listed repository's last read saw of its git data, so that a round reads again only what changed.
    seen: HashMap<PathBuf, Seen>,
    /// What reading needs from the Mac, as found at the last full read, or at the first read.
    read_tools: Option<Tools>,
}

impl Dock {
    pub fn new(
        flow: Flow,
        window: impl Window,
        tools: impl Fn() -> Tools + Send + Sync + 'static,
    ) -> Arc<Dock> {
        Dock::checking(flow, window, tools, adding::check)
    }

    /// A dock whose folders are checked by `check`.
    pub fn checking(
        flow: Flow,
        window: impl Window,
        tools: impl Fn() -> Tools + Send + Sync + 'static,
        check: impl Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + Send + Sync + 'static,
    ) -> Arc<Dock> {
        Dock::reading(flow, window, tools, check, adding::read)
    }

    /// A dock whose folders are checked by `check`, and whose repositories are read by `read`.
    pub fn reading(
        flow: Flow,
        window: impl Window,
        tools: impl Fn() -> Tools + Send + Sync + 'static,
        check: impl Fn(Vec<PathBuf>) -> Vec<(PathBuf, Presence)> + Send + Sync + 'static,
        read: impl Fn(&Tools, &Path, &Seen) -> Reading + Send + Sync + 'static,
    ) -> Arc<Dock> {
        Arc::new_cyclic(|me| Dock {
            state: Mutex::new(Revised {
                flow,
                revision: 0,
                dropped: None,
                menu_target: None,
                opening: 0,
                menu_asked: 0,
                checks_begun: 0,
                checked_by: HashMap::new(),
                reading: HashSet::new(),
                seen: HashMap::new(),
                read_tools: None,
            }),
            window: Box::new(window),
            tools: Box::new(tools),
            check: Box::new(check),
            read: Box::new(read),
            focused: AtomicBool::new(true),
            me: Weak::clone(me),
        })
    }

    /// Reads every listed repository in full, with what the Mac has now: at start, and when the window gets focus,
    /// which notices what the rounds don't look at, such as the user's own git settings. It waits on the Mac, so the
    /// window's events call it through `in_background`.
    pub fn read_all(&self) {
        let tools = (self.tools)();
        let mut state = self.lock();
        state.read_tools = Some(tools);
        let folders = state.flow.folders();
        self.start_reads(&mut state, folders, true);
    }

    /// The window got focus, or lost it.
    pub fn window_focused(&self, focused: bool) {
        self.focused.store(focused, Ordering::SeqCst);
    }

    /// Reads the repositories in rounds, on a thread of its own: each round waits `READ_EVERY` on `clock`, then, while
    /// the window has focus, reads again each repository whose git data changed. The rounds end with the dock.
    pub fn keep_reading(&self, clock: impl Clock) {
        let me = Weak::clone(&self.me);
        let started = std::thread::Builder::new()
            .name("reading the repositories".to_owned())
            .spawn(move || {
                loop {
                    clock.wait(READ_EVERY);
                    let Some(dock) = me.upgrade() else {
                        return;
                    };
                    if dock.focused.load(Ordering::SeqCst) {
                        let mut state = dock.lock();
                        let folders = state.flow.folders();
                        dock.start_reads(&mut state, folders, false);
                    }
                }
            });
        if let Err(err) = started {
            eprintln!("E6 Code could not keep reading the repositories: {err}");
        }
    }

    /// Reads each of `folders` on a thread of its own, but those being read now. `afresh` reads each in full;
    /// otherwise one whose git data looks as at its last read stays as it is. Each read takes a folder check's number,
    /// so that what it finds of the folder gives way to a later check's.
    fn start_reads(&self, state: &mut Revised, folders: Vec<PathBuf>, afresh: bool) {
        let listed = state.flow.folders();
        state.seen.retain(|folder, _| listed.contains(folder));
        let Some(dock) = self.me.upgrade() else {
            return;
        };
        for folder in folders {
            if !state.reading.insert(folder.clone()) {
                continue;
            }
            let seen = if afresh {
                Seen::default()
            } else {
                state.seen.get(&folder).cloned().unwrap_or_default()
            };
            state.checks_begun += 1;
            let number = state.checks_begun;
            let dock = Arc::clone(&dock);
            let read = folder.clone();
            let started = std::thread::Builder::new()
                .name("reading a repository".to_owned())
                .spawn(move || dock.read_one(read, &seen, number));
            if let Err(err) = started {
                eprintln!(
                    "E6 Code could not read {} on another thread: {err}",
                    folder.display()
                );
                state.reading.remove(&folder);
            }
        }
    }

    /// Reads the repository in `folder`, off the lock, then shows what changed. A read that stops unexpectedly counts
    /// as one git couldn't make.
    fn read_one(&self, folder: PathBuf, seen: &Seen, number: u64) {
        let tools = self.read_tools();
        let reading = panic::catch_unwind(AssertUnwindSafe(|| (self.read)(&tools, &folder, seen)))
            .unwrap_or(Reading::Read(None, Seen::default()));
        let mut state = self.lock();
        state.reading.remove(&folder);
        if state.flow.index_of(&folder).is_none() {
            state.seen.remove(&folder);
            return;
        }
        let changed = match reading {
            // Only a folder check says a folder is gone (BD-006).
            Reading::Absent(_) => false,
            Reading::Unchanged => {
                Dock::take_found(&mut state, number, vec![(folder, Presence::Found)])
            }
            Reading::Read(info, seen) => {
                state.seen.insert(folder.clone(), seen);
                let read = state.flow.read(&folder, info);
                Dock::take_found(&mut state, number, vec![(folder, Presence::Found)]) || read
            }
        };
        if changed {
            Dock::show(&*self.window, &mut state);
        }
    }

    /// What reading needs from the Mac: as found at the last full read, else found now.
    fn read_tools(&self) -> Tools {
        if let Some(tools) = self.lock().read_tools.clone() {
            return tools;
        }
        let tools = (self.tools)();
        self.lock().read_tools.get_or_insert(tools).clone()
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
    /// the places and previous and next do nothing too: the dialog is answered first, as "Settings…" waits for it
    /// (decision 0007). Previous and next open their neighbour at once, so that a second press goes on from it, and
    /// then check its folder on another thread; a place changes no data, so it only goes to the window.
    pub fn menu_item_chosen(self: &Arc<Self>, id: &str) {
        if let Some(command) = menu::command(id) {
            match command.effect {
                Effect::AddRepository => self.add(),
                Effect::OpenSettings => {}
                Effect::GoTo(_) | Effect::PreviousRepository | Effect::NextRepository => {
                    let mut state = self.lock();
                    let view = state.flow.view();
                    if view.prompt.is_some() || !command.can_act(view.repositories.len(), view.open)
                    {
                        return;
                    }
                    if let Effect::GoTo(place) = command.effect {
                        self.window.go_to(place);
                    } else if let Some(index) =
                        command.effect.beside(view.repositories.len(), view.open)
                    {
                        let opened =
                            Dock::apply(&*self.window, &mut state, |flow| flow.open(index));
                        if let Err(err) = opened {
                            eprintln!(
                                "E6 Code could not keep that repository {index} is open: {err}"
                            );
                        }
                        if let Some(folder) = state.flow.open_folder() {
                            drop(state);
                            self.in_background(move |dock| dock.check(vec![folder]));
                        }
                    }
                }
            }
            return;
        }
        let dock_menu = DOCK_SHOW_IN_FINDER
            .menu_number(id)
            .or_else(|| DOCK_REMOVE.menu_number(id));
        let target = if id == SHOW_IN_FINDER.id || id == REMOVE_REPOSITORY.id {
            self.lock().flow.open_folder()
        } else if let Some(menu) = dock_menu {
            let state = self.lock();
            state
                .menu_target
                .as_ref()
                .filter(|(target, _)| *target == menu)
                .map(|(_, folder)| folder.clone())
        } else {
            return;
        };
        let Some(folder) = target else {
            return;
        };
        if id == SHOW_IN_FINDER.id || DOCK_SHOW_IN_FINDER.menu_number(id).is_some() {
            self.show_in_finder(folder);
        } else {
            self.ask_to_remove(folder);
        }
    }

    /// Checks each listed folder, off the lock, and shows the result when a folder's state changed. It waits on the
    /// disk, so the window's events call it through `in_background`.
    pub fn check_folders(&self) {
        let folders = self.lock().flow.folders();
        self.check(folders);
    }

    /// Checks `folders`, off the lock, and shows the result when a folder's state changed. The other folders keep
    /// theirs.
    fn check(&self, folders: Vec<PathBuf>) {
        let number = {
            let mut state = self.lock();
            state.checks_begun += 1;
            state.checks_begun
        };
        let found = (self.check)(folders);
        let mut state = self.lock();
        let away: Vec<PathBuf> = state
            .flow
            .folders()
            .into_iter()
            .filter(|folder| state.flow.folder_presence(folder) != Presence::Found)
            .collect();
        if Dock::take_found(&mut state, number, found) {
            Dock::show(&*self.window, &mut state);
        }
        let back = away
            .into_iter()
            .filter(|folder| state.flow.folder_presence(folder) == Presence::Found)
            .collect();
        self.start_reads(&mut state, back, false);
    }

    /// Takes what the check or read numbered `number` found of some folders, but for a folder that a later one was
    /// taken for first. Whether any listed folder is found otherwise than before.
    fn take_found(state: &mut Revised, number: u64, found: Vec<(PathBuf, Presence)>) -> bool {
        let listed = state.flow.folders();
        state.checked_by.retain(|folder, _| listed.contains(folder));
        let fresh: Vec<(PathBuf, Presence)> = found
            .into_iter()
            .filter(|(folder, _)| listed.contains(folder))
            .filter(|(folder, _)| {
                state
                    .checked_by
                    .get(folder)
                    .is_none_or(|taken| *taken < number)
            })
            .collect();
        for (folder, _) in &fresh {
            state.checked_by.insert(folder.clone(), number);
        }
        state.flow.checked(fresh)
    }

    /// Runs `work` on another thread, so the thread that asks, the window's, doesn't wait on a disk. When no thread
    /// can start, `work` runs here.
    pub fn in_background(self: &Arc<Self>, work: impl FnOnce(&Arc<Dock>) + Send + 'static) {
        let dock = Arc::clone(self);
        let work = Arc::new(Mutex::new(Some(work)));
        let unstarted = Arc::clone(&work);
        let started = std::thread::Builder::new()
            .name("checking the folders".to_owned())
            .spawn(move || run_once(&work, &dock));
        if let Err(err) = started {
            eprintln!("E6 Code could not check the folders on another thread: {err}");
            run_once(&unstarted, self);
        }
    }

    /// The page opened the menu of the dock item at `index`: checks its folder, then opens it.
    pub fn repository_menu(&self, index: usize) {
        if let Some(request) = self.ask_for_menu(index) {
            self.menu_asked(request);
        }
    }

    /// A right-click on the dock item at `index`, now: the latest, which retires those before it.
    pub fn ask_for_menu(&self, index: usize) -> Option<Request> {
        let mut state = self.lock();
        let folder = state.flow.folder_at(index)?;
        state.menu_asked += 1;
        Some(Request {
            number: state.menu_asked,
            folder,
        })
    }

    /// Checks the item's folder, then opens the menu of the item that `request` was for, when it is still listed and no
    /// right-click came since. The menu's number is the request's.
    pub fn menu_asked(&self, request: Request) {
        let Request { number, folder } = request;
        if self.lock().menu_asked != number {
            return;
        }
        self.check(vec![folder.clone()]);
        let mut state = self.lock();
        if state.menu_asked != number {
            return;
        }
        let Some(index) = state.flow.index_of(&folder) else {
            return;
        };
        state.menu_target = Some((number, folder));
        let actions = actions(&state.flow.view(), Some(index));
        drop(state);
        self.window.repository_menu(actions, number);
    }

    /// Shows `folder` in Finder, when it is still there.
    fn show_in_finder(&self, folder: PathBuf) {
        self.check(vec![folder.clone()]);
        if self.lock().flow.folder_presence(&folder) != Presence::Missing {
            self.window.show_in_finder(folder);
        }
    }

    /// Asks whether to remove the repository of `folder`, when it can be removed now, and removes it on Remove.
    fn ask_to_remove(self: &Arc<Self>, folder: PathBuf) {
        let Some(name) = self.lock().flow.removable(&folder) else {
            return;
        };
        let dock = Arc::clone(self);
        let asked = name.clone();
        self.window.confirm_removal(
            asked,
            Box::new(move |remove| {
                if remove {
                    dock.remove(&folder, name);
                }
            }),
        );
    }

    /// Removes the repository of `folder`, and says so when it can't be saved.
    fn remove(&self, folder: &Path, name: String) {
        if let Err(err) = self.change(|flow| flow.remove(folder)) {
            eprintln!("E6 Code could not remove {name}: {err}");
            self.window.tell_not_removed(name);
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

    /// A click on the dock item at `index`. Its folder is checked first.
    pub fn open(&self, index: usize) {
        if let Some(request) = self.ask_to_open(index) {
            self.open_asked(request);
        }
    }

    /// A click on the dock item at `index`, now: the latest, which retires those before it.
    pub fn ask_to_open(&self, index: usize) -> Option<Request> {
        let mut state = self.lock();
        let folder = state.flow.folder_at(index)?;
        state.opening += 1;
        Some(Request {
            number: state.opening,
            folder,
        })
    }

    /// Checks the item's folder, then opens the repository that `request` was for, when it is still listed and nothing
    /// retired the request meanwhile.
    pub fn open_asked(&self, request: Request) {
        let Request { number, folder } = request;
        if self.lock().opening != number {
            return;
        }
        self.check(vec![folder.clone()]);
        let mut state = self.lock();
        if state.opening != number {
            return;
        }
        let opened = Dock::apply(&*self.window, &mut state, |flow| {
            match flow.index_of(&folder) {
                Some(index) => flow.open(index),
                None => Ok(()),
            }
        });
        if let Err(err) = opened {
            eprintln!(
                "E6 Code could not open {}, or keep that it is open: {err}",
                folder.display()
            );
        }
    }

    fn open_chooser(self: &Arc<Self>, open: fn(&mut Flow) -> bool) {
        if self.change(open) {
            let answer = Answer(Some(Arc::clone(self)));
            self.window
                .choose_folder(Box::new(move |choice| answer.give(choice)));
        }
    }

    fn chosen(self: &Arc<Self>, choice: Choice) {
        let folder = match choice {
            Choice::Folder(folder) => Some(folder),
            Choice::Cancelled => None,
            Choice::DidntOpen => return self.change(Flow::didnt_open),
        };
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
                let mut state = dock.lock();
                let listed = state.flow.folders();
                Dock::apply(&*dock.window, &mut state, |flow| flow.finish(done));
                let added = state
                    .flow
                    .folders()
                    .into_iter()
                    .filter(|folder| !listed.contains(folder))
                    .collect();
                dock.start_reads(&mut state, added, true);
            });
        if let Err(err) = started {
            eprintln!("E6 Code could not start checking the folder: {err}");
            self.change(|flow| flow.finish(not_started));
        }
    }

    /// Makes a worktree in `worktrees` for `request`, with the yes recorded for the repository's filters (BD-012).
    /// Remove from E6 Code… is off in that repository meanwhile. Waits until it is made, refused, failed or stopped,
    /// so callers run it off the window's thread.
    pub fn make_worktree(
        &self,
        worktrees: &Worktrees,
        request: &WorktreeRequest,
        stop: &Stop,
    ) -> Made {
        let folder = request.repository.clone();
        let agreed = self.change(|flow| {
            flow.worktree_started(&folder);
            flow.agreed(&folder)
        });
        let _making = Making { dock: self, folder };
        worktrees.make(request, &agreed, stop)
    }

    /// Records a yes for `filters` in the repository of `folder`. Nothing the window sends calls this: the window can
    /// record a yes only after ENG-444 (BD-012, "File filters").
    pub fn agree(&self, folder: &Path, filters: Vec<Filter>) -> Result<bool, NotSaved> {
        // A yes isn't shown, so the window isn't told.
        self.lock().flow.agree(folder, filters)
    }

    /// Changes the flow, then shows the change, with the flow locked so that changes show in order.
    fn change<T>(&self, change: impl FnOnce(&mut Flow) -> T) -> T {
        let mut state = self.lock();
        Dock::apply(&*self.window, &mut state, change)
    }

    /// Changes the flow in `state`, then shows the change. A change of which repository is open retires the clicks
    /// on dock items before it.
    fn apply<T>(
        window: &dyn Window,
        state: &mut Revised,
        change: impl FnOnce(&mut Flow) -> T,
    ) -> T {
        let open = state.flow.open_folder();
        let result = change(&mut state.flow);
        if state.flow.open_folder() != open {
            state.opening += 1;
        }
        Dock::show(window, state);
        result
    }

    /// Shows the flow with the next revision. The dock is locked meanwhile.
    fn show(window: &dyn Window, state: &mut Revised) {
        state.revision += 1;
        window.show(Shown {
            revision: state.revision,
            view: state.flow.view(),
        });
    }

    fn lock(&self) -> MutexGuard<'_, Revised> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A worktree being made in the repository of `folder`, until it is dropped, also by a panic.
struct Making<'a> {
    dock: &'a Dock,
    folder: PathBuf,
}

impl Drop for Making<'_> {
    fn drop(&mut self) {
        self.dock.change(|flow| flow.worktree_ended(&self.folder));
    }
}

/// Runs the work in `work`, unless it ran already.
fn run_once(work: &Mutex<Option<impl FnOnce(&Arc<Dock>)>>, dock: &Arc<Dock>) {
    let work = work.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(work) = work {
        work(dock);
    }
}

/// The folder chooser's answer for the dock. Dropped unanswered, it cancels.
struct Answer(Option<Arc<Dock>>);

impl Answer {
    fn give(mut self, choice: Choice) {
        if let Some(dock) = self.0.take() {
            dock.chosen(choice);
        }
    }
}

impl Drop for Answer {
    fn drop(&mut self) {
        if let Some(dock) = self.0.take() {
            dock.chosen(Choice::Cancelled);
        }
    }
}

/// Opens the plugin's folder chooser, which answers through `answer` unless it was answered already.
fn open_chooser<R: Runtime>(app: &AppHandle<R>, answer: Arc<Mutex<Option<Chosen>>>) {
    let mut chooser = app.dialog().file();
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        chooser = chooser.set_parent(&window);
    }
    chooser.pick_folder(move |folder| {
        if let Some(chosen) = take(&answer) {
            chosen(
                folder
                    .and_then(|folder| folder.into_path().ok())
                    .map_or(Choice::Cancelled, Choice::Folder),
            );
        }
    });
}

/// The chooser's answer, unless it was given already.
fn take(answer: &Mutex<Option<Chosen>>) -> Option<Chosen> {
    answer.lock().unwrap_or_else(PoisonError::into_inner).take()
}

/// What a panic says, when it says it in words.
fn panic_message(panicked: &(dyn std::any::Any + Send)) -> &str {
    panicked
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| panicked.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("no message")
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

/// The app's window: the macOS folder chooser, as a sheet on it, and the page, which gets each change as an event. The
/// menu bar follows each change.
pub struct MainWindow<R: Runtime = Wry>(pub AppHandle<R>);

impl<R: Runtime> Window for MainWindow<R> {
    fn choose_folder(&self, chosen: Chosen) {
        // macOS has once returned no open panel, and rfd panics then (ENG-422). The plugin opens the chooser right
        // away on the main thread and later from its loop on any other, so the chooser is asked for from the main
        // thread, where that panic comes back through here instead of ending the app (decision 0004).
        let app = self.0.clone();
        let answer = Arc::new(Mutex::new(Some(chosen)));
        let posted = self.0.run_on_main_thread(move || {
            let opening = Arc::clone(&answer);
            let opened = panic::catch_unwind(AssertUnwindSafe(|| open_chooser(&app, opening)));
            if let Err(panicked) = opened {
                eprintln!(
                    "E6 Code: the folder chooser didn't open: {}",
                    panic_message(&*panicked)
                );
                if let Some(chosen) = take(&answer) {
                    chosen(Choice::DidntOpen);
                }
            }
        });
        if let Err(err) = posted {
            eprintln!("E6 Code could not open the folder chooser: {err}");
        }
    }

    fn show(&self, shown: Shown) {
        // The dock is locked, so the menu bar is changed later, on the main thread, from what is shown now. Waiting
        // here for the main thread could wait forever.
        let (count, open) = (shown.view.repositories.len(), shown.view.open);
        let actions = actions(&shown.view, shown.view.open);
        let revision = shown.revision;
        if let Err(err) = self.0.emit_to(MAIN_WINDOW, REPOSITORIES_EVENT, shown) {
            eprintln!("E6 Code could not show the repositories: {err}");
        }
        let app = self.0.clone();
        let sync = self.0.run_on_main_thread(move || {
            // A post that comes after a later one sets neither slice's items.
            if bar_actions_at(&app, revision, actions) {
                menu::show_repository_items(&app, count, open);
            }
        });
        if let Err(err) = sync {
            eprintln!("E6 Code could not update the Repository menu: {err}");
        }
    }

    fn go_to(&self, place: Place) {
        if let Err(err) = self.0.emit_to(MAIN_WINDOW, PLACE_EVENT, place) {
            eprintln!("E6 Code could not go to a place: {err}");
        }
    }

    fn confirm_removal(&self, name: String, answer: Confirmed) {
        // Not run, the answer is dropped, which counts as Cancel.
        let asked = self.0.run_on_main_thread(move || {
            let remove = native::confirm_removal(&name);
            answer(remove);
        });
        if let Err(err) = asked {
            eprintln!("E6 Code could not ask before removing a repository: {err}");
        }
    }

    fn tell_not_removed(&self, name: String) {
        if let Err(err) = self
            .0
            .run_on_main_thread(move || native::tell_not_removed(&name))
        {
            eprintln!("E6 Code could not say a repository wasn't removed: {err}");
        }
    }

    fn show_in_finder(&self, folder: PathBuf) {
        if let Err(err) = self
            .0
            .run_on_main_thread(move || native::show_in_finder(&folder))
        {
            eprintln!("E6 Code could not show the folder in Finder: {err}");
        }
    }

    fn repository_menu(&self, actions: Actions, menu: u64) {
        // The menu is built and opened on the main thread, which runs it until it closes; the caller doesn't wait.
        let app = self.0.clone();
        let posted = self
            .0
            .run_on_main_thread(move || popup_repository_menu(&app, actions, menu));
        if let Err(err) = posted {
            eprintln!("E6 Code could not open the repository's menu: {err}");
        }
    }
}

/// Opens the dock item menu numbered `number`, with `actions`, under the pointer. Runs on the main thread.
fn popup_repository_menu<R: Runtime>(app: &AppHandle<R>, actions: Actions, number: u64) {
    let menu = (|| {
        let show = MenuItem::with_id(
            app,
            DOCK_SHOW_IN_FINDER.numbered(number),
            show_title(actions),
            actions.show_in_finder,
            None::<&str>,
        )?;
        let remove = MenuItem::with_id(
            app,
            DOCK_REMOVE.numbered(number),
            DOCK_REMOVE.title,
            actions.remove,
            None::<&str>,
        )?;
        Menu::with_items(app, &[&show, &remove])
    })();
    let shown = menu.and_then(|menu| match app.get_webview_window(MAIN_WINDOW) {
        Some(window) => window.popup_menu(&menu),
        None => Ok(()),
    });
    if let Err(err) = shown {
        eprintln!("E6 Code could not open the repository's menu: {err}");
    }
}

/// What Show in Finder says: "Folder not found" while the folder is missing.
fn show_title(actions: Actions) -> &'static str {
    if actions.folder_not_found {
        FOLDER_NOT_FOUND
    } else {
        SHOW_IN_FINDER.title
    }
}

/// Sets the menu bar's Repository items to the open repository's `actions`, as the dock showed them at `revision`,
/// unless the items set last are from a later revision. Runs on the main thread, where each change's post can run
/// after a later one. Says whether it set them, so that the caller sets BD-004's items under the same check.
pub fn bar_actions_at<R: Runtime>(app: &AppHandle<R>, revision: u64, actions: Actions) -> bool {
    if app.try_state::<BarRevision>().is_none() {
        app.manage(BarRevision::default());
    }
    let set = app.state::<BarRevision>();
    let mut last = set.0.lock().unwrap_or_else(PoisonError::into_inner);
    if revision < *last {
        return false;
    }
    *last = revision;
    drop(last);
    bar_actions(app, actions);
    true
}

/// The dock's revision whose Repository items the menu bar shows.
#[derive(Default)]
struct BarRevision(Mutex<u64>);

/// Sets the menu bar's Repository items to `actions`.
fn bar_actions<R: Runtime>(app: &AppHandle<R>, actions: Actions) {
    let Some(bar) = app.menu() else {
        return;
    };
    let Ok(menus) = bar.items() else {
        return;
    };
    for menu in menus.iter().filter_map(MenuItemKind::as_submenu) {
        if let Some(item) = menu
            .get(SHOW_IN_FINDER.id)
            .and_then(|item| item.as_menuitem().cloned())
        {
            let set = item
                .set_text(show_title(actions))
                .and_then(|()| item.set_enabled(actions.show_in_finder));
            if let Err(err) = set {
                eprintln!("E6 Code could not update Show in Finder: {err}");
            }
        }
        if let Some(item) = menu
            .get(REMOVE_REPOSITORY.id)
            .and_then(|item| item.as_menuitem().cloned())
            && let Err(err) = item.set_enabled(actions.remove)
        {
            eprintln!("E6 Code could not update Remove from E6 Code…: {err}");
        }
    }
}

/// The Mac's side of removing a repository: the alerts and Finder. They run on the main thread.
#[cfg(target_os = "macos")]
mod native {
    use std::path::Path;

    use objc2::MainThreadMarker;
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSArray, NSString, NSURL};

    use crate::alert;

    pub fn confirm_removal(name: &str) -> bool {
        MainThreadMarker::new().is_some_and(|main_thread| alert::confirm_removal(main_thread, name))
    }

    pub fn tell_not_removed(name: &str) {
        if let Some(main_thread) = MainThreadMarker::new() {
            alert::tell_not_removed(main_thread, name);
        }
    }

    pub fn show_in_finder(folder: &Path) {
        let Some(path) = folder.to_str() else {
            eprintln!("E6 Code could not show a folder whose path isn't UTF-8 in Finder");
            return;
        };
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        NSWorkspace::sharedWorkspace()
            .activateFileViewerSelectingURLs(&NSArray::from_retained_slice(&[url]));
    }
}

/// Elsewhere than the Mac there is no alert, so nothing is removed, and no Finder.
#[cfg(not(target_os = "macos"))]
mod native {
    use std::path::Path;

    pub fn confirm_removal(_name: &str) -> bool {
        false
    }

    pub fn tell_not_removed(name: &str) {
        eprintln!("{name} couldn't be removed. Try again.");
    }

    pub fn show_in_finder(_folder: &Path) {}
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

/// A click on the dock item at `index`. The item is the one there now, and the click the latest; the folders are
/// checked on another thread.
#[tauri::command]
pub fn open_repository(dock: State<'_, Arc<Dock>>, index: usize) {
    if let Some(request) = dock.ask_to_open(index) {
        dock.in_background(move |dock| dock.open_asked(request));
    }
}

/// The dock item at `index` was right-clicked, or Control-clicked: its menu opens, once its folder is checked on
/// another thread, unless a later right-click came.
#[tauri::command]
pub fn repository_menu(dock: State<'_, Arc<Dock>>, index: usize) {
    if let Some(request) = dock.ask_for_menu(index) {
        dock.in_background(move |dock| dock.menu_asked(request));
    }
}
