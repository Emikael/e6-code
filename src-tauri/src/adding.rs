//! The flow that adds a repository (BD-003, "Ways to add" and "What happens to the folder"): from the folder the user
//! chose or dropped to the offer or message the window shows, and what is added. The window draws the `View`; the
//! words are the window's.
//!
//! Telling a folder's kind and setting git up run git, so they are `Job`s that run away from the window's thread. One
//! flow runs at a time: while a job runs, or the folder chooser is open, nothing else starts.
//!
//! The flow also keeps whether each listed folder is there, and removes repositories (BD-006): only while no folder is
//! being added, the chooser is closed and no prompt shows, since those hold places in the list. It keeps what was last
//! read of each repository's branch and remote too (BD-007), which shows while its folder is there.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;

use crate::branch::{self, Info, Reading, Remote, Seen};
use crate::folder::{self, InitFailure, Kind, Places, Presence, Refusal};
use crate::git::{self, Git, Search};
use crate::repositories::{Added, Colour, NotSaved, Repositories, folder_name};
use crate::worktree::Filter;

/// What adding needs from the Mac: where git is looked for, how long one git command may take, and the folders that
/// are never added.
#[derive(Clone, Debug)]
pub struct Tools {
    search: Search,
    places: Places,
    time_limit: Duration,
}

impl Tools {
    pub fn new(search: Search, places: Places, time_limit: Duration) -> Tools {
        Tools {
            search,
            places,
            time_limit,
        }
    }

    /// This Mac as it is now, so that git installed while the app runs is found.
    pub fn this_mac() -> Tools {
        Tools::new(Search::this_mac(), Places::this_mac(), git::TIME_LIMIT)
    }

    fn git(&self) -> Option<Git> {
        Git::find(&self.search, self.places.home().map(Path::to_path_buf))
            .map(|git| git.with_time_limit(self.time_limit))
    }
}

/// Reads the branch and the remote of the repository in `folder`, with the git that `tools` find (BD-007). With no git
/// on the Mac, a folder that is there has nothing to read.
pub fn read(tools: &Tools, folder: &Path, seen: &Seen) -> Reading {
    match tools.git() {
        Some(git) => branch::read(&git, &tools.places, folder, seen),
        None => match folder::presence(folder) {
            Presence::Found => Reading::Read(None, Seen::default()),
            absent => Reading::Absent(absent),
        },
    }
}

/// What the window shows of the repositories and of adding one.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct View {
    /// In the order they were added.
    pub repositories: Vec<Item>,
    /// Where the open one is in `repositories`.
    pub open: Option<usize>,
    /// The folder being added, shown as a dock item with a progress line.
    pub busy: Option<Busy>,
    /// The offer or message that shows.
    pub prompt: Option<Prompt>,
    /// A new number each time a prompt shows, the same words again included. It stays while the prompt stays, as when
    /// the folder chooser opens and closes, so the page moves focus to a prompt only when the number changes.
    #[serde(rename = "promptSerial")]
    pub prompt_serial: u64,
    /// Whether the folder chooser is open.
    pub choosing: bool,
    /// The last repository removed, with its number, which is new for each removal. The page tells a removal from a
    /// repository the user opened by it (BD-005's Settings, decision 0006), and announces it.
    pub removed: Option<Removed>,
}

/// A removal: its number, counted from 1 in each run of the app, and the name of the repository removed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Removed {
    pub serial: u64,
    pub name: String,
}

/// A repository in the dock.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    pub path: String,
    pub name: String,
    pub colour: Colour,
    /// Whether its folder was there when last checked.
    pub folder: Presence,
    /// The branch line (BD-007): the branch checked out, or the short commit id of a detached checkout. None while its
    /// folder isn't there, or when git can't read the repository.
    pub branch: Option<String>,
    /// What the header's second line shows for the repository's remote, when it has one and its folder is there.
    pub remote: Option<Remote>,
    /// Whether a worktree is being made in it (BD-012). Only the menus show it, by Remove from E6 Code… being off.
    #[serde(skip)]
    pub making_worktree: bool,
}

/// The folder being added.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Busy {
    pub name: String,
    pub step: BusyStep,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BusyStep {
    /// The folder is checked, and added if it is a repository's top folder.
    Adding,
    /// Git is being set up in it, after "Initialize git".
    SettingUp,
}

