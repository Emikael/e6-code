//! What kind of folder the user gave (BD-003, "What happens to the folder"), and setting git up in one. Git tells
//! where a repository is; the app checks the rest itself. A repository whose top is the home folder or a disk's top
//! folder doesn't count for the folders below it.

use std::ffi::{CStr, CString, OsStr};
use std::fmt;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::git::{self, Git};

/// The home folder and the disks' top folders, which are never added unless chosen themselves, and never get git.
#[derive(Clone, Debug)]
pub struct Places {
    home: Option<PathBuf>,
    disk_tops: Vec<PathBuf>,
}

impl Places {
    /// `home` is the home folder. A disk's top folder is `/`, any folder a disk is mounted at, and each of `disk_tops`.
    pub fn new(home: Option<PathBuf>, disk_tops: Vec<PathBuf>) -> Places {
        Places { home, disk_tops }
    }

    /// The home folder of this Mac, and its disks.
    pub fn this_mac() -> Places {
        let home = std::env::home_dir().map(|home| std::fs::canonicalize(&home).unwrap_or(home));
        Places::new(home, Vec::new())
    }

    /// The home folder, whose git settings git reads.
    pub fn home(&self) -> Option<&Path> {
        self.home.as_deref()
    }

    /// Whether `folder` is the home folder or a disk's top folder.
    pub fn holds(&self, folder: &Path) -> bool {
        self.home
            .as_deref()
            .is_some_and(|home| same_folder(home, folder))
            || folder == Path::new("/")
            || mount_point(folder).as_deref() == Some(folder)
            || self.disk_tops.iter().any(|top| same_folder(top, folder))
    }

    /// The folders a search for the repository of `folder` must not go up into.
    pub(crate) fn ceilings(&self, folder: &Path) -> Vec<PathBuf> {
        let mut ceilings: Vec<PathBuf> = self.home.iter().cloned().collect();
        ceilings.extend(mount_point(folder));
        ceilings.extend(self.disk_tops.iter().cloned());
        ceilings
    }
}

/// What a folder is, and what can be added for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The top folder of a git repository, as its real path: it can be added as it is.
    Repository(PathBuf),
    /// Below a repository's top folder, or in its git data: that top folder can be added.
    BelowTop(PathBuf),
    /// In a linked worktree: the top folder of its main repository can be added.
    LinkedWorktree(PathBuf),
    /// Nothing can be added, for this reason.
    Refused(Refusal),
    /// Not in a git repository, as its real path: git can be set up in it.
    NotGit(PathBuf),
    /// The home folder or a disk's top folder, and not a git repository.
    HomeOrDiskTop,
    /// macOS, or the folder's permissions, keep the app from reading it.
    Unreadable,
    /// A file, not a folder.
    NotAFolder,
    /// Git, or the folder, failed in another way: what happened.
    Failed(String),
}

/// Why a repository can't be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Refusal {
    /// A bare repository has no folder to work in.
    Bare,
    /// A linked worktree whose main repository is bare.
    MainBare,
    /// A linked worktree whose main repository is gone or moved.
    MainGone,
    /// A linked worktree whose main repository has its top at the home folder or a disk's top folder.
    MainAtHomeOrDiskTop,
    /// A linked worktree whose main repository keeps its git data apart from its folder, and git doesn't record where
    /// that folder is.
    MainUnrecorded,
    /// In the git data of a repository whose top is the home folder or a disk's top folder.
    GitDataAtHomeOrDiskTop,
    /// In git data kept apart from the folder it works in, when git doesn't record that folder, or it is gone.
    GitDataWithoutFolder,
}

