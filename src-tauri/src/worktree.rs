//! A worktree per task (BD-012, first pull request): a second working folder of a repository, on a new branch, made in
//! E6 Code's own worktrees folder in the home folder. Making one runs no hook, no file watcher and no filter that the
//! repository defines without the user's yes, fetches nothing, and leaves the repository folder as it was. It refuses a
//! repository whose own settings include more settings under a condition, as git checks that condition in the new
//! worktree.
//!
//! Each worktree is recorded in the app's data folder from before git changes anything until it is cleaned up, with the
//! process group of the git that fills its folder while that git runs, and when the Mac started. A run of the app that
//! ends while it makes one, by a forced quit for example, leaves the record. The next start for that task waits until
//! that group is gone, unless the Mac has started again since or the group is another user's, then cleans up. Cleaning
//! up runs no hook and no filter, leaves everything as it is when something other than the folder it made is at the
//! folder's path, and removes the branch only while it is at the commit it was made at and no worktree has it checked
//! out. One run of the app at a time holds the data folder.
//!
//! Git reads the data that a repository's worktrees share without a lock of its own, and can fail on a file that
//! another git is writing there. So the gits of this app that change a repository's worktrees take turns.

use std::ffi::OsStr;
use std::fmt;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::git::{self, Git};
pub use crate::group::Stop;
use crate::group::{self, Ran};
use crate::store::{self, Store};
use branch_name::NewBranch;
use recorded_folder::Folder;
use repository_key::{RepositoryKey, common_folder};

/// The worktrees folder in the home folder.
pub const WORKTREES_FOLDER: &str = "E6CodeWorktrees";

/// The worktrees folder of development builds.
pub const DEV_WORKTREES_FOLDER: &str = "E6CodeWorktrees-dev";

/// The file in the worktrees folder that says E6 Code made it.
pub const MARKER_FILE: &str = ".e6code-worktrees";

/// The stored file, in the app's data folder, that records each worktree made or being made.
pub const RECORDS_FILE: &str = "worktrees.json";

/// What a caller asks for: a worktree for `task`, of the repository in `repository`, on a new branch `branch` at
/// `base`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub task: String,
    pub repository: PathBuf,
    pub branch: String,
    pub base: Base,
}

/// The commit a new branch starts at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Base {
    /// A local branch's commit.
    Branch(String),
    /// The repository folder's current commit, for when no branch is checked out.
    CurrentCommit,
}

/// A task's worktree: its repository, its branch and its folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worktree {
    pub task: String,
    pub repository: PathBuf,
    pub branch: String,
    pub folder: PathBuf,
}

/// How making a worktree ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Made {
    /// The worktree and its branch are there.
    Ready(Worktree),
    /// The task has a worktree, but its folder is gone. It isn't made again.
    Missing(Worktree),
    /// The repository defines these filters, and the user hasn't said yes to their commands. Nothing changed. A command
    /// that has the yes can start a program that leaves the process group, by `setsid` for example, and so outlives a
    /// Stop or quitting.
    NeedsYes(Vec<Filter>),
    /// These filters run a program that E6 Code can't find where git looks for it, or can't tell from the command.
    /// Git would leave files without their filter, or fail. Nothing changed.
    ProgramMissing(Vec<MissingProgram>),
    /// Refused before anything changed.
    Refused(Refusal),
    /// Git failed. What was made is cleaned up. The text says why, for the user.
    Failed(String),
    /// Stopped while it was made. What was made is cleaned up.
    Stopped,
}

/// Why a worktree isn't made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The repository has a branch with that name.
    BranchExists,
    /// Another task's worktree has that branch name, made or being made.
    Taken,
    /// Git doesn't allow that branch name.
    NameNotAllowed,
    /// The repository has no commit, as after Initialize git.
    NoCommit,
    /// The repository folder is gone, or isn't a repository's top folder any more.
    RepositoryGone,
    /// The base branch is gone, or no commit is checked out.
    BaseGone,
    /// Files of the base aren't on this Mac, as in a partial clone.
    FilesMissing,
    /// A worktrees folder is there that E6 Code didn't make, or a link is in its place.
    NotOurFolder,
    /// The home folder's path holds a space, so the worktrees folder's would too.
    SpaceInHome,
    /// The source contains the home folder where the worktrees would go.
    DestinationInsideSource,
    /// No git on this Mac.
    NoGit,
    /// The repository's own settings, these, include more settings under a condition. Git checks the condition in
    /// the new worktree, where it may hold when it doesn't in the repository folder, and the settings it adds there,
    /// a hook or a filter for example, aren't checked.
    ConditionalSettings(Vec<ConditionalSetting>),
}

/// A setting of the repository's own that includes more settings under a condition: its key, which holds the
/// condition, and its value, as git gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConditionalSetting {
    pub key: String,
    pub value: String,
}

impl Refusal {
    /// The reason, for the user.
    pub fn reason(&self) -> &'static str {
        match self {
            Refusal::BranchExists => "A branch with this name exists",
            Refusal::Taken => "Another task's worktree has a branch with this name",
            Refusal::NameNotAllowed => "Git doesn't allow this branch name",
            Refusal::NoCommit => "This repository has no commit yet",
            Refusal::RepositoryGone => "The repository folder is gone",
            Refusal::BaseGone => "The base is gone",
            Refusal::FilesMissing => "Files of the base aren't on this Mac",
            Refusal::NotOurFolder => {
                "The worktrees folder in the home folder isn't one that E6 Code made"
            }
            Refusal::DestinationInsideSource => {
                "The worktrees folder would be inside the source repository"
            }
            Refusal::SpaceInHome => "The home folder's path holds a space",
            Refusal::NoGit => "E6 Code can't find git on this Mac",
            Refusal::ConditionalSettings(_) => {
                "This repository's git settings include more settings under a condition"
            }
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(self.reason())
    }
}

/// A file filter that a repository's own git settings define: the driver's name, which of its commands, and the
/// command's text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    pub driver: String,
    pub key: FilterKey,
    pub command: String,
}

/// Which command of a filter driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterKey {
    Clean,
    Smudge,
    Process,
}

impl FilterKey {
    const ALL: [FilterKey; 3] = [FilterKey::Clean, FilterKey::Smudge, FilterKey::Process];

    /// Its name in git's settings.
    fn name(self) -> &'static str {
        match self {
            FilterKey::Clean => "clean",
            FilterKey::Smudge => "smudge",
            FilterKey::Process => "process",
        }
    }
}

/// A filter whose program E6 Code can't find: the filter, and its program as the command names it, without quotes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingProgram {
    pub filter: Filter,
    pub program: String,
}

/// What the filter check found in a worktree that exists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Checked {
    /// Every filter the repository defines has a yes for its command as it is now.
    Agreed,
    /// These filters have no yes for their command as it is now.
    NeedsYes(Vec<Filter>),
    /// Git couldn't read the settings. The text says why.
    Failed(String),
}

/// A task's worktree as recorded, and whether its folder is there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub worktree: Worktree,
    pub present: bool,
}

/// How long a start waits for the programs of an earlier run that ended part way to be gone.
const GONE_LIMIT: Duration = Duration::from_secs(10);

/// How often a make that waits for its repository's turn looks whether it was stopped.
const TURN_CHECK: Duration = Duration::from_millis(50);

/// How long a start tries to hold the data folder that another holder has.
const HOLD_WAIT: Duration = Duration::from_secs(2);

/// The most characters of a repository's or a branch's name that a folder name keeps.
const NAME_LIMIT: usize = 40;

/// The most folders with one name, numbered, that the worktrees folder can hold.
const NUMBER_LIMIT: u32 = 1000;

/// Settings that every git which changes a repository gets: no submodule is filled, the paths git writes are the ones
/// it has always written, so the repository's settings stay as they are, and no maintenance starts in the background.
const FIXED: [(&str, &str); 4] = [
    ("submodule.recurse", "false"),
    ("worktree.useRelativePaths", "false"),
    ("maintenance.auto", "false"),
    ("gc.auto", "0"),
];

/// The settings that define a hook, by name.
const HOOK_SETTINGS: &str = r"^hook\..*\.(command|event)$";

/// The settings that include more settings under a condition (`includeIf.<condition>.path`), whatever the condition.
const CONDITIONAL_SETTINGS: &str = r"^includeif\.";

/// The settings that define a filter's commands.
const FILTER_SETTINGS: &str = r"^filter\..*\.(clean|smudge|process)$";

/// What the records file holds.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Records {
    worktrees: Vec<Record>,
}

/// A path can be reused, and the file system can reuse an inode after deletion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct DirectoryId {
    device: u64,
    inode: u64,
    created: std::time::SystemTime,
}

impl DirectoryId {
    fn read(path: &Path) -> io::Result<Self> {
        let info = fs::symlink_metadata(path)?;
        if !info.is_dir() {
            return Err(io::Error::other("Expected a directory"));
        }
        Ok(Self {
            device: info.dev(),
            inode: info.ino(),
            created: info.created()?,
        })
    }

    fn matches(&self, path: &Path) -> bool {
        Self::read(path).is_ok_and(|current| current == *self)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Creation {
    repository: DirectoryId,
    common: DirectoryId,
    folder: DirectoryId,
}

/// A worktree made or being made, as recorded.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Record {
    #[serde(flatten)]
    worktree: Worktree,
    /// The commit its branch was made at.
    base: String,
    /// Its repository's key. Records that an earlier version saved have none until a make finds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    common: Option<RepositoryKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    creation: Option<Creation>,
    state: State,
    /// The process group of the git that fills its folder, while that git runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    group: Option<i32>,
    /// When the Mac started, as `this_boot` gives it, while `group` is recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    boot: Option<i64>,
}

impl Record {
    fn same_repository(&self, repository: &Path, common: &RepositoryKey) -> bool {
        self.common.as_ref() == Some(common)
            && self.creation.as_ref().is_some_and(|id| {
                id.repository.matches(repository) && id.common.matches(common.path())
            })
    }

    fn present(&self, root: &Path) -> bool {
        let Some(common) = &self.common else {
            return false;
        };
        let Ok(repo) = fs::canonicalize(&self.worktree.repository) else {
            return false;
        };
        self.same_repository(&repo, common)
            && self.worktree.folder.parent() == Some(root)
            && self
                .creation
                .as_ref()
                .is_some_and(|id| id.folder.matches(&self.worktree.folder))
            && recorded_folder::registered(&self.worktree, common.path())
    }