/// An offer, which the user can accept or leave, or a message. `name` is the name of the folder it is about.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Prompt {
    /// Not a git repository: "Initialize git" sets one up and adds it.
    OfferInit { name: String },
    /// Below the top folder of the repository `top`, which can be added.
    OfferTop { name: String, top: String },
    /// A linked worktree of the repository `main`, which can be added.
    OfferMain { name: String, main: String },
    /// Can't be added, for `reason`.
    Refused { name: String, reason: Refusal },
    /// The home folder or a disk's top folder, which is never added or set up.
    HomeOrDiskTop { name: String },
    /// The repository `name` is already in E6 Code: "Open it" opens it.
    Already { name: String },
    /// macOS denied access: "Choose another folder" opens the chooser.
    Unreadable { name: String },
    /// macOS didn't open the folder chooser: "Try again" opens it.
    ChooserDidntOpen,
    /// A dropped file.
    NotAFolder,
    /// Several things were dropped.
    SeveralFolders,
    /// Git isn't installed.
    NoGit,
    /// Git couldn't tell what the folder is: `message` says why.
    Failed { name: String, message: String },
    /// Setting git up failed: `message` says why.
    InitFailed { name: String, message: String },
    /// The repository list couldn't be saved, so the repository wasn't added.
    NotSaved { name: String },
    /// Git was set up, but the repository list couldn't be saved, so the repository wasn't added.
    GitSetUpNotAdded { name: String },
}

/// What accepting the prompt does.
#[derive(Clone, Debug)]
enum Next {
    Nothing,
    SetUp(PathBuf),
    Add(PathBuf),
    Open(usize),
}

#[derive(Clone, Copy, Debug)]
enum Task {
    Add,
    SetUp,
}

/// Work for another thread: telling what a folder is, or setting git up in it.
#[derive(Debug)]
pub struct Job {
    folder: PathBuf,
    /// The folders of the repositories already added, in order.
    held: Vec<PathBuf>,
    task: Task,
}

/// What a job found, for `Flow::finish`.
#[derive(Debug)]
pub struct Done(Outcome);

#[derive(Debug)]
enum Outcome {
    Add { top: PathBuf, set_up: bool },
    Show(Prompt, Next),
}

impl Job {
    /// Runs git as the job needs. Changes nothing but the folder git is set up in.
    pub fn run(&self, tools: &Tools) -> Done {
        Done(match self.task {
            Task::Add => self.check(tools),
            Task::SetUp => self.set_up(tools),
        })
    }

    /// What the job ends with when it stops before it is done: the message that it failed. Nothing was added.
    pub fn stopped(&self) -> Done {
        let name = folder_name(&self.folder);
        let message = "E6 Code stopped before it was done".to_owned();
        Done(Outcome::Show(
            match self.task {
                Task::Add => Prompt::Failed { name, message },
                Task::SetUp => Prompt::InitFailed { name, message },
            },
            Next::Nothing,
        ))
    }

    fn check(&self, tools: &Tools) -> Outcome {
        if let Some(index) = self.held_at(&self.folder) {
            return self.already(index);
        }
        if std::fs::metadata(&self.folder).is_ok_and(|metadata| !metadata.is_dir()) {
            return Outcome::Show(Prompt::NotAFolder, Next::Nothing);
        }
        let Some(git) = tools.git() else {
            return Outcome::Show(Prompt::NoGit, Next::Nothing);
        };
        let name = folder_name(&self.folder);
        let (prompt, next) = match folder::classify(&self.folder, &git, &tools.places) {
            Kind::Repository(top) => {
                return match self.held_at(&top) {
                    Some(index) => self.already(index),
                    None => Outcome::Add { top, set_up: false },
                };
            }
            Kind::BelowTop(top) => {
                return self.offer(top, |top| Prompt::OfferTop { name, top });
            }
            Kind::LinkedWorktree(main) => {
                return self.offer(main, |main| Prompt::OfferMain { name, main });
            }
            Kind::NotGit(folder) => (Prompt::OfferInit { name }, Next::SetUp(folder)),
            Kind::Refused(reason) => (Prompt::Refused { name, reason }, Next::Nothing),
            Kind::HomeOrDiskTop => (Prompt::HomeOrDiskTop { name }, Next::Nothing),
            Kind::Unreadable => (Prompt::Unreadable { name }, Next::Nothing),
            Kind::NotAFolder => (Prompt::NotAFolder, Next::Nothing),
            Kind::Failed(message) => (Prompt::Failed { name, message }, Next::Nothing),
        };
        Outcome::Show(prompt, next)
    }

