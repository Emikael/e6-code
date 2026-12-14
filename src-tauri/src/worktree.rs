//! A worktree per task (BD-012, first pull request): a second working folder of a repository, on a new branch, made in
//! E6 Code's own worktrees folder in the home folder. Making one runs no hook, no file watcher and no filter that the
//! repository defines without the user's yes, fetches nothing, and leaves the repository folder as it was.

use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::git::Git;
pub use crate::group::Stop;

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
    /// The repository defines these filters, and the user hasn't said yes to their commands. Nothing changed.
    NeedsYes(Vec<Filter>),
    /// Refused before anything changed.
    Refused(Refusal),
    /// Git failed. What was made is cleaned up. The text says why, for the user.
    Failed(String),
    /// Stopped while it was made. What was made is cleaned up.
    Stopped,
}

/// Why a worktree isn't made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    /// No git on this Mac.
    NoGit,
}

impl Refusal {
    /// The reason, for the user.
    pub fn reason(self) -> &'static str {
        match self {
            Refusal::BranchExists => "A branch with this name exists",
            Refusal::Taken => "Another task's worktree has a branch with this name",
            Refusal::NameNotAllowed => "Git doesn't allow this branch name",
            Refusal::NoCommit => "This repository has no commit yet",
            Refusal::RepositoryGone => "The repository folder is gone",
            Refusal::BaseGone => "The base is gone",
            Refusal::FilesMissing => "Files of the base aren't on this Mac",
            Refusal::NotOurFolder => "The worktrees folder in the home folder isn't one that E6 Code made",
            Refusal::SpaceInHome => "The home folder's path holds a space",
            Refusal::NoGit => "E6 Code can't find git on this Mac",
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

/// The worktrees of this run of the app.
pub struct Worktrees {
    _git: Box<dyn Fn() -> Option<Git> + Send + Sync>,
}

impl Worktrees {
    /// The worktrees in `home`'s worktrees folder, the development one with `development`, recorded in `data`, made
    /// with the git that `git` finds, looked for again each time.
    pub fn new(
        _home: &Path,
        _development: bool,
        _data: &Path,
        git: impl Fn() -> Option<Git> + Send + Sync + 'static,
    ) -> Worktrees {
        Worktrees {
            _git: Box::new(git),
        }
    }

    /// The worktrees folder.
    pub fn folder(&self) -> &Path {
        todo!()
    }

    /// Makes a worktree for `request`, with a yes for the filters in `agreed`. Waits until it is made, refused,
    /// failed or stopped. A task that has a worktree gets it back, made once.
    pub fn make(&self, _request: &Request, _agreed: &[Filter], _stop: &Stop) -> Made {
        todo!()
    }

    /// The worktree recorded for `task`, and whether its folder is there.
    pub fn find(&self, _task: &str) -> Option<Found> {
        todo!()
    }

    /// Checks the filters of the repository again, for a git command in the worktree in `folder`, against a yes for
    /// those in `agreed`. Runs no filter.
    pub fn check_filters(&self, _folder: &Path, _agreed: &[Filter]) -> Checked {
        todo!()
    }

    /// Stops every worktree being made, and returns once each is cleaned up: for quitting the app.
    pub fn quit(&self) {
        todo!()
    }
}