    /// Records `group` as the process group of the git that fills the folder, in this boot of the Mac, or none.
    fn set_group(&mut self, group: Option<i32>) {
        self.group = group;
        self.boot = group.and(this_boot());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
    /// Being made, or left part way by a run that ended or by a cleanup that failed.
    Making,
    Ready,
}

/// What the makes of this run share.
struct Shared {
    records: Vec<Record>,
    /// Set by `quit`: nothing more is made.
    quitting: bool,
    /// The tasks whose worktree is being made, with their Stop.
    running: Vec<(String, Stop)>,
}

/// The worktrees of this run of the app.
pub struct Worktrees {
    home: PathBuf,
    folder: PathBuf,
    git: Box<dyn Fn() -> Option<Git> + Send + Sync>,
    /// The records file, while this run holds the data folder, so that no other run changes the records meanwhile.
    /// Else why this run makes nothing.
    store: Result<Held, String>,
    shared: Mutex<Shared>,
    /// Told each time a make ends.
    ended: Condvar,
    busy: Busy,
}

/// The records file of a data folder that this run holds.
struct Held {
    store: Store,
    /// Holds the data folder until it is dropped.
    lock: File,
    data: PathBuf,
}

impl Held {
    /// Whether the folder held is still the one at the data folder's path: one moved away, with a new one made at
    /// its path, is another run's to hold.
    fn here(&self) -> bool {
        same_folder_file(&self.lock, &self.data)
    }
}

/// Whether the open folder `open` is the one at `path`.
fn same_folder_file(open: &File, path: &Path) -> bool {
    match (open.metadata(), fs::metadata(path)) {
        (Ok(open), Ok(at)) => (open.dev(), open.ino()) == (at.dev(), at.ino()),
        _ => false,
    }
}

/// The repositories whose worktrees a git of this app changes or lists, by their git common folder, which holds the
/// data that a repository's worktrees share.
#[derive(Default)]
struct Busy {
    repositories: Mutex<Vec<RepositoryKey>>,
    /// Told each time a repository's turn ends.
    freed: Condvar,
}

impl Busy {
    /// Waits for the turn of the repository `common`. `None` when `stop` is asked for first.
    fn take(&self, common: &RepositoryKey, stop: &Stop) -> Option<Turn<'_>> {
        let mut busy = self
            .repositories
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        loop {
            if stop.stopped() {
                return None;
            }
            if !busy.iter().any(|taken| taken == common) {
                busy.push(common.clone());
                return Some(Turn {
                    busy: self,
                    common: common.clone(),
                });
            }
            // A Stop doesn't tell `freed`, so this looks again after a while.
            busy = self
                .freed
                .wait_timeout(busy, TURN_CHECK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

/// A repository's turn, until it is dropped.
struct Turn<'a> {
    busy: &'a Busy,
    common: RepositoryKey,
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut busy = self
            .busy
            .repositories
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        busy.retain(|taken| *taken != self.common);
        self.busy.freed.notify_all();
    }
}

/// Git in a repository, during the repository's turn.
struct InTurn<'a> {
    repository: &'a InRepository<'a>,
    turn: &'a Turn<'a>,
}

/// A make that runs, until it is dropped.
struct Running<'a> {
    worktrees: &'a Worktrees,
    task: String,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        let mut shared = self.worktrees.lock();
        shared.running.retain(|(task, _)| *task != self.task);
        self.worktrees.ended.notify_all();
    }
}

/// What the checks found, for making the worktree.
struct Plan {
    /// The branch to make.
    branch: NewBranch,
    /// The commit the branch starts at.
    base: String,
    /// The settings git gets over every other one.
    pins: Vec<(String, String)>,
}

impl Worktrees {
    /// The worktrees in `home`'s worktrees folder, the development one with `development`, recorded in `data`, made
    /// with the git that `git` finds, looked for again each time.
    pub fn new(
        home: &Path,
        development: bool,
        data: &Path,
        git: impl Fn() -> Option<Git> + Send + Sync + 'static,
    ) -> Worktrees {
        // Opened only when held: opening can set the file aside.
        let mut records = Vec::new();
        let store = hold(data).map(|lock| {
            let (store, found) = Store::open::<Records>(data, RECORDS_FILE);
            if let store::Found::Data(found) = found {
                records = found.worktrees;
            }
            Held {
                store,
                lock,
                data: data.to_path_buf(),
            }
        });
        let name = if development {
            DEV_WORKTREES_FOLDER
        } else {
            WORKTREES_FOLDER
        };
        Worktrees {
            home: home.to_path_buf(),
            folder: home.join(name),
            git: Box::new(git),
            store,
            shared: Mutex::new(Shared {
                records,
                quitting: false,
                running: Vec::new(),
            }),
            ended: Condvar::new(),
            busy: Busy::default(),
        }
    }

    /// The worktrees folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Makes a worktree for `request`, with a yes for the filters in `agreed`. Waits until it is made, refused,
    /// failed or stopped. A task that has a worktree gets it back, made once.
    pub fn make(&self, request: &Request, agreed: &[Filter], stop: &Stop) -> Made {
        if let Err(why) = self.held() {
            return Made::Failed(why);
        }
        let _running = match self.start(&request.task, stop) {
            Ok(running) => running,
            Err(made) => return made,
        };
        match self.record(&request.task) {
            Some(record) if record.state == State::Ready => {
                if record.present(&self.folder) {
                    Made::Ready(record.worktree)
                } else {
                    Made::Missing(record.worktree)
                }
            }
            recorded => match self.make_new(request, agreed, stop, recorded) {
                Ok(worktree) => Made::Ready(worktree),
                Err(made) => made,
            },
        }
    }

    /// The worktree recorded for `task`, and whether its folder is there.
    pub fn find(&self, task: &str) -> Option<Found> {
        let record = self
            .record(task)
            .filter(|record| record.state == State::Ready)?;
        Some(Found {
            present: record.present(&self.folder),
            worktree: record.worktree,
        })
    }

    /// Checks the filters of the repository again, for a git command in the worktree in `folder`, against a yes for
    /// those in `agreed`. Runs no filter.
    pub fn check_filters(&self, folder: &Path, agreed: &[Filter]) -> Checked {
        let Some(git) = (self.git)() else {
            return Checked::Failed(Refusal::NoGit.reason().to_owned());
        };
        match read_filters(&InRepository::new(&git, folder.to_path_buf())) {
            Ok(defined) => {
                let asked = needing_yes(&defined, agreed);
                if asked.is_empty() {
                    Checked::Agreed
                } else {
                    Checked::NeedsYes(asked)
                }
            }
            Err(error) => Checked::Failed(error),
        }
    }

    /// Stops every worktree being made, and returns once each is cleaned up: for quitting the app.
    pub fn quit(&self) {
        let mut shared = self.lock();
        shared.quitting = true;
        for (_, stop) in &shared.running {
            stop.stop();
        }
        let _ended = self
            .ended
            .wait_while(shared, |shared| !shared.running.is_empty())
            .unwrap_or_else(PoisonError::into_inner);
    }

    fn lock(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn record(&self, task: &str) -> Option<Record> {
        self.lock()
            .records
            .iter()
            .find(|record| record.worktree.task == task)
            .cloned()
    }

    /// Notes that `task`'s worktree is being made, so that `quit` can stop it and wait for it. Stopped when the app
    /// quits or `stop` was asked for, and failed while the task's worktree is being made already.
    fn start(&self, task: &str, stop: &Stop) -> Result<Running<'_>, Made> {
        let mut shared = self.lock();
        if shared.quitting || stop.stopped() {
            return Err(Made::Stopped);
        }
        if shared.running.iter().any(|(running, _)| running == task) {
            return Err(Made::Failed(
                "This task's worktree is being made".to_owned(),
            ));
        }
        shared.running.push((task.to_owned(), stop.clone()));
        Ok(Running {
            worktrees: self,
            task: task.to_owned(),
        })
    }

    /// Makes the worktree of a task that has none. `recorded` is the record an earlier make left part way, if any.
    fn make_new(
        &self,
        request: &Request,
        agreed: &[Filter],
        stop: &Stop,
        recorded: Option<Record>,
    ) -> Result<Worktree, Made> {
        if self.home.as_os_str().as_bytes().contains(&b' ') {
            return Err(Made::Refused(Refusal::SpaceInHome));
        }
        // Check the directory that would receive the next new folder.
        let parent = if self.check_folder()? {
            &self.folder
        } else {
            &self.home
        };
        let parent = fs::canonicalize(parent).map_err(|error| Made::Failed(error.to_string()))?;
        if fs::canonicalize(&request.repository).is_ok_and(|source| parent.starts_with(source)) {
            return Err(Made::Refused(Refusal::DestinationInsideSource));
        }
        let git = (self.git)().ok_or(Made::Refused(Refusal::NoGit))?;
        self.find_keys(&git);
        if let Some(record) = recorded {
            if let Some(group) = record.group {
                wait_gone(group, record.boot).map_err(Made::Failed)?;
            }
            self.recover(&git, &record, stop)?;
        }
        let (repository, common) = open(&git, &request.repository)?;
        // Checked during the turn, so that the settings that git then reads are the ones checked.
        let turn = self.busy.take(&common, stop).ok_or(Made::Stopped)?;
        let in_turn = InTurn {
            repository: &repository,
            turn: &turn,
        };
        let plan = self.check(&in_turn, request, agreed)?;
        if !self
            .store
            .as_ref()
            .is_ok_and(|held| held.here() && held.store.can_save())
        {
            return Err(Made::Failed(
                "E6 Code can't save its list of worktrees".to_owned(),
            ));
        }
        let record = self.begin(request, &in_turn, &plan, stop)?;
        self.fill(&in_turn, &plan, &record, stop)
    }

    /// Finds the repository key of each record that an earlier version saved without one. A record whose repository
    /// is gone gets none: no make can be in its repository.
    fn find_keys(&self, git: &Git) {
        let mut missing: Vec<PathBuf> = self
            .lock()
            .records
            .iter()
            .filter(|record| record.common.is_none())
            .map(|record| record.worktree.repository.clone())
            .collect();
        missing.sort();
        missing.dedup();
        for repository in missing {
            let key = fs::canonicalize(&repository)
                .ok()
                .filter(|folder| folder.is_dir())
                .and_then(|folder| common_folder(&InRepository::new(git, folder)).ok());
            let Some(key) = key else { continue };
            for record in self.lock().records.iter_mut() {
                if record.common.is_none() && record.worktree.repository == repository {
                    record.common = Some(key.clone());
                }
            }
        }
    }