/// Tells what `folder` is. Writes nothing, and runs nothing but git, which runs nothing the repository names.
pub fn classify(folder: &Path, git: &Git, places: &Places) -> Kind {
    match std::fs::metadata(folder) {
        Ok(metadata) if !metadata.is_dir() => return Kind::NotAFolder,
        Ok(_) => {}
        Err(err) => return unreadable_or_failed(&err),
    }
    if let Err(err) = std::fs::read_dir(folder) {
        return unreadable_or_failed(&err);
    }
    let folder = match std::fs::canonicalize(folder) {
        Ok(folder) => folder,
        Err(err) => return unreadable_or_failed(&err),
    };
    let ceilings = places.ceilings(&folder);
    let found = match locate(git, &folder, &ceilings) {
        Ok(Some(found)) => found,
        Ok(None) => return outside_git(folder, places),
        Err(message) => return Kind::Failed(message),
    };
    if found.bare {
        return Kind::Refused(Refusal::Bare);
    }
    if found.in_git_dir {
        return match main_folder(git, &folder, &found.common_dir, places) {
            Err(message) => Kind::Failed(message),
            Ok(Main::Bare) => Kind::Refused(Refusal::Bare),
            Ok(Main::Gone | Main::Unrecorded) => Kind::Refused(Refusal::GitDataWithoutFolder),
            Ok(Main::At(top)) if places.holds(&top) => {
                Kind::Refused(Refusal::GitDataAtHomeOrDiskTop)
            }
            Ok(Main::At(top)) => Kind::BelowTop(top),
        };
    }
    if found.git_dir != found.common_dir {
        return match main_folder(git, &folder, &found.common_dir, places) {
            Err(message) => Kind::Failed(message),
            Ok(Main::Bare) => Kind::Refused(Refusal::MainBare),
            Ok(Main::Gone) => Kind::Refused(Refusal::MainGone),
            Ok(Main::Unrecorded) => Kind::Refused(Refusal::MainUnrecorded),
            Ok(Main::At(top)) if places.holds(&top) => Kind::Refused(Refusal::MainAtHomeOrDiskTop),
            Ok(Main::At(top)) => Kind::LinkedWorktree(top),
        };
    }
    if !found.in_work_tree {
        return Kind::Failed("git found a repository but no folder to work in".to_owned());
    }
    match top(git, &folder, &ceilings) {
        Err(message) => Kind::Failed(message),
        Ok(top) if same_folder(&top, &folder) => Kind::Repository(folder),
        Ok(top) if places.holds(&top) => outside_git(folder, places),
        Ok(top) => Kind::BelowTop(top),
    }
}

/// Why git couldn't be set up in a folder.
#[derive(Debug)]
pub struct InitFailure(pub String);

impl fmt::Display for InitFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for InitFailure {}

/// Sets git up in `folder`, which must still be a folder that isn't in a git repository and is neither the home folder
/// nor a disk's top folder: an empty repository, on the branch the git settings give, with nothing beside git's data.
/// Returns the folder's real path.
pub fn initialize(folder: &Path, git: &Git, places: &Places) -> Result<PathBuf, InitFailure> {
    let folder = match classify(folder, git, places) {
        Kind::NotGit(folder) => folder,
        Kind::Failed(message) => return Err(InitFailure(message)),
        _ => {
            return Err(InitFailure(
                "it isn't a folder git can be set up in any more".to_owned(),
            ));
        }
    };
    let output = git
        .run(&folder, &[], &["init", "--quiet"])
        .map_err(|err| InitFailure(err.to_string()))?;
    if !output.status.success() {
        return Err(InitFailure(git::message(&output)));
    }
    match classify(&folder, git, places) {
        Kind::Repository(top) if same_folder(&top, &folder) => Ok(folder),
        Kind::Failed(message) => Err(InitFailure(message)),
        _ => Err(InitFailure(
            "git was set up, but the folder doesn't read as a repository".to_owned(),
        )),
    }
}

/// Whether `a` and `b` are the same folder: the same path, or, while both exist, the same file on the same disk,
/// however they were reached and in whatever letter case.
pub fn same_folder(a: &Path, b: &Path) -> bool {
    a == b || identity(a).is_some_and(|identity| Some(identity) == self::identity(b))
}

/// Whether a listed repository's folder is there (BD-006).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Presence {
    Found,
    /// Gone, moved, or something other than a folder in its place.
    Missing,
    /// There, but macOS, or the permissions of it or a folder above it, keep the app from reading it.
    Refused,
}

/// Whether `folder` is there, and can be read. Opening it is what tells a folder its own permissions lock from one
/// that is there: looking it up alone succeeds (decision 0006). Reads only the folder's list of names, and writes
/// nothing; git doesn't run.
pub fn presence(folder: &Path) -> Presence {
    let looked_up = std::fs::metadata(folder).and_then(|metadata| {
        if metadata.is_dir() {
            std::fs::read_dir(folder).map(drop)
        } else {
            Err(io::Error::from(io::ErrorKind::NotADirectory))
        }
    });
    match looked_up {
        Ok(()) => Presence::Found,
        Err(err) if err.kind() == io::ErrorKind::PermissionDenied => Presence::Refused,
        Err(_) => Presence::Missing,
    }
}

/// Where `folder` is among the real paths `held`: the same path, the same path once symbolic links are followed, or,
/// while both exist, the same folder on the same disk, whatever letter case named it.
pub fn position_among<'a>(
    held: impl IntoIterator<Item = &'a Path>,
    folder: &Path,
) -> Option<usize> {
    let real = std::fs::canonicalize(folder).ok();
    held.into_iter()
        .position(|path| real.as_deref() == Some(path) || same_folder(path, folder))
}

/// The disk and the file number of what is at `path`, when it exists.
fn identity(path: &Path) -> Option<(u64, u64)> {
    let metadata = std::fs::metadata(path).ok()?;
    Some((metadata.dev(), metadata.ino()))
}