    fn set_up(&self, tools: &Tools) -> Outcome {
        let Some(git) = tools.git() else {
            return Outcome::Show(Prompt::NoGit, Next::Nothing);
        };
        match folder::initialize(&self.folder, &git, &tools.places) {
            Ok(top) => Outcome::Add { top, set_up: true },
            Err(InitFailure(message)) => Outcome::Show(
                Prompt::InitFailed {
                    name: folder_name(&self.folder),
                    message,
                },
                Next::Nothing,
            ),
        }
    }

    /// The offer to add `top`, or the "already" message when it is already there.
    fn offer(&self, top: PathBuf, prompt: impl FnOnce(String) -> Prompt) -> Outcome {
        match self.held_at(&top) {
            Some(index) => self.already(index),
            None => Outcome::Show(prompt(folder_name(&top)), Next::Add(top)),
        }
    }

    fn already(&self, index: usize) -> Outcome {
        Outcome::Show(
            Prompt::Already {
                name: folder_name(&self.held[index]),
            },
            Next::Open(index),
        )
    }

    fn held_at(&self, folder: &Path) -> Option<usize> {
        folder::position_among(self.held.iter().map(PathBuf::as_path), folder)
    }
}

/// Whether each of `folders` is there. Only reads each folder's list of names; git doesn't run.
pub fn check(folders: Vec<PathBuf>) -> Vec<(PathBuf, Presence)> {
    folders
        .into_iter()
        .map(|folder| {
            let presence = folder::presence(&folder);
            (folder, presence)
        })
        .collect()
}

/// Adding repositories, in one run of the app.
#[derive(Debug)]
pub struct Flow {
    repositories: Repositories,
    choosing: bool,
    busy: Option<Busy>,
    prompt: Option<(Prompt, Next)>,
    /// How many prompts have shown.
    prompt_serial: u64,
    /// The listed folders not there when last checked, and why. The others count as found.
    presence: HashMap<PathBuf, Presence>,
    /// What was last read of each listed repository that git could read: kept while its folder isn't there.
    git: HashMap<PathBuf, Info>,
    removed: Option<Removed>,
    /// For each repository folder, how many worktrees are being made in it now.
    making: HashMap<PathBuf, usize>,
}

impl Flow {
    /// The flow at start. The folders aren't checked yet, so each counts as there until the dock checks them.
    pub fn new(repositories: Repositories) -> Flow {
        Flow {
            repositories,
            choosing: false,
            busy: None,
            prompt: None,
            prompt_serial: 0,
            presence: HashMap::new(),
            git: HashMap::new(),
            removed: None,
            making: HashMap::new(),
        }
    }

    pub fn view(&self) -> View {
        View {
            repositories: self
                .repositories
                .list()
                .iter()
                .map(|item| {
                    let folder = self.folder_presence(&item.path);
                    let git = self
                        .git
                        .get(&item.path)
                        .filter(|_| folder == Presence::Found);
                    Item {
                        path: item.path.to_string_lossy().into_owned(),
                        name: item.name(),
                        colour: item.colour,
                        folder,
                        branch: git.map(|git| git.branch.clone()),
                        remote: git.and_then(|git| git.remote.clone()),
                        making_worktree: self.making.contains_key(&item.path),
                    }
                })
                .collect(),
            open: self.repositories.open(),
            busy: self.busy.clone(),
            prompt: self.prompt.as_ref().map(|(prompt, _)| prompt.clone()),
            prompt_serial: self.prompt_serial,
            choosing: self.choosing,
            removed: self.removed.clone(),
        }
    }

    /// The listed folders, in order, for `check`.
    pub fn folders(&self) -> Vec<PathBuf> {
        self.repositories
            .list()
            .iter()
            .map(|item| item.path.clone())
            .collect()
    }