    /// Whether the worktrees folder is there. Refused when something is there that E6 Code didn't make: a folder that
    /// isn't the user's alone or has no mark, a file, or a link.
    fn check_folder(&self) -> Result<bool, Made> {
        let metadata = match fs::symlink_metadata(&self.folder) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(_) => return Err(Made::Refused(Refusal::NotOurFolder)),
        };
        let marked = fs::symlink_metadata(self.folder.join(MARKER_FILE))
            .is_ok_and(|marker| marker.is_file());
        // SAFETY: geteuid only returns a number.
        let user = unsafe { libc::geteuid() };
        if metadata.is_dir() && metadata.uid() == user && metadata.mode() & 0o777 == 0o700 && marked
        {
            Ok(true)
        } else {
            Err(Made::Refused(Refusal::NotOurFolder))
        }
    }

    /// Checks `request` against the repository, during its turn, and finds what git needs to make the worktree.
    /// Changes nothing.
    fn check(&self, in_turn: &InTurn, request: &Request, agreed: &[Filter]) -> Result<Plan, Made> {
        let refused = |refusal| Err(Made::Refused(refusal));
        let repository = in_turn.repository;
        let git = repository.git;
        let read = |args: &[&str]| repository.read(args).map_err(Made::Failed);

        // Of every kind: git may add new kinds, and what each one holds in the new worktree isn't checked here.
        let conditional: Vec<ConditionalSetting> = read_settings(repository, CONDITIONAL_SETTINGS)
            .map_err(Made::Failed)?
            .into_iter()
            .filter(|setting| matches!(setting.scope.as_str(), "local" | "worktree"))
            .map(|setting| ConditionalSetting {
                key: setting.key,
                value: setting.value,
            })
            .collect();
        if !conditional.is_empty() {
            return refused(Refusal::ConditionalSettings(conditional));
        }

        let branch = &request.branch;
        if !branch_allowed(branch)
            || !read(&["check-ref-format", &format!("refs/heads/{branch}")])?
                .status
                .success()
        {
            return refused(Refusal::NameNotAllowed);
        }

        if !read(&["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])?
            .status
            .success()
        {
            let refs = read(&["for-each-ref", "--count=1"])?;
            if !refs.status.success() {
                return Err(Made::Failed(git::message(&refs)));
            }
            if refs.stdout.trim_ascii().is_empty() {
                return refused(Refusal::NoCommit);
            }
        }

        if taken(&self.lock().records, request, &in_turn.turn.common) {
            return refused(Refusal::Taken);
        }

        let listed = read(&["for-each-ref", "--format=%(refname)", "refs/heads/"])?;
        if !listed.status.success() {
            return Err(Made::Failed(git::message(&listed)));
        }
        let listed = String::from_utf8_lossy(&listed.stdout);
        let checked_out = repository
            .checked_out(in_turn.turn.common.path())
            .map_err(Made::Failed)?;
        let branches: Vec<&str> = listed
            .lines()
            .filter_map(|line| line.strip_prefix("refs/heads/"))
            .chain(checked_out.iter().map(String::as_str))
            .collect();
        let disk =
            branch_name::Disk::of(in_turn.turn.common.path(), &branches).map_err(|error| {
                Made::Failed(format!(
                    "E6 Code can't compare the branch name as the disk does: {error}"
                ))
            })?;
        let Some(new_branch) = NewBranch::check(branch, &branches, &disk) else {
            return refused(Refusal::BranchExists);
        };
        // Git writes a branch through what is at its path: a symbolic ref that it doesn't list, or a link.
        if ref_file(in_turn.turn.common.path(), new_branch.name()).map_err(Made::Failed)?
            != RefFile::None
        {
            return refused(Refusal::BranchExists);
        }

        let commit = |revision: &str| -> Result<Option<String>, Made> {
            let found = read(&[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{revision}^{{commit}}"),
            ])?;
            Ok(found.status.success().then(|| text(&found.stdout)))
        };
        let base = match &request.base {
            Base::Branch(base) => {
                let name = format!("refs/heads/{base}");
                if !name_allowed(base) || !read(&["check-ref-format", &name])?.status.success() {
                    return refused(Refusal::BaseGone);
                }
                let found = read(&["show-ref", "--verify", "--hash", &name])?;
                if found.status.success() {
                    commit(&text(&found.stdout))?
                } else {
                    None
                }
            }
            Base::CurrentCommit => commit("HEAD")?,
        };
        let Some(base) = base else {
            return refused(Refusal::BaseGone);
        };

        let objects = read(&[
            "rev-list",
            "--objects",
            "--no-walk",
            "--missing=print",
            &base,
        ])?;
        if !objects.status.success() {
            return Err(Made::Failed(git::message(&objects)));
        }
        if objects
            .stdout
            .split(|byte| *byte == b'\n')
            .any(|line| line.starts_with(b"?"))
        {
            return refused(Refusal::FilesMissing);
        }

        let hooks = read_settings(repository, HOOK_SETTINGS).map_err(Made::Failed)?;
        let filters = read_filters(repository).map_err(Made::Failed)?;
        let exec_path = read(&["--exec-path"])?;
        if !exec_path.status.success() {
            return Err(Made::Failed(git::message(&exec_path)));
        }
        // Git puts the folder of its own programs before the `PATH` it gets.
        let folders: Vec<PathBuf> = std::iter::once(path(&exec_path.stdout))
            .chain(git::SYSTEM_PATH.split(':').map(PathBuf::from))
            .collect();
        let used = used_drivers(repository, &base, &filters).map_err(Made::Failed)?;
        let missing = missing_programs(&filters, &used, &folders, git.home());
        if !missing.is_empty() {
            return Err(Made::ProgramMissing(missing));
        }
        let asked = needing_yes(&filters, agreed);
        if !asked.is_empty() {
            return Err(Made::NeedsYes(asked));
        }
        let mut pins = hooks_off(&hooks);
        pins.extend(filters_as_checked(&filters));
        pins.extend(required(&filters, &used));
        pins.extend(fixed());
        Ok(Plan {
            branch: new_branch,
            base,
            pins,
        })
    }

    /// Makes the worktrees folder if it isn't there, picks the worktree's folder and makes it, and records the worktree
    /// as being made. All under the lock, so two makes can't pick one folder or one branch name.
    fn begin(
        &self,
        request: &Request,
        in_turn: &InTurn,
        plan: &Plan,
        stop: &Stop,
    ) -> Result<Record, Made> {
        let mut shared = self.lock();
        if shared.quitting || stop.stopped() {
            return Err(Made::Stopped);
        }
        let repository = &in_turn.repository.folder;
        if taken(&shared.records, request, &in_turn.turn.common) {
            return Err(Made::Refused(Refusal::Taken));
        }
        let identify =
            |path: &Path| DirectoryId::read(path).map_err(|error| Made::Failed(error.to_string()));
        let source = identify(repository)?;
        let common = identify(in_turn.turn.common.path())?;
        self.make_folder()?;
        let folder = self.pick_folder(&shared.records, repository, &request.branch)?;
        let record = Record {
            creation: Some(Creation {
                repository: source,
                common,
                folder: identify(&folder)?,
            }),
            worktree: Worktree {
                task: request.task.clone(),
                repository: request.repository.clone(),
                branch: request.branch.clone(),
                folder,
            },
            base: plan.base.clone(),
            common: Some(in_turn.turn.common.clone()),
            state: State::Making,
            group: None,
            boot: None,
        };
        shared.records.push(record.clone());
        if let Err(error) = self.save(&shared) {
            shared.records.pop();
            // Empty: it was made just now.
            let _ = fs::remove_dir(&record.worktree.folder);
            return Err(Made::Failed(error.to_string()));
        }
        Ok(record)
    }

    /// Makes the worktrees folder, the user's alone and marked as E6 Code's, unless it is there.
    fn make_folder(&self) -> Result<(), Made> {
        if self.check_folder()? {
            return Ok(());
        }
        if let Err(error) = DirBuilder::new().mode(0o700).create(&self.folder) {
            return Err(if error.kind() == io::ErrorKind::AlreadyExists {
                Made::Refused(Refusal::NotOurFolder)
            } else {
                Made::Failed(error.to_string())
            });
        }
        // The mode the folder was made with lost what the process's file mode mask takes away.
        let marked =
            fs::set_permissions(&self.folder, fs::Permissions::from_mode(0o700)).and_then(|()| {
                OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o600)
                    .open(self.folder.join(MARKER_FILE))
                    .map(drop)
            });
        if let Err(error) = marked {
            // At most the mark is in it: it was made just now.
            let _ = fs::remove_file(self.folder.join(MARKER_FILE));
            let _ = fs::remove_dir(&self.folder);
            return Err(Made::Failed(error.to_string()));
        }
        Ok(())
    }

    /// Makes the worktree's folder in the worktrees folder, named after the repository's folder and the branch, with
    /// the first number that no folder there has, nor a record's, also on a disk that ignores case.
    fn pick_folder(
        &self,
        records: &[Record],
        repository: &Path,
        branch: &str,
    ) -> Result<PathBuf, Made> {
        let repository_name = repository
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let name = format!(
            "{}-{}",
            slug(&repository_name, "repository"),
            slug(branch, "branch")
        );
        for number in 1..=NUMBER_LIMIT {
            let folder = if number == 1 {
                self.folder.join(&name)
            } else {
                self.folder.join(format!("{name}-{number}"))
            };
            if records
                .iter()
                .any(|record| same_folder(&record.worktree.folder, &folder))
            {
                continue;
            }
            match fs::create_dir(&folder) {
                Ok(()) => return Ok(folder),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(Made::Failed(error.to_string())),
            }
        }
        Err(Made::Failed(
            "The worktrees folder has no free name for this worktree".to_owned(),
        ))
    }

    /// Makes the branch at the base and fills the worktree's folder from it, during the repository's turn. Cleans up
    /// when either fails or is stopped.
    fn fill(
        &self,
        turn: &InTurn,
        plan: &Plan,
        record: &Record,
        stop: &Stop,
    ) -> Result<Worktree, Made> {
        let repository = turn.repository;
        let worktree = &record.worktree;
        let in_turn = Some(turn);
        let branch = format!("refs/heads/{}", plan.branch.name());
        let limit = Some(repository.git.time_limit());
        // An empty old value: only a branch that isn't there is made. Not through a symbolic ref.
        let made = repository.change(
            &plan.pins,
            &["update-ref", "--no-deref", &branch, &plan.base, ""],
            stop,
            limit,
            &mut |_| {},
        );
        match made {
            Ok(Some(output)) if output.status.success() => {}
            Ok(Some(output)) => {
                let exists = repository
                    .read(&["show-ref", "--verify", "--quiet", &branch])
                    .is_ok_and(|exists| exists.status.success());
                let made = if exists {
                    Made::Refused(Refusal::BranchExists)
                } else {
                    Made::Failed(git::message(&output))
                };
                // Git refused, and changed nothing.
                return Err(self.undo(record, None, made));
            }
            Ok(None) => return Err(self.undo(record, in_turn, Made::Stopped)),
            Err(error) => {
                return Err(self.undo(record, in_turn, Made::Failed(error.to_string())));
            }
        }

        let args = [
            OsStr::new("worktree"),
            OsStr::new("add"),
            OsStr::new("--quiet"),
            worktree.folder.as_os_str(),
            OsStr::new(plan.branch.name()),
        ];
        // No time limit: filters may take long. A Stop and quitting still end it.
        let filled = repository.change(&plan.pins, &args, stop, None, &mut |group| {
            self.set_group(&worktree.task, Some(group));
        });
        let failed = match filled {
            Ok(Some(output)) if output.status.success() => None,
            Ok(Some(output)) => Some(Made::Failed(git::message(&output))),
            Ok(None) => Some(Made::Stopped),
            Err(error) => Some(Made::Failed(error.to_string())),
        };
        if let Some(made) = failed {
            return Err(self.undo(record, in_turn, made));
        }

        let mut shared = self.lock();
        if let Some(made) = record_of(&mut shared.records, &worktree.task) {
            made.state = State::Ready;
            made.set_group(None);
        }
        let saved = self.save(&shared);
        drop(shared);
        if let Err(error) = saved {
            return Err(self.undo(record, in_turn, Made::Failed(error.to_string())));
        }
        Ok(worktree.clone())
    }

    /// Records the process group of the git that fills `task`'s worktree folder.
    fn set_group(&self, task: &str, group: Option<i32>) {
        let mut shared = self.lock();
        if let Some(record) = record_of(&mut shared.records, task) {
            record.set_group(group);
        }
        if let Err(error) = self.save(&shared) {
            eprintln!("E6 Code could not save its list of worktrees: {error}");
        }
    }

    /// Cleans up after making the worktree of `record` ended with `made`, which it returns, or a failure when the
    /// cleanup fails. `in_turn` is git in the repository during its turn, when git may have changed the repository.
    fn undo(&self, record: &Record, in_turn: Option<&InTurn>, made: Made) -> Made {
        match self.clean_up(record, in_turn) {
            Ok(()) => made,
            Err(error) => Made::Failed(match made {
                Made::Failed(reason) => format!("{reason}. {error}"),
                _ => error,
            }),
        }
    }

    /// Cleans up what a make that an earlier run of the app left part way may have left in the repository, during the
    /// repository's turn. Stopped when `stop` is asked for while it waits for the turn.
    fn recover(&self, git: &Git, record: &Record, stop: &Stop) -> Result<(), Made> {
        let (repository, common) = open(git, &record.worktree.repository)
            .map_err(|_| Made::Failed("Cannot verify the original repository".to_owned()))?;
        let turn = self.busy.take(&common, stop).ok_or(Made::Stopped)?;
        let in_turn = InTurn {
            repository: &repository,
            turn: &turn,
        };
        self.clean_up(record, Some(&in_turn)).map_err(Made::Failed)
    }

    /// Removes the folder of `record`'s worktree and, with `in_turn`, when git may have changed the repository, the
    /// worktree and the branch while it is at its base. Then removes the record. When a step fails, the record stays,
    /// as being made, so that the next start for the task cleans up again.
    fn clean_up(&self, record: &Record, in_turn: Option<&InTurn>) -> Result<(), String> {
        self.held()?;
        let others = self.lock().records.clone();
        let removed = remove(&self.folder, record, &others, in_turn)
            .map_err(|error| format!("E6 Code couldn't clean up the worktree: {error}"));
        let mut shared = self.lock();
        match &removed {
            Ok(data) => {
                shared
                    .records
                    .retain(|recorded| recorded.worktree.task != record.worktree.task);
                // Git leaves the folder that holds its worktrees' data, empty, when filling a worktree fails, and
                // removes it with the last worktree otherwise. Not while another worktree is made in the
                // repository: git makes that folder before it fills one.
                let key = in_turn.map(|in_turn| &in_turn.turn.common);
                if let (Some(data), Some(key)) = (data, key)
                    && !shared
                        .records
                        .iter()
                        .any(|other| other.common.as_ref() == Some(key))
                {
                    // Only when it is empty.
                    let _ = fs::remove_dir(data);
                }
            }
            Err(_) => {
                if let Some(recorded) = record_of(&mut shared.records, &record.worktree.task) {
                    recorded.state = State::Making;
                    recorded.set_group(None);
                }
            }
        }
        let saved = self.save(&shared);
        removed?;
        saved.map_err(|error| format!("E6 Code couldn't save its list of worktrees: {error}"))
    }

    fn held(&self) -> Result<&Held, String> {
        let held = self.store.as_ref().map_err(Clone::clone)?;
        if !held.here() {
            return Err(
                "E6 Code's data folder was moved, so this copy saves nothing. Quit it, then open it again"
                    .to_owned(),
            );
        }
        Ok(held)
    }

    fn save(&self, shared: &Shared) -> io::Result<()> {
        let records = Records {
            worktrees: shared.records.clone(),
        };
        let held = self.held().map_err(io::Error::other)?;
        if held.store.save(&records)? {
            Ok(())
        } else {
            Err(io::Error::other("E6 Code can't save its list of worktrees"))
        }
    }
}