/// A folder outside any git repository that counts.
fn outside_git(folder: PathBuf, places: &Places) -> Kind {
    match git_entry(&folder, places) {
        Some(entry) if entry.is_file() => Kind::Refused(Refusal::MainGone),
        Some(entry) => Kind::Failed(format!(
            "git can't read the repository in {}",
            entry.parent().unwrap_or(&entry).display()
        )),
        None if places.holds(&folder) => Kind::HomeOrDiskTop,
        None => Kind::NotGit(folder),
    }
}

/// The `.git` in `folder` or a folder above it, up to the home folder or a disk's top folder, which don't count. Git
/// found no repository there, so this is a linked worktree whose main repository is gone, or data git can't read:
/// git is never set up below it.
fn git_entry(folder: &Path, places: &Places) -> Option<PathBuf> {
    folder
        .ancestors()
        .take_while(|dir| *dir == folder || !places.holds(dir))
        .map(|dir| dir.join(".git"))
        .find(|entry| entry.symlink_metadata().is_ok())
}

fn unreadable_or_failed(err: &io::Error) -> Kind {
    if err.kind() == io::ErrorKind::PermissionDenied {
        Kind::Unreadable
    } else {
        Kind::Failed(err.to_string())
    }
}

/// Where git found the repository of a folder.
struct Found {
    git_dir: PathBuf,
    common_dir: PathBuf,
    bare: bool,
    in_git_dir: bool,
    in_work_tree: bool,
}

/// Asks git for the repository of `folder`: `None` when git finds none.
fn locate(git: &Git, folder: &Path, ceilings: &[PathBuf]) -> Result<Option<Found>, String> {
    let output = git
        .run(
            folder,
            ceilings,
            &[
                "rev-parse",
                "--path-format=absolute",
                "--git-dir",
                "--git-common-dir",
                "--is-bare-repository",
                "--is-inside-git-dir",
                "--is-inside-work-tree",
            ],
        )
        .map_err(|err| err.to_string())?;
    if !output.status.success() {
        // A linked worktree whose main repository is gone or moved still has its `.git` file, which `outside_git`
        // finds.
        let message = git::message(&output);
        return if message.starts_with("not a git repository")
            || message.starts_with("gitfile does not point to a valid repository")
        {
            Ok(None)
        } else {
            Err(message)
        };
    }
    let lines: Vec<&[u8]> = output
        .stdout
        .strip_suffix(b"\n")
        .unwrap_or(&output.stdout)
        .split(|byte| *byte == b'\n')
        .collect();
    let [git_dir, common_dir, bare, in_git_dir, in_work_tree] = lines[..] else {
        return Err("git answered in a way the app can't read".to_owned());
    };
    Ok(Some(Found {
        git_dir: from_bytes(git_dir),
        common_dir: from_bytes(common_dir),
        bare: bare == b"true",
        in_git_dir: in_git_dir == b"true",
        in_work_tree: in_work_tree == b"true",
    }))
}

/// The folder a repository's git data works in, which is what can be added for it.
enum Main {
    /// The repository is bare.
    Bare,
    /// The folder, as its real path. It reads as a repository whose top folder is that folder itself, and which works
    /// with this git data.
    At(PathBuf),
    /// Git names a folder, but it is gone, or isn't that repository's top folder any more.
    Gone,
    /// The git data is kept apart from its folder, and git doesn't record where that folder is.
    Unrecorded,
}

/// The folder that the repository of `folder`, whose shared git data is `common_dir`, works in. That is the main
/// worktree git lists first, unless git lists the git data itself: it does so for git data that isn't a folder's
/// `.git`, such as a submodule's, or one set up with `--separate-git-dir`. Only the git data's `core.worktree` then
/// says where its folder is, and git sets it for a submodule but not for git data set up apart.
fn main_folder(
    git: &Git,
    folder: &Path,
    common_dir: &Path,
    places: &Places,
) -> Result<Main, String> {
    let output = git
        .run(
            folder,
            &places.ceilings(folder),
            &["worktree", "list", "--porcelain", "-z"],
        )
        .map_err(|err| err.to_string())?;
    if !output.status.success() {
        return Err(git::message(&output));
    }
    let mut fields = output.stdout.split(|byte| *byte == 0);
    let Some(listed) = fields
        .next()
        .and_then(|first| first.strip_prefix(b"worktree "))
    else {
        return Err("git listed no main worktree".to_owned());
    };
    if fields
        .take_while(|field| !field.is_empty())
        .any(|field| field == b"bare")
    {
        return Ok(Main::Bare);
    }
    let mut path = real(listed);
    if same_folder(&path, common_dir) {
        match work_tree_setting(git, folder, common_dir, places)? {
            Some(set) => path = set,
            None => return Ok(Main::Unrecorded),
        }
    }
    Ok(if is_top(git, &path, common_dir, places)? {
        Main::At(path)
    } else {
        Main::Gone
    })
}