    /// The folder of the repository at `index`, if there is one.
    pub fn folder_at(&self, index: usize) -> Option<PathBuf> {
        self.repositories
            .list()
            .get(index)
            .map(|item| item.path.clone())
    }

    /// Where `folder` is in the list, if it is listed.
    pub fn index_of(&self, folder: &Path) -> Option<usize> {
        self.repositories
            .list()
            .iter()
            .position(|item| item.path == folder)
    }

    /// The open repository's folder, if one is open.
    pub fn open_folder(&self) -> Option<PathBuf> {
        self.folder_at(self.repositories.open()?)
    }

    /// Whether `folder` was there when last checked. A folder not checked yet counts as there.
    pub fn folder_presence(&self, folder: &Path) -> Presence {
        self.presence
            .get(folder)
            .copied()
            .unwrap_or(Presence::Found)
    }

    /// Takes what `check` found for some folders; the others stay as they were. Folders no longer listed are left
    /// out, and a folder found there is kept as one not checked, which counts as found. Whether any listed folder is
    /// found otherwise than before.
    pub fn checked(&mut self, found: Vec<(PathBuf, Presence)>) -> bool {
        let listed = self.folders();
        let before = self.presence.clone();
        self.presence.retain(|folder, _| listed.contains(folder));
        for (folder, presence) in found {
            if !listed.contains(&folder) {
                continue;
            }
            if presence == Presence::Found {
                self.presence.remove(&folder);
            } else {
                self.presence.insert(folder, presence);
            }
        }
        self.presence != before
    }

    /// Takes what was read of the repository in `folder`: `None` when git couldn't read it. Left out when the folder
    /// is no longer listed. Whether what it shows changed.
    pub fn read(&mut self, folder: &Path, info: Option<Info>) -> bool {
        if self.index_of(folder).is_none() {
            return false;
        }
        match info {
            Some(info) => self.git.insert(folder.to_path_buf(), info.clone()) != Some(info),
            None => self.git.remove(folder).is_some(),
        }
    }

    /// The name of the repository of `folder`, when it can be removed now: the list holds it, no folder is being
    /// added, the chooser is closed, no prompt shows and no worktree is being made in it.
    pub fn removable(&self, folder: &Path) -> Option<String> {
        if self.choosing
            || self.busy.is_some()
            || self.prompt.is_some()
            || self.making.contains_key(folder)
        {
            return None;
        }
        let item = self
            .repositories
            .list()
            .iter()
            .find(|item| item.path == folder)?;
        Some(item.name())
    }

    /// Removes the repository of `folder`, when it can be removed now (see `removable`). False when it can't, or the
    /// list doesn't hold it; an error, with nothing changed, when the removal can't be saved.
    pub fn remove(&mut self, folder: &Path) -> Result<bool, NotSaved> {
        let Some(name) = self.removable(folder) else {
            return Ok(false);
        };
        if !self.repositories.remove(folder)? {
            return Ok(false);
        }
        self.presence.remove(folder);
        self.git.remove(folder);
        let serial = self.removed.as_ref().map_or(0, |removed| removed.serial) + 1;
        self.removed = Some(Removed { serial, name });
        Ok(true)
    }

    /// The filters of the repository of `folder` that the user said yes to.
    pub fn agreed(&self, folder: &Path) -> Vec<Filter> {
        self.repositories.agreed(folder)
    }

    /// Records a yes for `filters` in the repository of `folder` (see `Repositories::agree`).
    pub fn agree(&mut self, folder: &Path, filters: Vec<Filter>) -> Result<bool, NotSaved> {
        self.repositories.agree(folder, filters)
    }

    /// A worktree is being made in the repository of `folder`, until `worktree_ended`.
    pub fn worktree_started(&mut self, folder: &Path) {
        *self.making.entry(folder.to_path_buf()).or_default() += 1;
    }

    /// A worktree that `worktree_started` noted for the repository of `folder` is made, refused, failed or stopped.
    pub fn worktree_ended(&mut self, folder: &Path) {
        if let Some(count) = self.making.get_mut(folder) {
            *count -= 1;
            if *count == 0 {
                self.making.remove(folder);
            }
        }
    }

    /// Whether the folder chooser may open now: not while it is open or a folder is being added. An offer that shows
    /// stays until a folder is chosen.
    pub fn choose(&mut self) -> bool {
        if self.choosing || self.busy.is_some() {
            return false;
        }
        self.choosing = true;
        true
    }