/// Git, run in a repository's folder, or a worktree's. A search for a repository stops before the folder above it.
struct InRepository<'a> {
    git: &'a Git,
    folder: PathBuf,
    ceilings: Vec<PathBuf>,
}

impl<'a> InRepository<'a> {
    fn new(git: &'a Git, folder: PathBuf) -> InRepository<'a> {
        let ceilings = folder.parent().map(Path::to_path_buf).into_iter().collect();
        InRepository {
            git,
            folder,
            ceilings,
        }
    }

    /// Runs git with `args`, which only read.
    fn read(&self, args: &[&str]) -> Result<Output, String> {
        self.read_with_input(args, None)
    }

    /// Runs git with `args`, which only read, and `input`.
    fn read_with_input(&self, args: &[&str], input: Option<Vec<u8>>) -> Result<Output, String> {
        self.git
            .run_with_input(&self.folder, &self.ceilings, args, input)
            .map_err(|error| error.to_string())
    }

    /// Runs git with `args`, which change the repository, in a process group of its own, with the settings in `pins`
    /// over every other one. `None` when it was stopped.
    fn change<A: AsRef<OsStr>>(
        &self,
        pins: &[(String, String)],
        args: &[A],
        stop: &Stop,
        limit: Option<Duration>,
        started: &mut dyn FnMut(i32),
    ) -> io::Result<Option<Output>> {
        let mut command = self.git.in_group(&self.folder, &self.ceilings, pins);
        command.args(args);
        match group::run(command, stop, limit, started)? {
            Ran::Exited(output) => Ok(Some(output)),
            Ran::Stopped => Ok(None),
            Ran::TimedOut => Err(io::Error::new(
                io::ErrorKind::TimedOut,
                git::no_answer("git", limit.unwrap_or_default()),
            )),
        }
    }

    /// The lines with which git lists the repository's worktrees.
    fn worktree_lines(&self) -> Result<Vec<Vec<u8>>, String> {
        let listed = self.read(&["worktree", "list", "--porcelain", "-z"])?;
        if !listed.status.success() {
            return Err(git::message(&listed));
        }
        Ok(listed
            .stdout
            .split(|byte| *byte == 0)
            .map(<[u8]>::to_vec)
            .collect())
    }

    /// Whether git lists a worktree in `folder`.
    fn lists(&self, folder: &Path) -> Result<bool, String> {
        let lines = self.worktree_lines()?;
        let real = folder
            .parent()
            .and_then(|parent| fs::canonicalize(parent).ok())
            .zip(folder.file_name())
            .map(|(parent, name)| parent.join(name));
        Ok(lines.iter().any(|line| {
            line.strip_prefix(b"worktree ").is_some_and(|listed| {
                let listed = Path::new(OsStr::from_bytes(listed));
                listed == folder || real.as_deref() == Some(listed)
            })
        }))
    }

    /// The branches that the repository's worktrees have checked out, also one with no commit yet, which no ref
    /// holds, and one that a worktree is rebasing, which git lists as detached. `common` is the repository's git
    /// folder, which holds the main worktree's state and, in `worktrees`, each other worktree's.
    fn checked_out(&self, common: &Path) -> Result<Vec<String>, String> {
        let mut names: Vec<String> = self
            .worktree_lines()?
            .iter()
            .filter_map(|line| line.strip_prefix(b"branch refs/heads/"))
            .filter_map(|listed| std::str::from_utf8(listed).ok())
            .map(str::to_owned)
            .collect();
        let mut folders = vec![common.to_path_buf()];
        match fs::read_dir(common.join("worktrees")) {
            Ok(entries) => {
                for entry in entries {
                    folders.push(entry.map_err(|error| error.to_string())?.path());
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
        for folder in folders {
            for state in ["rebase-merge/head-name", "rebase-apply/head-name"] {
                let read = match fs::read(folder.join(state)) {
                    Ok(read) => read,
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                        ) =>
                    {
                        continue;
                    }
                    Err(error) => return Err(error.to_string()),
                };
                if let Some(name) = std::str::from_utf8(&read)
                    .ok()
                    .and_then(|read| read.trim_end().strip_prefix("refs/heads/"))
                {
                    names.push(name.to_owned());
                }
            }
        }
        Ok(names)
    }

    /// Whether a worktree has the branch `branch` checked out, as a disk that ignores case compares names, also
    /// through a symbolic ref.
    fn checks_out(&self, branch: &str, common: &Path) -> Result<bool, String> {
        for listed in self.checked_out(common)? {
            let listed = listed.as_str();
            if branch_name::same(listed, branch) {
                return Ok(true);
            }
            // The branch that a symbolic ref leads to, at its end.
            let target =
                self.read(&["symbolic-ref", "--quiet", &format!("refs/heads/{listed}")])?;
            if target.status.success()
                && text(&target.stdout)
                    .strip_prefix("refs/heads/")
                    .is_some_and(|target| branch_name::same(target, branch))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// Holds the folder `data` for this run with flock(2), which the system lets go when the run ends, however it ends.
/// Else why not, for the user: another run, in this process or another one, holds it, or it can't be held.
fn hold(data: &Path) -> Result<File, String> {
    let cant = |error: io::Error| {
        format!("E6 Code can't hold its data folder, so it makes no worktree: {error}")
    };
    // Store makes the folder when it first saves.
    fs::create_dir_all(data).map_err(cant)?;
    let mut folder = File::open(data).map_err(cant)?;
    // A process that another thread forks keeps a lock that this process let go until it starts its program, so a
    // lock held by this process a moment ago can still be held for a short while.
    let deadline = Instant::now() + HOLD_WAIT;
    let error = loop {
        // SAFETY: flock only reads the descriptor, which `folder` keeps open.
        if unsafe { libc::flock(folder.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            // The folder held is the one at the path, unless it was moved away and a new one made since it was opened.
            if same_folder_file(&folder, data) {
                return Ok(folder);
            }
            if Instant::now() >= deadline {
                break io::Error::other("the data folder was moved while it was opened");
            }
            folder = File::open(data).map_err(cant)?;
            continue;
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::EWOULDBLOCK) || Instant::now() >= deadline {
            break error;
        }
        std::thread::sleep(TURN_CHECK);
    };
    if error.raw_os_error() == Some(libc::EWOULDBLOCK) {
        Err("Another copy of E6 Code uses this data folder, so this one makes no worktree. Quit both copies, then \
             open one again"
            .to_owned())
    } else {
        Err(cant(error))
    }
}

/// What is at the folder of a recorded worktree. In a module of its own, so that nothing else makes an `OwnFolder`.
mod recorded_folder {
    use std::ffi::OsStr;
    use std::fs::{self, DirBuilder};
    use std::io;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    use std::path::{Component, Path, PathBuf};

    /// The folder in the worktrees folder that a folder goes to before it is deleted. Its name starts with `.`, which
    /// no worktree's folder name does.
    const TRASH_FOLDER: &str = ".e6code-trash";

    /// What is at the folder of a recorded worktree.
    pub(super) enum Folder {
        /// The folder E6 Code made for the worktree.
        Own(OwnFolder),
        /// Nothing.
        Gone,
        /// Something E6 Code didn't make for this worktree: a link, a file, a path outside the worktrees folder, or a
        /// folder with files that isn't a worktree of the record's repository.
        Foreign,
    }

    /// A real folder, not a link, right in the worktrees folder, that is empty or whose `.git` file points into the
    /// worktrees data of the record's repository. Only `Folder::of` makes one, and `remove` deletes it only while
    /// the same folder, by device and inode, is at its path.
    pub(super) struct OwnFolder {
        path: PathBuf,
        device: u64,
        inode: u64,
    }

    impl Folder {
        pub(super) fn of(root: &Path, record: &super::Record) -> Folder {
            let folder = &record.worktree.folder;
            let named = matches!(folder.components().next_back(), Some(Component::Normal(_)));
            if !named || folder.parent() != Some(root) {
                return Folder::Foreign;
            }
            let metadata = match fs::symlink_metadata(folder) {
                Ok(metadata) if metadata.is_dir() => metadata,
                Ok(_) => return Folder::Foreign,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Folder::Gone,
                Err(_) => return Folder::Foreign,
            };
            if !record
                .creation
                .as_ref()
                .is_some_and(|id| id.folder.matches(folder))
            {
                return Folder::Foreign;
            }
            let real = |path: &Path| fs::canonicalize(path).ok();
            if real(root).is_none() || folder.parent().and_then(real) != real(root) {
                return Folder::Foreign;
            }
            Folder::Own(OwnFolder {
                path: folder.to_path_buf(),
                device: metadata.dev(),
                inode: metadata.ino(),
            })
        }
    }

    /// Check both directions of the registration without following a link in place of a Git file.
    pub(super) fn registered(tree: &super::Worktree, common: &Path) -> bool {
        fn line(path: &Path) -> Option<Vec<u8>> {
            if !fs::symlink_metadata(path).ok()?.is_file() {
                return None;
            }
            let mut bytes = fs::read(path).ok()?;
            if bytes.last() == Some(&b'\n') {
                bytes.pop();
            }
            Some(bytes)
        }
        let file = tree.folder.join(".git");
        let Some(bytes) = line(&file) else {
            return false;
        };
        let Some(pointer) = bytes.strip_prefix(b"gitdir: ") else {
            return false;
        };
        let admin = Path::new(OsStr::from_bytes(pointer));
        if !matches!(admin.components().next_back(), Some(Component::Normal(_)))
            || admin.parent() != Some(&common.join("worktrees"))
            || !fs::canonicalize(admin).is_ok_and(|real| real == admin)
        {
            return false;
        }
        let Some(back) = line(&admin.join("gitdir")) else {
            return false;
        };
        let Some(shared) = line(&admin.join("commondir")) else {
            return false;
        };
        let Ok(real_file) = fs::canonicalize(&file) else {
            return false;
        };
        Path::new(OsStr::from_bytes(&back)) == real_file
            && fs::canonicalize(admin.join(OsStr::from_bytes(&shared)))
                .is_ok_and(|real| real == common)
            && line(&admin.join("HEAD"))
                .is_some_and(|head| head == format!("ref: refs/heads/{}", tree.branch).as_bytes())
    }

    impl OwnFolder {
        /// Deletes the folder, which is in `root`, unless something else took its place. The folder first moves into
        /// a folder of E6 Code's alone in `root`, on the same disk, and is deleted there only when its device and
        /// inode are still the ones checked. Anything else goes back to the path, and nothing is deleted.
        pub(super) fn remove(self, root: &Path) -> io::Result<()> {
            if fs::symlink_metadata(&self.path)
                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
            {
                return Ok(());
            }
            let trash = root.join(TRASH_FOLDER);
            make_trash(&trash)?;
            let aside = trash.join(format!("{}-{}", self.device, self.inode));
            // What an earlier delete left there is E6 Code's own.
            match fs::remove_dir_all(&aside) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
            match fs::rename(&self.path, &aside) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
                Err(error) => return Err(error),
            }
            let moved = fs::symlink_metadata(&aside)?;
            if !moved.is_dir() || moved.dev() != self.device || moved.ino() != self.inode {
                fs::rename(&aside, &self.path)?;
                return Err(io::Error::other(format!(
                    "Something else than the folder E6 Code made took its place at {}. E6 Code left it as it is",
                    self.path.display()
                )));
            }
            fs::remove_dir_all(&aside)?;
            // Only when it is empty.
            let _ = fs::remove_dir(&trash);
            Ok(())
        }
    }

    /// Makes the folder `trash`, the user's alone, unless it is there as a real folder of the user's.
    fn make_trash(trash: &Path) -> io::Result<()> {
        match DirBuilder::new().mode(0o700).create(trash) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
            _ => {}
        }
        let metadata = fs::symlink_metadata(trash)?;
        // SAFETY: geteuid only returns a number.
        let user = unsafe { libc::geteuid() };
        if metadata.is_dir() && metadata.uid() == user && metadata.mode() & 0o077 == 0 {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "Something else than E6 Code's folder is at {}",
                trash.display()
            )))
        }
    }
}

/// What is at the path of a branch's file in a repository's git data.
#[derive(Debug, PartialEq, Eq)]
enum RefFile {
    /// Nothing: git writes the branch as a new file, or keeps it only in `packed-refs`.
    None,
    /// The branch's own file, with a commit in it.
    Plain,
    /// Anything else, through which git may read or write another ref: a symbolic ref, a link, a file where a folder
    /// goes, or a name that the disk takes as the branch's but that differs from it.
    Other,
}

/// What is at the path of the branch `name` in the git common folder `common`. Each part of the path, from `refs` on,
/// must be a real folder whose name on the disk is the part's own, and the last a file of the same name that isn't a
/// symbolic ref.
fn ref_file(common: &Path, name: &str) -> Result<RefFile, String> {
    let parts: Vec<&str> = ["refs", "heads"]
        .into_iter()
        .chain(name.split('/'))
        .collect();
    let mut path = common.to_path_buf();
    for (index, part) in parts.iter().enumerate() {
        let parent = path.clone();
        path.push(part);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(RefFile::None),
            Err(error) => return Err(error.to_string()),
        };
        // The disk found it by a name that it takes as the part's: it must be the part's own.
        let own_name = fs::read_dir(&parent)
            .map_err(|error| error.to_string())?
            .any(|entry| entry.is_ok_and(|entry| entry.file_name().as_bytes() == part.as_bytes()));
        if !own_name {
            return Ok(RefFile::Other);
        }
        if index + 1 < parts.len() {
            if !metadata.is_dir() {
                return Ok(RefFile::Other);
            }
            continue;
        }
        let symbolic = || fs::read(&path).map(|bytes| bytes.starts_with(b"ref:"));
        return Ok(
            if metadata.is_file() && !symbolic().map_err(|error| error.to_string())? {
                RefFile::Plain
            } else {
                RefFile::Other
            },
        );
    }
    Ok(RefFile::None)
}

/// Whether `one` and `other` are one folder on a disk that ignores case: in the same folder, with names that are one.
fn same_folder(one: &Path, other: &Path) -> bool {
    one.parent() == other.parent()
        && match (one.file_name(), other.file_name()) {
            (Some(one), Some(other)) => {
                branch_name::same(&one.to_string_lossy(), &other.to_string_lossy())
            }
            _ => one == other,
        }
}

/// Removes the folder of `record`'s worktree, which is in `root`. With `in_turn`, when git may have changed the
/// repository, also removes the worktree, and the branch while it is at its base. Git runs no hook and no filter, and
/// isn't stopped. Returns the folder that holds the data of the repository's worktrees, when git ran. Changes nothing
/// when something else than the folder E6 Code made is at its path.
fn remove(
    root: &Path,
    record: &Record,
    others: &[Record],
    in_turn: Option<&InTurn>,
) -> Result<Option<PathBuf>, String> {
    let worktree = &record.worktree;
    let stop = Stop::new();
    let unstopped = |ran: io::Result<Option<Output>>| match ran {
        Ok(Some(output)) => Ok(output),
        Ok(None) => Err("git was stopped".to_owned()),
        Err(error) => Err(error.to_string()),
    };
    let uncertain =
        || "Cannot verify the original repository and worktree. E6 Code kept the record".to_owned();
    if let Some(turn) = in_turn {
        // Never infer ownership from the current occupant of a path in an older record.
        if record.creation.is_none() {
            if matches!(Folder::of(root, record), Folder::Gone)
                && !turn.repository.lists(&worktree.folder)?
                && turn
                    .repository
                    .read(&[
                        "show-ref",
                        "--quiet",
                        "--verify",
                        &format!("refs/heads/{}", worktree.branch),
                    ])?
                    .status
                    .code()
                    == Some(1)
            {
                return Ok(None);
            }
            return Err(uncertain());
        }
        if !record.same_repository(&turn.repository.folder, &turn.turn.common) {
            return Err(uncertain());
        }
    }
    // Another task's folder, also one whose name is the same on a disk that ignores case, isn't this one's.
    let named_by_another = others.iter().any(|other| {
        other.worktree.task != worktree.task
            && same_folder(&other.worktree.folder, &worktree.folder)
    });
    let found = if named_by_another {
        Folder::Foreign
    } else {
        Folder::of(root, record)
    };
    let own = match found {
        Folder::Own(own) => Some(own),
        Folder::Gone => None,
        Folder::Foreign => {
            return Err(format!(
                "Something else than the folder E6 Code made is at {}. E6 Code left it and the repository as they are",
                worktree.folder.display()
            ));
        }
    };
    let pins = match in_turn {
        Some(in_turn) => cleanup_pins(in_turn.repository)?,
        None => Vec::new(),
    };

    let listed = match in_turn {
        Some(turn) => turn.repository.lists(&worktree.folder)?,
        None => false,
    };
    if listed {
        if own.is_none() || !record.present(root) {
            return Err(uncertain());
        }
    } else if own.is_some()
        && !fs::read_dir(&worktree.folder).is_ok_and(|mut entries| entries.next().is_none())
    {
        return Err(uncertain());
    }

    if let Some(InTurn { repository, .. }) = in_turn.filter(|_| listed) {
        // Twice: also a worktree that is locked, as one is while git fills it.
        let args = [
            OsStr::new("worktree"),
            OsStr::new("remove"),
            OsStr::new("-f"),
            OsStr::new("-f"),
            worktree.folder.as_os_str(),
        ];
        let limit = Some(repository.git.time_limit());
        let removed = unstopped(repository.change(&pins, &args, &stop, limit, &mut |_| {}))?;
        if !removed.status.success() && repository.lists(&worktree.folder)? {
            return Err(git::message(&removed));
        }
    }

    // Git removes the folder of a worktree that it lists. A folder that is still there is deleted only while it is the
    // one checked.
    if let Some(own) = own {
        own.remove(root).map_err(|error| error.to_string())?;
    }

    let Some(InTurn { repository, turn }) = in_turn else {
        return Ok(None);
    };
    if !record.same_repository(&repository.folder, &turn.common)
        || common_folder(repository)? != turn.common
    {
        return Err(uncertain());
    }
    let data = turn.common.path().join("worktrees");
    let name = format!("refs/heads/{}", worktree.branch);
    // A branch that a worktree has checked out, as the user may have meanwhile, isn't the make's alone.
    if repository.checks_out(&worktree.branch, turn.common.path())? {
        return Ok(Some(data));
    }
    // Nor is one that isn't a plain branch where git keeps it: a symbolic ref, or one under a link. A branch only in
    // `packed-refs` is plain.
    if ref_file(turn.common.path(), &worktree.branch)? == RefFile::Other {
        return Ok(Some(data));
    }
    let args = ["update-ref", "--no-deref", "-d", &name, &record.base];
    let limit = Some(repository.git.time_limit());
    let deleted = unstopped(repository.change(&pins, &args, &stop, limit, &mut |_| {}))?;
    if !deleted.status.success() {
        let at = repository.read(&["show-ref", "--verify", "--hash", &name])?;
        if at.status.success() && text(&at.stdout) == record.base {
            return Err(git::message(&deleted));
        }
    }
    Ok(Some(data))
}

/// The repository whose top folder is `folder`, and the real path of its git common folder. Refused when the folder
/// is gone or isn't a repository's top folder.
fn open<'a>(git: &'a Git, folder: &Path) -> Result<(InRepository<'a>, RepositoryKey), Made> {
    let gone = Err(Made::Refused(Refusal::RepositoryGone));
    let Some(folder) = fs::canonicalize(folder)
        .ok()
        .filter(|folder| folder.is_dir())
    else {
        return gone;
    };
    let repository = InRepository::new(git, folder);
    let top = repository
        .read(&["rev-parse", "--show-toplevel"])
        .map_err(Made::Failed)?;
    let top = top
        .status
        .success()
        .then(|| fs::canonicalize(path(&top.stdout)).ok())
        .flatten();
    if top.as_ref() != Some(&repository.folder) {
        return gone;
    }
    let common = common_folder(&repository).map_err(Made::Failed)?;
    Ok((repository, common))
}