/// The folder that the `core.worktree` of the git data at `common_dir` names, as its real path when it is there. A
/// relative one is relative to the git data. Once `extensions.worktreeConfig` is on, as `git sparse-checkout` turns it
/// on, git also reads the main worktree's own settings from `config.worktree`, after `config`, so a setting there wins.
fn work_tree_setting(
    git: &Git,
    folder: &Path,
    common_dir: &Path,
    places: &Places,
) -> Result<Option<PathBuf>, String> {
    let config = common_dir.join("config");
    let mut files = vec![config.clone()];
    let own_settings = setting(
        git,
        folder,
        places,
        &config,
        &["--bool", "extensions.worktreeConfig"],
    )?;
    if own_settings.as_deref() == Some(b"true".as_slice()) {
        files.insert(0, common_dir.join("config.worktree"));
    }
    for file in files {
        if let Some(named) = setting(git, folder, places, &file, &["core.worktree"])? {
            let path = common_dir.join(from_bytes(&named));
            return Ok(Some(std::fs::canonicalize(&path).unwrap_or(path)));
        }
    }
    Ok(None)
}

/// What the git settings file `file` sets the setting that ends `query` to, or `None` when it doesn't set it, or isn't
/// there. `query` may start with how git is to give the value, as `--bool`.
fn setting(
    git: &Git,
    folder: &Path,
    places: &Places,
    file: &Path,
    query: &[&str],
) -> Result<Option<Vec<u8>>, String> {
    let mut args = vec![
        OsStr::new("config"),
        OsStr::new("--file"),
        file.as_os_str(),
        OsStr::new("--get"),
    ];
    args.extend(query.iter().map(OsStr::new));
    let output = git
        .run(folder, &places.ceilings(folder), &args)
        .map_err(|err| err.to_string())?;
    match output.status.code() {
        Some(0) => {}
        // `git config --get` gives 1 when the setting isn't there, the file included.
        Some(1) => return Ok(None),
        _ => return Err(git::message(&output)),
    }
    Ok(Some(
        output
            .stdout
            .strip_suffix(b"\n")
            .unwrap_or(&output.stdout)
            .to_vec(),
    ))
}

/// Whether `folder` is there and reads as a repository, not bare, whose top folder is `folder` itself and whose git
/// data is at `common_dir`: one that adding takes as it is, for that git data. A folder that `core.worktree` names, or
/// a main folder put back after it was moved, can belong to another repository.
fn is_top(git: &Git, folder: &Path, common_dir: &Path, places: &Places) -> Result<bool, String> {
    if !folder.is_dir() {
        return Ok(false);
    }
    let ceilings = places.ceilings(folder);
    let Some(found) = locate(git, folder, &ceilings)? else {
        return Ok(false);
    };
    if found.bare
        || found.in_git_dir
        || !found.in_work_tree
        || found.git_dir != found.common_dir
        || !same_folder(&found.common_dir, common_dir)
    {
        return Ok(false);
    }
    Ok(same_folder(&top(git, folder, &ceilings)?, folder))
}

/// The top folder of the work tree that holds `folder`.
fn top(git: &Git, folder: &Path, ceilings: &[PathBuf]) -> Result<PathBuf, String> {
    let output = git
        .run(folder, ceilings, &["rev-parse", "--show-toplevel"])
        .map_err(|err| err.to_string())?;
    if !output.status.success() {
        return Err(git::message(&output));
    }
    Ok(real(
        output.stdout.strip_suffix(b"\n").unwrap_or(&output.stdout),
    ))
}

fn from_bytes(bytes: &[u8]) -> PathBuf {
    PathBuf::from(OsStr::from_bytes(bytes))
}

/// The real path of the folder git names, or the name as it is when it isn't there.
fn real(bytes: &[u8]) -> PathBuf {
    let path = from_bytes(bytes);
    std::fs::canonicalize(&path).unwrap_or(path)
}

/// The folder the disk that holds `path` is mounted at.
fn mount_point(path: &Path) -> Option<PathBuf> {
    let c_path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `c_path` ends in a NUL and `stat` has room for a `statfs`.
    if unsafe { libc::statfs(c_path.as_ptr(), stat.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: `statfs` returned 0, so it filled `stat`.
    let stat = unsafe { stat.assume_init() };
    // SAFETY: `statfs` ends `f_mntonname` in a NUL within the array.
    let name = unsafe { CStr::from_ptr(stat.f_mntonname.as_ptr()) };
    Some(from_bytes(name.to_bytes()))
}