    /// "Choose another folder": the message goes and the chooser opens.
    pub fn choose_another(&mut self) -> bool {
        let opens = self.choose();
        if opens {
            self.show(None);
        }
        opens
    }

    /// The chooser closed, with the folder the user chose, or `None` when it was cancelled.
    pub fn chosen(&mut self, folder: Option<PathBuf>) -> Option<Job> {
        if !self.choosing {
            return None;
        }
        self.choosing = false;
        Some(self.start(folder?, Task::Add))
    }

    /// macOS didn't open the chooser: nothing is added, and the message says so.
    pub fn didnt_open(&mut self) {
        if !self.choosing {
            return;
        }
        self.choosing = false;
        self.show(Some((Prompt::ChooserDidntOpen, Next::Nothing)));
    }

    /// Things dropped on the window. They count only on first run, one folder at a time.
    pub fn dropped(&mut self, paths: Vec<PathBuf>) -> Option<Job> {
        if !self.repositories.list().is_empty() || self.choosing || self.busy.is_some() {
            return None;
        }
        match <[PathBuf; 1]>::try_from(paths) {
            Ok([folder]) => Some(self.start(folder, Task::Add)),
            Err(paths) if paths.is_empty() => None,
            Err(_) => {
                self.show(Some((Prompt::SeveralFolders, Next::Nothing)));
                None
            }
        }
    }

    /// Accepts the offer that shows: sets git up, or adds the folder it offers. Not while the folder chooser is open or
    /// a job runs.
    pub fn accept(&mut self) -> Option<Job> {
        if self.choosing || self.busy.is_some() {
            return None;
        }
        let (folder, task) = match &self.prompt {
            Some((_, Next::SetUp(folder))) => (folder.clone(), Task::SetUp),
            Some((_, Next::Add(top))) => (top.clone(), Task::Add),
            _ => return None,
        };
        Some(self.start(folder, task))
    }

    /// "Open it": opens the repository that the "already" message is about.
    pub fn open_it(&mut self) -> io::Result<()> {
        let Some((_, Next::Open(index))) = self.prompt else {
            return Ok(());
        };
        self.show(None);
        self.open(index)
    }

    /// Leaves the offer, or closes the message, that shows. Nothing changes.
    pub fn leave(&mut self) {
        self.show(None);
    }

    /// Opens the repository at `index`, and keeps that for the next run when it can.
    pub fn open(&mut self, index: usize) -> io::Result<()> {
        self.repositories.open_at(index).map(drop)
    }

    /// Takes what a job found: adds the repository it found, or shows its offer or message.
    pub fn finish(&mut self, done: Done) {
        self.busy = None;
        let prompt = match done.0 {
            Outcome::Show(prompt, next) => Some((prompt, next)),
            Outcome::Add { top, set_up } => {
                let name = folder_name(&top);
                match self.repositories.add(top) {
                    Ok(Added::New(_)) => None,
                    Ok(Added::Held(index)) => {
                        // Named as the list holds it, as `Job::already` names it.
                        let name = self.repositories.list()[index].name();
                        Some((Prompt::Already { name }, Next::Open(index)))
                    }
                    Err(_) if set_up => Some((Prompt::GitSetUpNotAdded { name }, Next::Nothing)),
                    Err(_) => Some((Prompt::NotSaved { name }, Next::Nothing)),
                }
            }
        };
        self.show(prompt);
    }

    /// Shows `prompt`, or none. Each prompt that shows gets a new number.
    fn show(&mut self, prompt: Option<(Prompt, Next)>) {
        if prompt.is_some() {
            self.prompt_serial += 1;
        }
        self.prompt = prompt;
    }

    fn start(&mut self, folder: PathBuf, task: Task) -> Job {
        self.show(None);
        self.busy = Some(Busy {
            name: folder_name(&folder),
            step: match task {
                Task::Add => BusyStep::Adding,
                Task::SetUp => BusyStep::SettingUp,
            },
        });
        Job {
            folder,
            held: self
                .repositories
                .list()
                .iter()
                .map(|item| item.path.clone())
                .collect(),
            task,
        }
    }
}