/// A repository's key. In a module of its own, so that only `common_folder` makes one.
mod repository_key {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde::{Deserialize, Serialize};

    use super::{InRepository, git, path};

    /// The real path of a repository's git common folder, which holds the data that its worktrees share: one key for
    /// one repository, however it is reached, so that its makes take turns and don't take one branch name. Only
    /// `common_folder` makes one, and the records file holds them.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(transparent)]
    pub(super) struct RepositoryKey(PathBuf);

    impl RepositoryKey {
        /// The git common folder.
        pub(super) fn path(&self) -> &Path {
            &self.0
        }
    }

    /// The key of `repository`, from the real path of its git common folder.
    pub(super) fn common_folder(repository: &InRepository) -> Result<RepositoryKey, String> {
        let found = repository.read(&["rev-parse", "--git-common-dir"])?;
        if !found.status.success() {
            return Err(git::message(&found));
        }
        // Relative to the repository folder, unless it is elsewhere.
        fs::canonicalize(repository.folder.join(path(&found.stdout)))
            .map(RepositoryKey)
            .map_err(|error| error.to_string())
    }
}

/// The settings for cleaning up in `repository`: no hook and no filter.
fn cleanup_pins(repository: &InRepository) -> Result<Vec<(String, String)>, String> {
    let mut pins = hooks_off(&read_settings(repository, HOOK_SETTINGS)?);
    for driver in drivers(&read_filters(repository)?) {
        for key in FilterKey::ALL {
            pins.push((format!("filter.{driver}.{}", key.name()), String::new()));
        }
    }
    pins.extend(fixed());
    Ok(pins)
}

/// Waits until no process of the group `group`, recorded in the boot of the Mac that started at `boot`, is left.
fn wait_gone(group: i32, boot: Option<i64>) -> Result<(), String> {
    // 0 and 1 would be this app's own group and launchd's: never one of a git it started.
    if group <= 1 {
        return Ok(());
    }
    // The group ended when the Mac did, and a process of this boot may have its number. When either time isn't known,
    // it may be this boot's.
    if let (Some(then), Some(now)) = (boot, this_boot())
        && then != now
    {
        return Ok(());
    }
    let deadline = Instant::now() + GONE_LIMIT;
    loop {
        // SAFETY: signal 0 only asks whether the group is there, and sends nothing.
        let there = unsafe { libc::killpg(group, 0) };
        // Not there, or another user's, which this app's git never is.
        let error = io::Error::last_os_error().raw_os_error();
        if there == -1 && matches!(error, Some(libc::ESRCH | libc::EPERM)) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(
                "A program that git started for an earlier run of E6 Code is still running"
                    .to_owned(),
            );
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// When the Mac started, in microseconds since 1970, from the last boot record in its login records. `None` when they
/// have none. Read once, because the functions that read them share one place in the records across the process.
fn this_boot() -> Option<i64> {
    static BOOT: OnceLock<Option<i64>> = OnceLock::new();
    *BOOT.get_or_init(|| {
        let mut boot = None;
        // SAFETY: the utmpx functions read the login records one entry at a time, and each entry is read before the
        // next call. Only this function calls them, once.
        unsafe {
            libc::setutxent();
            loop {
                let entry = libc::getutxent();
                if entry.is_null() {
                    break;
                }
                if (*entry).ut_type == libc::BOOT_TIME {
                    let time = (*entry).ut_tv;
                    boot = Some(time.tv_sec * 1_000_000 + i64::from(time.tv_usec));
                }
            }
            libc::endutxent();
        }
        boot
    })
}

/// One setting as `git config --show-scope -z --get-regexp` gives it: where it is from, its key and its value.
struct Setting {
    scope: String,
    key: String,
    value: String,
}

/// The settings whose keys match `pattern`, in the order git reads them.
fn read_settings(repository: &InRepository, pattern: &str) -> Result<Vec<Setting>, String> {
    let output = repository.read(&["config", "--show-scope", "-z", "--get-regexp", pattern])?;
    match output.status.code() {
        Some(0) => {}
        // No setting matches.
        Some(1) => return Ok(Vec::new()),
        _ => return Err(git::message(&output)),
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| "E6 Code can't read the git settings: they aren't UTF-8".to_owned())?;
    // Each is `scope\0key\nvalue\0`; a key with no value at all has no `\n`.
    let mut fields = text.split('\0');
    let mut settings = Vec::new();
    while let (Some(scope), Some(pair)) = (fields.next(), fields.next()) {
        let (key, value) = pair.split_once('\n').unwrap_or((pair, ""));
        settings.push(Setting {
            scope: scope.to_owned(),
            key: key.to_owned(),
            value: value.to_owned(),
        });
    }
    Ok(settings)
}

/// A filter's command as git's settings define it, with the value git uses and where that value is from.
struct Defined {
    filter: Filter,
    scope: String,
}

impl Defined {
    /// Whether the repository's own settings give the command, so that it needs the user's yes. An empty command
    /// runs nothing.
    fn repositorys_own(&self) -> bool {
        matches!(self.scope.as_str(), "local" | "worktree") && !self.filter.command.is_empty()
    }
}

/// The filter commands that git's settings in `repository` define, each once, in the order git first reads them.
fn read_filters(repository: &InRepository) -> Result<Vec<Defined>, String> {
    let mut defined: Vec<Defined> = Vec::new();
    for setting in read_settings(repository, FILTER_SETTINGS)? {
        let Some((driver, key)) = setting
            .key
            .strip_prefix("filter.")
            .and_then(|rest| rest.rsplit_once('.'))
        else {
            continue;
        };
        let Some(key) = FilterKey::ALL.into_iter().find(|known| known.name() == key) else {
            continue;
        };
        // A later value wins, as in git.
        match defined
            .iter_mut()
            .find(|seen| seen.filter.driver == driver && seen.filter.key == key)
        {
            Some(seen) => {
                seen.filter.command = setting.value;
                seen.scope = setting.scope;
            }
            None => defined.push(Defined {
                filter: Filter {
                    driver: driver.to_owned(),
                    key,
                    command: setting.value,
                },
                scope: setting.scope,
            }),
        }
    }
    Ok(defined)
}

/// The repository's own filters in `defined` that have no yes in `agreed`.
fn needing_yes(defined: &[Defined], agreed: &[Filter]) -> Vec<Filter> {
    defined
        .iter()
        .filter(|defined| defined.repositorys_own() && !agreed.contains(&defined.filter))
        .map(|defined| defined.filter.clone())
        .collect()
}

/// The filter drivers in `defined`, each once.
fn drivers(defined: &[Defined]) -> Vec<&str> {
    let mut drivers: Vec<&str> = Vec::new();
    for defined in defined {
        if !drivers.contains(&defined.filter.driver.as_str()) {
            drivers.push(&defined.filter.driver);
        }
    }
    drivers
}

/// Settings that keep each filter's commands as checked, whatever changes in the settings while git runs. A command
/// that isn't set is set to nothing. A filter's process isn't: an empty one turns its other commands off.
fn filters_as_checked(defined: &[Defined]) -> Vec<(String, String)> {
    let mut pins = Vec::new();
    for driver in drivers(defined) {
        for key in FilterKey::ALL {
            let command = defined
                .iter()
                .find(|defined| defined.filter.driver == driver && defined.filter.key == key)
                .map(|defined| defined.filter.command.clone());
            if command.is_some() || key != FilterKey::Process {
                pins.push((
                    format!("filter.{driver}.{}", key.name()),
                    command.unwrap_or_default(),
                ));
            }
        }
    }
    pins
}

/// The commands of the filter driver `driver` in `defined` that git runs: its process when that is set, even to
/// nothing, and else its clean and smudge. A command set to nothing runs nothing, and isn't one of them.
fn commands_run<'d>(defined: &'d [Defined], driver: &str) -> Vec<&'d Filter> {
    let commands: Vec<&Filter> = defined
        .iter()
        .map(|defined| &defined.filter)
        .filter(|filter| filter.driver == driver)
        .collect();
    let run = match commands
        .iter()
        .find(|filter| filter.key == FilterKey::Process)
    {
        Some(process) => vec![*process],
        None => commands,
    };
    run.into_iter()
        .filter(|filter| !filter.command.is_empty())
        .collect()
}

/// The drivers in `defined` that run a command and that a file of the commit `base` uses, by its `filter` attribute.
/// Git reads the attribute as it does when it makes the worktree: from the commit's own `.gitattributes` files, the
/// repository's `info/attributes` and the user's attributes file. Git isn't asked when no driver runs a command.
fn used_drivers<'d>(
    repository: &InRepository,
    base: &str,
    defined: &'d [Defined],
) -> Result<Vec<&'d str>, String> {
    let running: Vec<&str> = drivers(defined)
        .into_iter()
        .filter(|driver| !commands_run(defined, driver).is_empty())
        .collect();
    if running.is_empty() {
        return Ok(running);
    }
    let files = repository.read(&["ls-tree", "-r", "-z", "--name-only", base])?;
    if !files.status.success() {
        return Err(git::message(&files));
    }
    let source = format!("--source={base}");
    let attributes = repository.read_with_input(
        &["check-attr", "--stdin", "-z", &source, "filter"],
        Some(files.stdout),
    )?;
    if !attributes.status.success() {
        return Err(git::message(&attributes));
    }
    // A file's path, the attribute's name and its value, each ended by a NUL. A driver named `set`, `unset` or
    // `unspecified` can't be told from those words, so it counts as used.
    let mut fields: Vec<&[u8]> = attributes.stdout.split(|byte| *byte == 0).collect();
    if !matches!(fields.pop(), Some([])) || !fields.len().is_multiple_of(3) {
        return Err("git listed the files' filters in a form E6 Code doesn't know".to_owned());
    }
    let values: Vec<&[u8]> = fields.chunks(3).map(|file| file[2]).collect();
    Ok(running
        .into_iter()
        .filter(|driver| values.contains(&driver.as_bytes()))
        .collect())
}

/// Settings that make each driver in `used` that runs a command on checkout required, so that a failing command fails
/// the make: one whose program the check couldn't tell, for example. A driver with only a clean isn't made required,
/// as git fails a required driver that has nothing to run on checkout.
fn required(defined: &[Defined], used: &[&str]) -> Vec<(String, String)> {
    used.iter()
        .filter(|driver| {
            commands_run(defined, driver)
                .iter()
                .any(|filter| filter.key != FilterKey::Clean)
        })
        .map(|driver| (format!("filter.{driver}.required"), "true".to_owned()))
        .collect()
}

/// The filters in `defined` that git would run for a driver in `used`, and whose program isn't in `folders`.
fn missing_programs(
    defined: &[Defined],
    used: &[&str],
    folders: &[PathBuf],
    home: Option<&Path>,
) -> Vec<MissingProgram> {
    used.iter()
        .flat_map(|driver| commands_run(defined, driver))
        .filter_map(|filter| {
            missing_program(&filter.command, folders, home).map(|program| MissingProgram {
                filter: filter.clone(),
                program,
            })
        })
        .collect()
}

/// The program that a filter's `command` runs first, when E6 Code can't find it. `None` when the command runs nothing,
/// when its program is a file that can run, and when E6 Code can't tell the program without running the shell.
///
/// The command is read as the shell reads it: blanks part its words, settings (`NAME=value`) and an `exec` with no
/// option may come before the program, and quotes are taken off. A name with no `/` is looked for in `folders`, in
/// order, as the shell looks in `PATH`. A path must start at `/`, or at `~/` for the home folder `home` that the shell
/// gets. Anything else that the shell would change or run itself makes the program unclear: see `next_word`, a setting
/// for `PATH`, a word in `SHELL_WORDS`, and a second command after `;`, `&`, `||` or a new line, which may run when the
/// first one's program is missing. After a single `|` the first program still counts: the shell starts it either way
/// and gives only the last program's status. The programs after a `|` aren't looked up.
fn missing_program(command: &str, folders: &[PathBuf], home: Option<&Path>) -> Option<String> {
    let (program, rest) = first_program(command).ok()??;
    let after = rest.trim_end_matches(BLANKS);
    if after.contains([';', '&', '\n'])
        || after.contains("||")
        || rest.trim_start_matches(BLANKS).starts_with('(')
    {
        return None;
    }
    let path = if program.written.starts_with('~') {
        home?.join(program.text.strip_prefix("~/")?)
    } else {
        PathBuf::from(&program.text)
    };
    let found = if program.text.contains('/') {
        // A path from the folder git runs the command in, which git is filling.
        if !path.is_absolute() {
            return None;
        }
        git::runnable(&path)
    } else {
        folders
            .iter()
            .any(|folder| git::runnable(&folder.join(&program.text)))
    };
    (!found).then_some(program.text)
}

/// The words that the shell runs itself, with no file: its keywords, and its builtins but `exec`.
const SHELL_WORDS: &[&str] = &[
    "!",
    ".",
    ":",
    "[",
    "[[",
    "]]",
    "alias",
    "bg",
    "bind",
    "break",
    "builtin",
    "caller",
    "case",
    "cd",
    "command",
    "compgen",
    "complete",
    "compopt",
    "continue",
    "coproc",
    "declare",
    "dirs",
    "disown",
    "do",
    "done",
    "echo",
    "elif",
    "else",
    "enable",
    "esac",
    "eval",
    "exit",
    "export",
    "false",
    "fc",
    "fg",
    "fi",
    "for",
    "function",
    "getopts",
    "hash",
    "help",
    "history",
    "if",
    "in",
    "jobs",
    "kill",
    "let",
    "local",
    "logout",
    "mapfile",
    "popd",
    "printf",
    "pushd",
    "pwd",
    "read",
    "readarray",
    "readonly",
    "return",
    "select",
    "set",
    "shift",
    "shopt",
    "source",
    "suspend",
    "test",
    "then",
    "time",
    "times",
    "trap",
    "true",
    "type",
    "typeset",
    "ulimit",
    "umask",
    "unalias",
    "unset",
    "until",
    "wait",
    "while",
    "{",
    "}",
];

/// The blanks that part a command's words.
const BLANKS: [char; 3] = [' ', '\t', '\n'];

/// A command whose program E6 Code can't tell without running the shell.
struct Unclear;

/// A word of a command: as written, and as the shell passes it on, with its quotes taken off.
struct Word<'c> {
    written: &'c str,
    text: String,
}

/// The program word of `command`, after any settings and an `exec`, and the rest of the command after it. `Ok(None)`
/// when the command runs nothing.
fn first_program(command: &str) -> Result<Option<(Word<'_>, &str)>, Unclear> {
    let mut rest = command;
    let mut exec = false;
    while let Some((word, after)) = next_word(rest)? {
        rest = after;
        if exec {
            if word.text.starts_with('-') {
                return Err(Unclear);
            }
        } else if let Some((name, _)) = word.written.split_once('=')
            && is_name(name)
        {
            if name == "PATH" {
                return Err(Unclear);
            }
            continue;
        } else if word.text == "exec" {
            exec = true;
            continue;
        }
        if word.text.is_empty() || SHELL_WORDS.contains(&word.text.as_str()) {
            return Err(Unclear);
        }
        return Ok(Some((word, rest)));
    }
    Ok(None)
}

/// Whether `name` can name a shell variable.
fn is_name(name: &str) -> bool {
    name.starts_with(|character: char| character.is_ascii_alphabetic() || character == '_')
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// The first word of `command` and the rest of the command after it, or `Ok(None)` when there is no word. The word is
/// unclear when the shell would change it or take it as more than a word: a character outside quotes other than a
/// letter, a digit, a character that isn't ASCII or one of `-_./+,:@=`; a `~` other than `~/` at its start; `$`, a
/// backtick or `\` in double quotes; a quote that isn't closed; and a `%` anywhere, which git may fill in.
fn next_word(command: &str) -> Result<Option<(Word<'_>, &str)>, Unclear> {
    let start = command.trim_start_matches(BLANKS);
    if start.is_empty() {
        return Ok(None);
    }
    let mut text = String::new();
    let mut characters = start.char_indices();
    if start.starts_with('~') {
        if !start.starts_with("~/") {
            return Err(Unclear);
        }
        text.push('~');
        characters.next();
    }
    let mut end = start.len();
    while let Some((at, character)) = characters.next() {
        match character {
            character if BLANKS.contains(&character) => {
                end = at;
                break;
            }
            '\'' | '"' => loop {
                match characters.next() {
                    Some((_, inside)) if inside == character => break,
                    None | Some((_, '%')) => return Err(Unclear),
                    Some((_, '$' | '`' | '\\')) if character == '"' => return Err(Unclear),
                    Some((_, inside)) => text.push(inside),
                }
            },
            character
                if !character.is_ascii()
                    || character.is_ascii_alphanumeric()
                    || matches!(
                        character,
                        '-' | '_' | '.' | '/' | '+' | ',' | ':' | '@' | '='
                    ) =>
            {
                text.push(character);
            }
            _ => return Err(Unclear),
        }
    }
    let word = Word {
        written: &start[..end],
        text,
    };
    Ok(Some((word, &start[end..])))
}

/// Settings that turn off each hook the settings define by name.
fn hooks_off(settings: &[Setting]) -> Vec<(String, String)> {
    let mut names: Vec<&str> = Vec::new();
    for setting in settings {
        let name = setting
            .key
            .strip_prefix("hook.")
            .and_then(|rest| rest.rsplit_once('.'))
            .map(|(name, _)| name);
        if let Some(name) = name
            && !names.contains(&name)
        {
            names.push(name);
        }
    }
    names
        .into_iter()
        .map(|name| (format!("hook.{name}.enabled"), "false".to_owned()))
        .collect()
}

fn fixed() -> impl Iterator<Item = (String, String)> {
    FIXED
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
}

/// Whether another task's worktree, made or being made, has the branch name `request` asks for in the repository
/// `common`, as a disk that ignores case compares names.
fn taken(records: &[Record], request: &Request, common: &RepositoryKey) -> bool {
    records.iter().any(|record| {
        let worktree = &record.worktree;
        worktree.task != request.task
            && branch_name::same(&worktree.branch, &request.branch)
            && record.common.as_ref() == Some(common)
    })
}

fn record_of<'a>(records: &'a mut [Record], task: &str) -> Option<&'a mut Record> {
    records
        .iter_mut()
        .find(|record| record.worktree.task == task)
}

/// Branch names as a disk that ignores case compares them. In a module of its own, so that only the check makes a
/// `NewBranch`.
mod branch_name {
    use std::collections::HashMap;
    use std::fs::{self, DirBuilder, File};
    use std::io;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use objc2_foundation::{NSString, NSStringCompareOptions};

    /// A branch name that no branch of the repository has, nor `HEAD`, also on a disk that ignores case, as git keeps
    /// some branches in files named after them and others in one file. Only `check` makes one.
    pub(super) struct NewBranch(String);

    impl NewBranch {
        /// `name`, unless it equals one of `branches` or, after case folding and Unicode normalisation, `HEAD`, lies
        /// under or above one of `branches`, or shares a leading part with one that differs only as `disk` compares
        /// names. Parts are split at `/`.
        pub(super) fn check(name: &str, branches: &[&str], disk: &Disk) -> Option<NewBranch> {
            if same(name, "HEAD") {
                return None;
            }
            let parts: Vec<&str> = name.split('/').collect();
            let clashes = |branch: &&str| {
                let other: Vec<&str> = branch.split('/').collect();
                let alike = parts
                    .iter()
                    .zip(&other)
                    .take_while(|(part, other)| disk.alike(part, other))
                    .count();
                alike == parts.len() || alike == other.len() || parts[..alike] != other[..alike]
            };
            if branches.iter().any(clashes) {
                None
            } else {
                Some(NewBranch(name.to_owned()))
            }
        }

        pub(super) fn name(&self) -> &str {
            &self.0
        }
    }

    /// Whether a disk that ignores case takes the names `one` and `other` as one.
    pub(super) fn same(one: &str, other: &str) -> bool {
        folded(one) == folded(other)
    }

    /// Whether a disk that ignores case takes `part` as a name that ends in `.lock`, the name of a lock file git
    /// makes next to a ref.
    pub(super) fn ends_in_lock(part: &str) -> bool {
        folded(part).ends_with(".lock")
    }

    /// How the disk that holds a repository's refs compares name parts, asked of the disk itself: each part of the
    /// existing branches is an empty file in a private folder on that disk, and two parts are alike when one name
    /// finds the other's file. Folding and normalisation miss some pairs that the disk merges. The folder is gone
    /// when this is dropped.
    pub(super) struct Disk {
        folder: PathBuf,
        files: HashMap<String, (u64, u64)>,
    }

    impl Disk {
        /// The parts of `branches` as files in a new folder in `common`, a repository's git folder.
        pub(super) fn of(common: &Path, branches: &[&str]) -> io::Result<Disk> {
            static MADE: AtomicU64 = AtomicU64::new(0);
            let folder = loop {
                let folder = common.join(format!(
                    "e6code-names-{}-{}",
                    std::process::id(),
                    MADE.fetch_add(1, Ordering::Relaxed)
                ));
                match DirBuilder::new().mode(0o700).create(&folder) {
                    Ok(()) => break folder,
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => return Err(error),
                }
            };
            let mut disk = Disk {
                folder,
                files: HashMap::new(),
            };
            for part in branches.iter().flat_map(|branch| branch.split('/')) {
                if disk.files.contains_key(part) {
                    continue;
                }
                let file = disk.folder.join(part);
                match File::create_new(&file) {
                    Ok(_) => {}
                    // A part that the disk takes as one made before.
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    // A part the disk can't name, as too long: git keeps no file with that name either.
                    Err(_) => continue,
                }
                let found = fs::symlink_metadata(&file)?;
                disk.files
                    .insert(part.to_owned(), (found.dev(), found.ino()));
            }
            Ok(disk)
        }

        /// Whether the disk takes `part` and `other`, a part of a branch, as one name.
        fn alike(&self, part: &str, other: &str) -> bool {
            if same(part, other) {
                return true;
            }
            let Some(file) = self.files.get(other) else {
                return false;
            };
            fs::symlink_metadata(self.folder.join(part))
                .is_ok_and(|found| (found.dev(), found.ino()) == *file)
        }
    }

    impl Drop for Disk {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    /// `text` as a disk that ignores case compares it: case folded, then in Unicode's canonical decomposition.
    fn folded(text: &str) -> String {
        NSString::from_str(text)
            .stringByFoldingWithOptions_locale(NSStringCompareOptions::CaseInsensitiveSearch, None)
            .decomposedStringWithCanonicalMapping()
            .to_string()
    }
}

/// Whether `name` can be a branch's name, before git checks it: git's own checks let these through, the empty name,
/// `HEAD` and `@` name something else, and a part that ends in `.lock` in any case is a lock file's name on a disk
/// that ignores case.
fn branch_allowed(name: &str) -> bool {
    name_allowed(name)
        && name != "HEAD"
        && name != "@"
        && !name.split('/').any(branch_name::ends_in_lock)
}

/// Whether `name` can be given to git as a branch's name: not empty, not taken for an option, and no NUL.
fn name_allowed(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && !name.contains('\0')
}

/// `name` as part of a folder name: ASCII letters, digits, `.`, `_` and `-`, with one `-` for each run of other
/// characters, no leading `.` or `-`, no trailing `-`, and at most `NAME_LIMIT` characters. `fallback` when nothing is
/// left.
fn slug(name: &str, fallback: &str) -> String {
    let mut slug = String::new();
    for character in name.chars() {
        let character = if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        {
            character
        } else {
            '-'
        };
        if !(character == '-' && slug.ends_with('-')) {
            slug.push(character);
        }
    }
    let slug: String = slug
        .trim_start_matches(['.', '-'])
        .chars()
        .take(NAME_LIMIT)
        .collect();
    match slug.trim_end_matches('-') {
        "" => fallback.to_owned(),
        slug => slug.to_owned(),
    }
}

/// The path git printed on one line.
fn path(stdout: &[u8]) -> PathBuf {
    PathBuf::from(OsStr::from_bytes(
        stdout.strip_suffix(b"\n").unwrap_or(stdout),
    ))
}

/// What git printed, trimmed.
fn text(stdout: &[u8]) -> String {
    String::from_utf8_lossy(stdout).trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::{missing_program, slug};
    use std::path::{Path, PathBuf};

    /// Decision 0013: the program a filter's command runs first, as the shell finds it, with the folders to look in
    /// and the home folder given. `/usr/bin` isn't one of the folders here, and the home folder is `/bin`. A command
    /// whose program can't be told without running the shell, or that runs more than one command, isn't looked up.
    #[test]
    fn a_filters_program_is_found_as_the_shell_finds_it() {
        let folders = [PathBuf::from("/usr/sbin"), PathBuf::from("/bin")];
        let home = Path::new("/bin");
        let missing = "e6-code-test-no-such-program";
        let rows = [
            // Runs nothing.
            ("", None),
            (" \t\n", None),
            // A name, looked for in each folder in order.
            ("cat", None),
            (" \tcat %f", None),
            ("tr a-z A-Z", Some("tr")),
            ("e6-code-test-no-such-program %f", Some(missing)),
            // A path: a file that can run, from `/`.
            ("/bin/cat --", None),
            (
                "/bin/e6-code-test-no-such-program",
                Some("/bin/e6-code-test-no-such-program"),
            ),
            ("/etc/hosts", Some("/etc/hosts")),
            ("/bin", Some("/bin")),
            // Quotes with nothing in them that the shell changes.
            ("'/bin/cat' %f", None),
            ("\"/bin/cat\"", None),
            ("/bin/'c'at", None),
            ("'e6-code-test-no-such-program' %f", Some(missing)),
            (
                "'/bin/e6-code-test-no-such-program'",
                Some("/bin/e6-code-test-no-such-program"),
            ),
            ("'/bin/no such program' %f", Some("/bin/no such program")),
            // The home folder, when `~` isn't quoted.
            ("~/cat %f", None),
            (
                "~/e6-code-test-no-such-program",
                Some("~/e6-code-test-no-such-program"),
            ),
            ("'~/e6-code-test-no-such-program'", None),
            ("\"~/cat\"", None),
            // Settings for the program, and `exec`.
            ("X=1 cat", None),
            ("X=1 Y='a b' e6-code-test-no-such-program %f", Some(missing)),
            ("exec cat", None),
            ("exec e6-code-test-no-such-program", Some(missing)),
            ("X=1 exec e6-code-test-no-such-program", Some(missing)),
            ("X=1", None),
            ("exec", None),
            // Shell syntax that changes the program, or a path from the folder git runs it in, which is being filled.
            ("$HOME/bin/filter", None),
            ("\"$X\"", None),
            ("`which cat`", None),
            ("$(which cat)", None),
            ("(e6-code-test-no-such-program)", None),
            ("e6-code-test-no-such-program;cat", None),
            ("e6-code-test-no-such-program\\ x", None),
            ("'e6-code-test-no-such-program", None),
            ("2>/dev/null e6-code-test-no-such-program", None),
            ("bin/e6-code-test-no-such-program", None),
            ("./e6-code-test-no-such-program", None),
            ("~root/e6-code-test-no-such-program", None),
            ("PATH=/usr/sbin e6-code-test-no-such-program", None),
            ("X=$Y e6-code-test-no-such-program", None),
            ("exec -a name e6-code-test-no-such-program", None),
            ("/bin/c?t", None),
            ("e6-code-test-no-such-prog*", None),
            // Words the shell runs itself.
            ("eval e6-code-test-no-such-program", None),
            (". ./filter", None),
            (": ; e6-code-test-no-such-program", None),
            ("command e6-code-test-no-such-program", None),
            ("if true; then e6-code-test-no-such-program; fi", None),
            ("{ e6-code-test-no-such-program; }", None),
            ("e6-code-test-no-such-program () (cat)", None),
            // A pipe: its first program runs, and git sees only the last one's status. The programs after it aren't
            // looked up.
            ("e6-code-test-no-such-program | cat", Some(missing)),
            ("e6-code-test-no-such-program %f|cat", Some(missing)),
            ("cat | e6-code-test-no-such-program", None),
            ("e6-code-test-no-such-program |& cat", None),
            ("e6-code-test-no-such-program | cat || cat", None),
            // More than one command: the others may run when the first one's program is missing.
            ("e6-code-test-no-such-program || cat", None),
            ("e6-code-test-no-such-program && cat", None),
            ("e6-code-test-no-such-program ; cat", None),
            ("e6-code-test-no-such-program &", None),
            ("e6-code-test-no-such-program %f\ncat", None),
            // A program that runs others is found itself.
            ("sh -c e6-code-test-no-such-program", None),
        ];
        let wrong: Vec<String> = rows
            .into_iter()
            .filter_map(|(command, program)| {
                let found = missing_program(command, &folders, Some(home));
                (found.as_deref() != program)
                    .then(|| format!("{command:?} gives {found:?}, not {program:?}"))
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(
            missing_program("~/e6-code-test-no-such-program", &folders, None),
            None,
            "with no home folder"
        );
    }

    #[test]
    fn slugs_keep_safe_characters_and_drop_the_rest() {
        assert_eq!(slug("feature/login", "branch"), "feature-login");
        assert_eq!(slug("a//b  c", "branch"), "a-b-c");
        assert_eq!(slug(".dotfiles", "repository"), "dotfiles");
        assert_eq!(slug("--.x-", "branch"), "x");
        assert_eq!(slug("日本", "branch"), "branch");
        assert_eq!(slug(&"a".repeat(60), "branch").len(), 40);
    }
}
