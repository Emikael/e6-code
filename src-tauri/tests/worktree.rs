//! Checks making a worktree per task (BD-012, first pull request) with the git this Mac has. Each test builds a small
//! Mac in a temporary folder: a home folder, whose git settings git reads and where the worktrees folder goes, the
//! app's data folder, and repositories made with that git. Tasks come with BD-011, so the tests name them.

#[allow(dead_code, reason = "not every test program uses every helper")]
mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use common::{TempFolder, snapshot};
use e6_code::git::{Git, Search};
use e6_code::store::DATA_VERSION;
use e6_code::worktree::{
    Base, Checked, DEV_WORKTREES_FOLDER, Filter, FilterKey, Found, MARKER_FILE, Made,
    MissingProgram, RECORDS_FILE, Refusal, Request, Stop, WORKTREES_FOLDER, Worktree, Worktrees,
};

/// A home folder and the app's data folder, in a temporary folder.
struct Mac {
    root: TempFolder,
    home: PathBuf,
    data: PathBuf,
}

impl Mac {
    fn new(label: &str) -> Mac {
        Mac::with_home(label, "home")
    }

    /// A Mac whose home folder is named `home`.
    fn with_home(label: &str, home: &str) -> Mac {
        let root = TempFolder::new(label);
        for name in [home, "data"] {
            std::fs::create_dir(root.path().join(name)).unwrap();
        }
        let home = std::fs::canonicalize(root.path().join(home)).unwrap();
        let data = std::fs::canonicalize(root.path().join("data")).unwrap();
        Mac { root, home, data }
    }

    fn git(&self) -> Git {
        Git::find(&Search::this_mac(), Some(self.home.clone()))
            .expect("the tests need git on this Mac")
    }

    /// The app's worktrees, as a release build has them.
    fn worktrees(&self) -> Worktrees {
        let home = self.home.clone();
        Worktrees::new(&self.home, false, &self.data, move || {
            Git::find(&Search::this_mac(), Some(home.clone()))
        })
    }

    /// The worktrees folder of a release build.
    fn worktrees_folder(&self) -> PathBuf {
        self.home.join(WORKTREES_FOLDER)
    }

    /// The folder at `relative`, made with its parents, as its real path.
    fn folder(&self, relative: &str) -> PathBuf {
        let path = self.root.path().join(relative);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::canonicalize(path).unwrap()
    }

    /// Runs git for a test's setup or check, in `folder`, with this Mac's home folder and a fixed author.
    fn git_output(&self, folder: &Path, args: &[&str]) -> Output {
        Command::new(self.git().program())
            .args(args)
            .current_dir(folder)
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C")
            // A read that refreshes the index would write it, and change what the next snapshot sees.
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            // A commit would start git's maintenance in the background, which writes into the repository while the
            // test takes its snapshots.
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "maintenance.auto")
            .env("GIT_CONFIG_VALUE_0", "false")
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .output()
            .unwrap()
    }

    /// Runs git as `git_output` does, which must succeed. Its output, trimmed.
    fn run_git(&self, folder: &Path, args: &[&str]) -> String {
        let output = self.git_output(folder, args);
        assert!(
            output.status.success(),
            "git {args:?} in {}: {}",
            folder.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    /// A repository at `relative` on `main`, with two commits. The branch `release` is at the first, which holds the
    /// files `first_commit` gives. Its `.gitignore` names `local.env` and `node_modules/`.
    fn repository(&self, relative: &str) -> PathBuf {
        let top = self.folder(relative);
        self.run_git(&top, &["init", "--quiet", "-b", "main"]);
        for (path, bytes) in first_commit() {
            write(&top.join(path), &bytes);
        }
        self.run_git(&top, &["add", "--all"]);
        self.run_git(&top, &["commit", "--quiet", "-m", "First"]);
        self.run_git(&top, &["branch", "release"]);
        write(&top.join("README.md"), b"# A repository, second\n");
        write(&top.join("CHANGES.md"), b"Second\n");
        self.run_git(&top, &["add", "--all"]);
        self.run_git(&top, &["commit", "--quiet", "-m", "Second"]);
        top
    }

    /// Leaves work in progress in `repository`: an unstaged change, a staged file, an untracked file, and ignored
    /// files such as a local environment file and installed packages.
    fn busy(&self, repository: &Path) {
        write(&repository.join("README.md"), b"# Changed here\n");
        write(&repository.join("staged.txt"), b"staged\n");
        self.run_git(repository, &["add", "staged.txt"]);
        write(&repository.join("untracked.txt"), b"untracked\n");
        write(&repository.join("local.env"), b"TOKEN=not-for-worktrees\n");
        write(
            &repository.join("node_modules/package/index.js"),
            b"module.exports = 1;\n",
        );
    }

    /// A repository at `relative` as `repository` makes it, with a third commit on `main` whose `filtered.txt` goes
    /// through the filter `slow`, which the repository's own settings define: `smudge` writes the file and `/bin/cat`
    /// reads it back. The filter is required, so a failing `smudge` fails git. The repository, and its filters.
    fn filtered(&self, relative: &str, smudge: &Path) -> (PathBuf, Vec<Filter>) {
        let top = self.repository(relative);
        write(&top.join(".gitattributes"), b"filtered.txt filter=slow\n");
        write(&top.join("filtered.txt"), b"filtered\n");
        self.run_git(&top, &["add", "--all"]);
        self.run_git(&top, &["commit", "--quiet", "-m", "Filtered"]);
        let smudge = smudge.to_str().unwrap();
        self.run_git(&top, &["config", "filter.slow.clean", "/bin/cat"]);
        self.run_git(&top, &["config", "filter.slow.smudge", smudge]);
        self.run_git(&top, &["config", "filter.slow.required", "true"]);
        let filters = vec![
            filter("slow", FilterKey::Clean, "/bin/cat"),
            filter("slow", FilterKey::Smudge, smudge),
        ];
        (top, filters)
    }

    /// The branches of `repository` and its worktrees, as git lists them.
    fn branches_and_worktrees(&self, repository: &Path) -> [String; 2] {
        [
            self.run_git(
                repository,
                &["for-each-ref", "--format=%(refname) %(objectname)"],
            ),
            self.run_git(repository, &["worktree", "list", "--porcelain"]),
        ]
    }

    /// The names in the worktrees folder.
    fn in_worktrees_folder(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.worktrees_folder())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// The git settings in the home folder.
    fn settings(&self, text: &str) {
        std::fs::write(self.home.join(".gitconfig"), text).unwrap();
    }

    /// What git reads in `repository`: the checked-out branch, the staged and unstaged changes, and the untracked and
    /// ignored files.
    fn state(&self, repository: &Path) -> [String; 4] {
        [
            self.run_git(repository, &["symbolic-ref", "HEAD"]),
            self.run_git(repository, &["diff", "--cached", "--name-status"]),
            self.run_git(repository, &["diff", "--name-status"]),
            self.run_git(
                repository,
                &[
                    "status",
                    "--porcelain",
                    "--ignored",
                    "--untracked-files=all",
                ],
            ),
        ]
    }
}

/// The files of the first commit of `Mac::repository`, by path, with their bytes.
fn first_commit() -> BTreeMap<PathBuf, Vec<u8>> {
    [
        ("README.md", &b"# A repository\n"[..]),
        ("src/main.txt", b"main\n"),
        (".gitignore", b"local.env\nnode_modules/\n"),
    ]
    .into_iter()
    .map(|(path, bytes)| (PathBuf::from(path), bytes.to_vec()))
    .collect()
}

/// Writes `bytes` to `path`, making its folders.
fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

/// Every file under `folder`, by path relative to it, with its bytes, and no folder.
fn files(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    snapshot(folder)
        .into_iter()
        .filter_map(|(path, bytes)| Some((path, bytes?)))
        .collect()
}

/// When each file in `found`, a snapshot of `folder`, was last written, by path. A link's own time, not its target's.
fn modified_times(
    folder: &Path,
    found: &BTreeMap<PathBuf, Option<Vec<u8>>>,
) -> BTreeMap<PathBuf, std::time::SystemTime> {
    found
        .iter()
        .filter(|(_, bytes)| bytes.is_some())
        .map(|(path, _)| {
            let metadata = std::fs::symlink_metadata(folder.join(path)).unwrap();
            (path.clone(), metadata.modified().unwrap())
        })
        .collect()
}

/// A request for `task`'s worktree of `repository`, on the new branch `branch` at the local branch `base`.
fn request(task: &str, repository: &Path, branch: &str, base: &str) -> Request {
    Request {
        task: task.to_owned(),
        repository: repository.to_path_buf(),
        branch: branch.to_owned(),
        base: Base::Branch(base.to_owned()),
    }
}

/// The worktree that `made` gives, which must be ready.
fn ready(made: Made) -> Worktree {
    match made {
        Made::Ready(worktree) => worktree,
        other => panic!("the worktree isn't ready: {other:?}"),
    }
}

/// Criterion 1, with a base branch that isn't checked out.
#[test]
fn a_worktree_has_the_committed_files_of_its_base_on_a_new_branch() {
    let mac = Mac::new("worktree-files");
    let repository = mac.repository("projects/factory-app");
    mac.busy(&repository);
    let base = mac.run_git(&repository, &["rev-parse", "release"]);

    let worktree = ready(mac.worktrees().make(
        &request("task-1", &repository, "feature/login", "release"),
        &[],
        &Stop::new(),
    ));

    assert_eq!(worktree.task, "task-1");
    assert_eq!(worktree.repository, repository);
    assert_eq!(worktree.branch, "feature/login");
    assert_eq!(
        worktree.folder.parent(),
        Some(mac.worktrees_folder().as_path()),
        "the folder is in E6 Code's worktrees folder"
    );
    assert!(!worktree.folder.starts_with(&repository));
    let mut found = files(&worktree.folder);
    let link = found
        .remove(Path::new(".git"))
        .expect("the worktree has a .git file");
    assert!(
        link.starts_with(b"gitdir: "),
        "the .git file links to the repository's git data"
    );
    assert_eq!(
        found,
        first_commit(),
        "the folder holds the base's committed files and nothing else"
    );
    assert_eq!(
        mac.run_git(&worktree.folder, &["symbolic-ref", "HEAD"]),
        "refs/heads/feature/login"
    );
    assert_eq!(mac.run_git(&worktree.folder, &["rev-parse", "HEAD"]), base);
    assert_eq!(
        mac.run_git(&repository, &["rev-parse", "refs/heads/feature/login"]),
        base,
        "the new branch is at the base's commit"
    );
    assert_eq!(
        mac.run_git(
            &worktree.folder,
            &[
                "status",
                "--porcelain",
                "--ignored",
                "--untracked-files=all"
            ]
        ),
        "",
        "the worktree has no change, untracked file or ignored file"
    );
}

/// Criterion 1, with no branch checked out in the repository folder.
#[test]
fn a_worktree_can_start_at_the_current_commit_when_no_branch_is_checked_out() {
    let mac = Mac::new("worktree-detached");
    let repository = mac.repository("factory-app");
    mac.run_git(&repository, &["checkout", "--quiet", "--detach", "release"]);
    let base = mac.run_git(&repository, &["rev-parse", "HEAD"]);

    let worktree = ready(mac.worktrees().make(
        &Request {
            task: "task-1".to_owned(),
            repository: repository.clone(),
            branch: "fix-crash".to_owned(),
            base: Base::CurrentCommit,
        },
        &[],
        &Stop::new(),
    ));

    assert_eq!(
        mac.run_git(&worktree.folder, &["symbolic-ref", "HEAD"]),
        "refs/heads/fix-crash"
    );
    assert_eq!(mac.run_git(&worktree.folder, &["rev-parse", "HEAD"]), base);
    let mut found = files(&worktree.folder);
    found.remove(Path::new(".git"));
    assert_eq!(found, first_commit());
}

/// Criterion 2. The user's settings ask git to write relative paths, which would change the repository's settings.
/// A file written again with the same bytes counts as changed: only the new branch, its log and the new worktree's
/// data may be written.
#[test]
fn making_a_worktree_leaves_the_repository_folder_as_it_was() {
    let mac = Mac::new("worktree-untouched");
    mac.settings("[worktree]\n\tuseRelativePaths = true\n");
    let repository = mac.repository("factory-app");
    mac.busy(&repository);
    let state = mac.state(&repository);
    let before = snapshot(&repository);
    let times_before = modified_times(&repository, &before);

    let worktree = ready(mac.worktrees().make(
        &request("task-1", &repository, "feature/login", "main"),
        &[],
        &Stop::new(),
    ));

    let after = snapshot(&repository);
    let times_after = modified_times(&repository, &after);
    let new_in_git_data = [
        ".git/worktrees",
        ".git/refs/heads/feature",
        ".git/logs/refs/heads/feature",
    ];
    for (path, bytes) in &after {
        if before.get(path) != Some(bytes) {
            assert!(
                new_in_git_data.iter().any(|new| path.starts_with(new)),
                "{} changed",
                path.display()
            );
        }
    }
    for path in before.keys() {
        assert!(after.contains_key(path), "{} is gone", path.display());
    }
    let worktree_data = mac.run_git(&worktree.folder, &["rev-parse", "--absolute-git-dir"]);
    let written = [
        PathBuf::from(".git/refs/heads/feature/login"),
        PathBuf::from(".git/logs/refs/heads/feature/login"),
        Path::new(".git/worktrees").join(Path::new(&worktree_data).file_name().unwrap()),
    ];
    for (path, time) in &times_before {
        if !written.iter().any(|new| path.starts_with(new)) {
            assert_eq!(
                times_after.get(path),
                Some(time),
                "{} was written",
                path.display()
            );
        }
    }
    assert_eq!(
        mac.state(&repository),
        state,
        "the checked-out branch, staged and unstaged changes, untracked and ignored files are as before"
    );
}

/// BD-012, "Making a worktree": the reasons for the user. A branch that exists has the description's own words, and
/// a repository with no commit has its "no commit yet".
#[test]
fn each_refusal_gives_its_reason() {
    let reasons = [
        (Refusal::BranchExists, "A branch with this name exists"),
        (
            Refusal::Taken,
            "Another task's worktree has a branch with this name",
        ),
        (
            Refusal::NameNotAllowed,
            "Git doesn't allow this branch name",
        ),
        (Refusal::NoCommit, "This repository has no commit yet"),
        (Refusal::RepositoryGone, "The repository folder is gone"),
        (Refusal::BaseGone, "The base is gone"),
        (
            Refusal::FilesMissing,
            "Files of the base aren't on this Mac",
        ),
        (
            Refusal::NotOurFolder,
            "The worktrees folder in the home folder isn't one that E6 Code made",
        ),
        (Refusal::SpaceInHome, "The home folder's path holds a space"),
        (Refusal::NoGit, "E6 Code can't find git on this Mac"),
        (
            Refusal::ConditionalSettings(Vec::new()),
            "This repository's git settings include more settings under a condition",
        ),
    ];
    for (refusal, reason) in reasons {
        assert_eq!(refusal.reason(), reason);
        assert_eq!(refusal.to_string(), reason);
    }
}

/// Makes a worktree with `worktrees` for `request`, which must be refused for `refusal`, with nothing in the test's
/// folder changed: no repository, no git data, no home folder and no data folder.
fn assert_refused(mac: &Mac, worktrees: &Worktrees, request: &Request, refusal: Refusal) {
    assert_nothing_made(mac, worktrees, request, Made::Refused(refusal));
}

/// Makes a worktree with `worktrees` for `request`, which must end as `made`, with nothing in the test's folder
/// changed.
fn assert_nothing_made(mac: &Mac, worktrees: &Worktrees, request: &Request, made: Made) {
    let before = snapshot(mac.root.path());
    assert_eq!(
        worktrees.make(request, &[], &Stop::new()),
        made,
        "for {request:?}"
    );
    assert_eq!(
        snapshot(mac.root.path()),
        before,
        "refusing {request:?} changed a file"
    );
}

/// Criterion 3: a branch name that exists.
#[test]
fn a_branch_name_that_exists_is_refused() {
    let mac = Mac::new("worktree-refused-exists");
    let repository = mac.repository("factory-app");
    assert_refused(
        &mac,
        &mac.worktrees(),
        &request("task-1", &repository, "release", "main"),
        Refusal::BranchExists,
    );
}

/// Criterion 3: names git doesn't allow for a branch, and an empty one.
#[test]
fn a_branch_name_that_git_does_not_allow_is_refused() {
    let mac = Mac::new("worktree-refused-name");
    let repository = mac.repository("factory-app");
    let worktrees = mac.worktrees();
    for name in [
        "",
        "bad..name",
        "-dash",
        "with space",
        "end.lock",
        "end/",
        "a~b",
        "a:b",
        "HEAD",
        "@",
    ] {
        assert_refused(
            &mac,
            &worktrees,
            &request("task-1", &repository, name, "main"),
            Refusal::NameNotAllowed,
        );
    }
}

/// Criterion 3: a repository with no commit, as after Initialize git, with either base.
#[test]
fn a_repository_with_no_commit_is_refused() {
    let mac = Mac::new("worktree-refused-no-commit");
    let repository = mac.folder("new-project");
    mac.run_git(&repository, &["init", "--quiet", "-b", "main"]);
    let worktrees = mac.worktrees();
    assert_refused(
        &mac,
        &worktrees,
        &request("task-1", &repository, "first", "main"),
        Refusal::NoCommit,
    );
    let current = Request {
        base: Base::CurrentCommit,
        ..request("task-1", &repository, "first", "main")
    };
    assert_refused(&mac, &worktrees, &current, Refusal::NoCommit);
}

/// Criterion 3: a repository folder that is gone, or that isn't a repository's top folder.
#[test]
fn a_repository_folder_that_is_gone_is_refused() {
    let mac = Mac::new("worktree-refused-gone");
    let repository = mac.repository("factory-app");
    let plain = mac.folder("plain");
    let worktrees = mac.worktrees();
    for folder in [mac.root.path().join("gone"), plain, repository.join("src")] {
        assert_refused(
            &mac,
            &worktrees,
            &request("task-1", &folder, "feature", "main"),
            Refusal::RepositoryGone,
        );
    }
}

/// Criterion 3: a base branch that is gone, a tag in place of a branch, and no checked-out commit.
#[test]
fn a_base_that_is_gone_is_refused() {
    let mac = Mac::new("worktree-refused-base");
    let repository = mac.repository("factory-app");
    mac.run_git(&repository, &["tag", "v1", "release"]);
    let worktrees = mac.worktrees();
    for base in ["gone", "v1"] {
        assert_refused(
            &mac,
            &worktrees,
            &request("task-1", &repository, "feature", base),
            Refusal::BaseGone,
        );
    }
}

/// Criterion 3: a partial clone whose files of the base were never fetched. Nothing is fetched to make up for them.
#[test]
fn a_base_whose_files_are_not_on_this_mac_is_refused() {
    let mac = Mac::new("worktree-refused-partial");
    let server = mac.repository("server");
    mac.run_git(&server, &["config", "uploadpack.allowFilter", "true"]);
    let clones = mac.folder("clones");
    let url = format!("file://{}", server.display());
    mac.run_git(
        &clones,
        &[
            "clone",
            "--quiet",
            "--filter=blob:none",
            "--no-checkout",
            &url,
            "client",
        ],
    );
    let client = clones.join("client");
    assert_refused(
        &mac,
        &mac.worktrees(),
        &request("task-1", &client, "feature", "main"),
        Refusal::FilesMissing,
    );
}

/// Criterion 3: a home folder whose path holds a space.
#[test]
fn a_home_folder_whose_path_holds_a_space_is_refused() {
    let mac = Mac::with_home("worktree-refused-space", "my home");
    let repository = mac.repository("factory-app");
    assert_refused(
        &mac,
        &mac.worktrees(),
        &request("task-1", &repository, "feature", "main"),
        Refusal::SpaceInHome,
    );
}

/// Criterion 3: a worktrees folder that E6 Code didn't make, a file in its place, and links in its place, also to a
/// folder that looks like one E6 Code made.
#[test]
fn a_worktrees_folder_that_e6_code_did_not_make_is_refused() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let mac = Mac::new("worktree-refused-folder");
    let repository = mac.repository("factory-app");
    let worktrees = mac.worktrees();
    let in_its_place = mac.worktrees_folder();
    let elsewhere = mac.folder("elsewhere");
    std::fs::write(elsewhere.join(MARKER_FILE), b"").unwrap();
    std::fs::set_permissions(&elsewhere, std::fs::Permissions::from_mode(0o700)).unwrap();
    let ask = request("task-1", &repository, "feature", "main");

    std::fs::create_dir(&in_its_place).unwrap();
    std::fs::set_permissions(&in_its_place, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_refused(&mac, &worktrees, &ask, Refusal::NotOurFolder);
    std::fs::remove_dir(&in_its_place).unwrap();

    std::fs::write(&in_its_place, b"").unwrap();
    assert_refused(&mac, &worktrees, &ask, Refusal::NotOurFolder);
    std::fs::remove_file(&in_its_place).unwrap();

    symlink(&elsewhere, &in_its_place).unwrap();
    assert_refused(&mac, &worktrees, &ask, Refusal::NotOurFolder);
    std::fs::remove_file(&in_its_place).unwrap();

    symlink(mac.root.path().join("nowhere"), &in_its_place).unwrap();
    assert_refused(&mac, &worktrees, &ask, Refusal::NotOurFolder);
}

/// Without git on this Mac, nothing is made.
#[test]
fn with_no_git_nothing_is_made() {
    let mac = Mac::new("worktree-refused-no-git");
    let repository = mac.repository("factory-app");
    let worktrees = Worktrees::new(&mac.home, false, &mac.data, || None);
    assert_refused(
        &mac,
        &worktrees,
        &request("task-1", &repository, "feature", "main"),
        Refusal::NoGit,
    );
}

/// A filter, by driver, which command and its text.
fn filter(driver: &str, key: FilterKey, command: &str) -> Filter {
    Filter {
        driver: driver.to_owned(),
        key,
        command: command.to_owned(),
    }
}

/// Writes a shell script that anyone may run to `path`.
fn script(path: &Path, text: &str) {
    use std::os::unix::fs::PermissionsExt;

    write(path, text.as_bytes());
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A smudge filter in its own folder that holds git up: it adds `smudge` to the file `RUNS`, starts a `sleep` in the
/// background, writes its own process ID to `PID` and the `sleep`'s to `CHILD`, and waits while the file `HOLD` is
/// there.
struct Held {
    folder: PathBuf,
    script: PathBuf,
}

impl Held {
    fn new(folder: PathBuf) -> Held {
        let script_path = folder.join("smudge.sh");
        let at = |name: &str| format!("'{}'", folder.join(name).display());
        write(&folder.join("HOLD"), b"");
        script(
            &script_path,
            &format!(
                "#!/bin/sh\n\
                 echo smudge >> {runs}\n\
                 /bin/sleep 600 </dev/null >/dev/null 2>&1 &\n\
                 echo $! > {child_new} && /bin/mv {child_new} {child}\n\
                 echo $$ > {pid_new} && /bin/mv {pid_new} {pid}\n\
                 while [ -e {hold} ]; do /bin/sleep 0.05; done\n\
                 exec /bin/cat\n",
                child_new = at("CHILD.new"),
                child = at("CHILD"),
                pid_new = at("PID.new"),
                pid = at("PID"),
                hold = at("HOLD"),
                runs = at("RUNS"),
            ),
        );
        Held {
            folder,
            script: script_path,
        }
    }

    /// Waits up to a minute for the filter to start, while making the worktree hasn't `ended`. Its process ID, and its
    /// `sleep`'s.
    fn started(&self, mut ended: impl FnMut() -> bool) -> (i32, i32) {
        let deadline = Instant::now() + Duration::from_secs(60);
        while !self.folder.join("PID").exists() {
            assert!(
                !ended(),
                "making the worktree ended before the filter started"
            );
            assert!(Instant::now() < deadline, "the filter didn't start");
            std::thread::sleep(Duration::from_millis(20));
        }
        let read = |name: &str| {
            std::fs::read_to_string(self.folder.join(name))
                .unwrap()
                .trim()
                .parse()
                .unwrap()
        };
        (read("PID"), read("CHILD"))
    }

    /// The lines of `RUNS`: which of its filter's commands ran, in order.
    fn runs(&self) -> Vec<String> {
        std::fs::read_to_string(self.folder.join("RUNS"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

/// Makes a worktree for `ask` with `worktrees`, held up by the filter `held`, and stops it once the filter has started.
/// How making ended, the filter's process ID and its `sleep`'s.
fn make_and_stop(
    worktrees: &Worktrees,
    ask: &Request,
    agreed: &[Filter],
    held: &Held,
) -> (Made, i32, i32) {
    let stop = Stop::new();
    std::thread::scope(|scope| {
        let making = scope.spawn(|| worktrees.make(ask, agreed, &stop));
        let (filter, background) = held.started(|| making.is_finished());
        stop.stop();
        (making.join().unwrap(), filter, background)
    })
}

/// Waits up to 20 seconds for the process `pid` to end and be gone.
fn wait_until_ended(pid: i32) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        // SAFETY: signal 0 only asks whether the process is there, and sends nothing.
        let there = unsafe { libc::kill(pid, 0) };
        if there == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
            return;
        }
        assert!(Instant::now() < deadline, "process {pid} is still there");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Fails unless the process `pid` has ended and is gone.
fn assert_ended(pid: i32) {
    // SAFETY: signal 0 only asks whether the process is there, and sends nothing.
    let there = unsafe { libc::kill(pid, 0) };
    let error = std::io::Error::last_os_error().raw_os_error();
    assert!(
        there == -1 && error == Some(libc::ESRCH),
        "process {pid} is still there"
    );
}

/// Criterion 4: a filter that fails while the worktree is made leaves no new folder and no new branch, and Retry makes
/// it once the filter works.
#[test]
fn a_failure_while_the_worktree_is_made_leaves_nothing_new() {
    let mac = Mac::new("worktree-failure");
    let smudge = mac.folder("filter").join("smudge.sh");
    script(&smudge, "#!/bin/sh\necho 'the filter failed' >&2\nexit 3\n");
    let (repository, agreed) = mac.filtered("factory-app", &smudge);
    let worktrees = mac.worktrees();
    let ask = request("task-1", &repository, "feature", "main");
    let before = snapshot(&repository);
    let listed = mac.branches_and_worktrees(&repository);

    let made = worktrees.make(&ask, &agreed, &Stop::new());

    assert!(matches!(made, Made::Failed(_)), "{made:?}");
    assert_eq!(mac.in_worktrees_folder(), [MARKER_FILE]);
    assert_eq!(mac.branches_and_worktrees(&repository), listed);
    assert_eq!(snapshot(&repository), before);
    assert_eq!(worktrees.find("task-1"), None);

    script(&smudge, "#!/bin/sh\nexec /bin/cat\n");
    let worktree = ready(worktrees.make(&ask, &agreed, &Stop::new()));
    assert_eq!(
        std::fs::read(worktree.folder.join("filtered.txt")).unwrap(),
        b"filtered\n"
    );
}

/// Criterion 4: a Stop while the worktree is made ends every process that E6 Code started, also one in the
/// background, and leaves no new folder and no new branch.
#[test]
fn a_stop_while_the_worktree_is_made_ends_its_processes_and_leaves_nothing_new() {
    let mac = Mac::new("worktree-stop");
    let held = Held::new(mac.folder("filter"));
    let (repository, agreed) = mac.filtered("factory-app", &held.script);
    let worktrees = mac.worktrees();
    let ask = request("task-1", &repository, "feature", "main");
    let before = snapshot(&repository);
    let listed = mac.branches_and_worktrees(&repository);

    let (made, filter, background) = make_and_stop(&worktrees, &ask, &agreed, &held);

    assert_eq!(made, Made::Stopped);
    assert_ended(filter);
    assert_ended(background);
    assert_eq!(mac.in_worktrees_folder(), [MARKER_FILE]);
    assert_eq!(mac.branches_and_worktrees(&repository), listed);
    assert_eq!(snapshot(&repository), before);
    assert_eq!(worktrees.find("task-1"), None);
}

/// Criterion 4: quitting while the worktree is made does what a Stop does, before quitting returns.
#[test]
fn quitting_while_the_worktree_is_made_ends_its_processes_and_leaves_nothing_new() {
    let mac = Mac::new("worktree-quit");
    let held = Held::new(mac.folder("filter"));
    let (repository, agreed) = mac.filtered("factory-app", &held.script);
    let worktrees = mac.worktrees();
    let ask = request("task-1", &repository, "feature", "main");
    let before = snapshot(&repository);
    let listed = mac.branches_and_worktrees(&repository);

    let made = std::thread::scope(|scope| {
        let making = scope.spawn(|| worktrees.make(&ask, &agreed, &Stop::new()));
        let (filter, background) = held.started(|| making.is_finished());
        worktrees.quit();

        assert_ended(filter);
        assert_ended(background);
        assert_eq!(mac.in_worktrees_folder(), [MARKER_FILE]);
        assert_eq!(mac.branches_and_worktrees(&repository), listed);
        assert_eq!(snapshot(&repository), before);
        making.join().unwrap()
    });

    assert_eq!(made, Made::Stopped);
    assert_eq!(worktrees.find("task-1"), None);
}

/// Criterion 6: hooks and a file watcher that leave a mark when git runs them. One repository has hooks in its hooks
/// folder and in its settings, and a file watcher; another has its hooks in a folder that its settings name; the user's
/// settings have a hook too. A Stop, which cleans up what was made, and a worktree made in full leave no mark. Then
/// plain git, making a worktree the same way, leaves each mark.
#[test]
fn making_a_worktree_runs_no_hook_and_no_file_watcher() {
    let mac = Mac::new("worktree-no-mark");
    let marks = mac.folder("marks");
    let mark = |name: &str| format!("echo x >> '{}'", marks.join(name).display());
    let events = ["post-checkout", "reference-transaction"];
    let in_settings = |folder: &Path, file: Option<&Path>, name: &str| {
        let mut config = vec!["config".to_owned()];
        if let Some(file) = file {
            config.extend(["--file".to_owned(), file.display().to_string()]);
        }
        let set = |key: &str, value: &str| {
            let mut args = config.clone();
            args.extend(["--add".to_owned(), key.to_owned(), value.to_owned()]);
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            mac.run_git(folder, &args);
        };
        set(&format!("hook.{name}.command"), &mark(name));
        for event in events {
            set(&format!("hook.{name}.event"), event);
        }
    };
    let held = Held::new(mac.folder("filter-in-folder"));
    let (in_folder, in_folder_agreed) = mac.filtered("in-folder", &held.script);
    for event in events {
        script(
            &in_folder.join(".git/hooks").join(event),
            &format!("#!/bin/sh\n{}\n", mark(&format!("hooks-folder-{event}"))),
        );
    }
    in_settings(&in_folder, None, "repository-settings");
    let watcher = mac.folder("watcher").join("fsmonitor.sh");
    script(&watcher, &format!("#!/bin/sh\n{}\n", mark("file-watcher")));
    mac.run_git(
        &in_folder,
        &["config", "core.fsmonitor", watcher.to_str().unwrap()],
    );

    let held_by_path = Held::new(mac.folder("filter-by-path"));
    let (by_path, by_path_agreed) = mac.filtered("by-path", &held_by_path.script);
    let hooks = mac.folder("hooks");
    for event in events {
        script(
            &hooks.join(event),
            &format!("#!/bin/sh\n{}\n", mark(&format!("hooks-path-{event}"))),
        );
    }
    mac.run_git(
        &by_path,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );

    // Last, as git would run the user's hook for the commits above.
    in_settings(
        &mac.home,
        Some(&mac.home.join(".gitconfig")),
        "home-settings",
    );

    let worktrees = mac.worktrees();
    let cases = [
        (
            &in_folder,
            &in_folder_agreed,
            &held,
            &[
                "file-watcher",
                "home-settings",
                "hooks-folder-post-checkout",
                "hooks-folder-reference-transaction",
                "repository-settings",
            ][..],
        ),
        (
            &by_path,
            &by_path_agreed,
            &held_by_path,
            &[
                "home-settings",
                "hooks-path-post-checkout",
                "hooks-path-reference-transaction",
            ][..],
        ),
    ];
    for (repository, agreed, held, marked) in cases {
        let name = repository.file_name().unwrap().to_str().unwrap();
        let ask = request(&format!("task-{name}"), repository, "feature", "main");
        let (made, _, _) = make_and_stop(&worktrees, &ask, agreed, held);
        assert_eq!(made, Made::Stopped);
        std::fs::remove_file(held.folder.join("HOLD")).unwrap();
        ready(worktrees.make(&ask, agreed, &Stop::new()));
        assert_eq!(
            files(&marks),
            BTreeMap::new(),
            "making a worktree of {} left a mark",
            repository.display()
        );

        let plain = mac.root.path().join(format!("plain-{name}"));
        mac.run_git(
            repository,
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "plain",
                plain.to_str().unwrap(),
                "main",
            ],
        );
        let left: Vec<PathBuf> = files(&marks).into_keys().collect();
        let marked: Vec<PathBuf> = marked.iter().map(PathBuf::from).collect();
        assert_eq!(left, marked, "plain git leaves each mark");
        for path in left {
            std::fs::remove_file(marks.join(path)).unwrap();
        }
    }
}

/// Criterion 5: two worktrees made at the same time in one repository both succeed, in several rounds.
#[test]
fn two_worktrees_made_at_the_same_time_in_one_repository_both_succeed() {
    let mac = Mac::new("worktree-two-at-once");
    let repository = mac.repository("factory-app");
    let base = mac.run_git(&repository, &["rev-parse", "release"]);
    let worktrees = mac.worktrees();

    for round in 0..50 {
        let together = std::sync::Barrier::new(2);
        let made: Vec<Made> = std::thread::scope(|scope| {
            let makings: Vec<_> = ["a", "b"]
                .into_iter()
                .map(|side| {
                    let ask = request(
                        &format!("task-{round}-{side}"),
                        &repository,
                        &format!("round-{round}-{side}"),
                        "release",
                    );
                    let (together, worktrees) = (&together, &worktrees);
                    scope.spawn(move || {
                        together.wait();
                        worktrees.make(&ask, &[], &Stop::new())
                    })
                })
                .collect();
            makings
                .into_iter()
                .map(|making| making.join().unwrap())
                .collect()
        });

        for made in made {
            let worktree = ready(made);
            assert_eq!(mac.run_git(&worktree.folder, &["rev-parse", "HEAD"]), base);
            let mut found = files(&worktree.folder);
            found.remove(Path::new(".git"));
            assert_eq!(found, first_commit(), "round {round}");
        }
    }
}

/// Lets the filter of a `Held` go on once dropped, also when a test fails, so that the make it holds up ends.
struct LetGo<'a>(&'a Held);

impl Drop for LetGo<'_> {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.0.folder.join("HOLD"));
    }
}

/// Criterion 5 and decision 0013: git reads the shared worktree data of a repository without a lock of its own, so a
/// make waits while another make in the same repository changes that data. A Stop while it waits ends it, and it leaves
/// nothing new.
#[test]
fn a_stop_while_waiting_for_another_make_in_the_repository_leaves_nothing_new() {
    let mac = Mac::new("worktree-wait-stop");
    let held = Held::new(mac.folder("filter"));
    let (repository, agreed) = mac.filtered("factory-app", &held.script);
    let worktrees = mac.worktrees();
    let held_up = request("task-1", &repository, "feature", "main");
    // No file of this base goes through the filter, so nothing holds this make up but the other one.
    let waiting = request("task-2", &repository, "other", "release");
    let stop = Stop::new();

    let first = std::thread::scope(|scope| {
        let let_go = LetGo(&held);
        let first = scope.spawn(|| worktrees.make(&held_up, &agreed, &Stop::new()));
        held.started(|| first.is_finished());
        let listed = mac.branches_and_worktrees(&repository);
        let names = mac.in_worktrees_folder();

        let second = scope.spawn(|| worktrees.make(&waiting, &agreed, &stop));
        let waited = Instant::now() + Duration::from_secs(1);
        while Instant::now() < waited {
            assert!(
                !second.is_finished(),
                "the second make ended without waiting for the first"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(
            mac.branches_and_worktrees(&repository),
            listed,
            "the second make changed the repository while it waited"
        );
        stop.stop();

        assert_eq!(second.join().unwrap(), Made::Stopped);
        assert_eq!(
            mac.branches_and_worktrees(&repository),
            listed,
            "the second make left no branch and no worktree"
        );
        assert_eq!(
            mac.in_worktrees_folder(),
            names,
            "the second make left no folder"
        );
        assert_eq!(worktrees.find("task-2"), None);
        drop(let_go);
        first.join().unwrap()
    });

    ready(first);
}

/// Criterion 17: a worktree folder deleted by hand is reported as missing, and isn't made again, also in a later run of
/// the app. Until then the task gets its worktree back, made once.
#[test]
fn a_worktree_folder_deleted_by_hand_is_missing_and_is_not_made_again() {
    let mac = Mac::new("worktree-missing");
    let repository = mac.repository("factory-app");
    let worktrees = mac.worktrees();
    let ask = request("task-1", &repository, "feature", "main");
    let worktree = ready(worktrees.make(&ask, &[], &Stop::new()));
    let found = |present| {
        Some(Found {
            worktree: worktree.clone(),
            present,
        })
    };

    assert_eq!(
        worktrees.make(&ask, &[], &Stop::new()),
        Made::Ready(worktree.clone())
    );
    assert_eq!(worktrees.find("task-1"), found(true));
    // One run of the app holds the data folder at a time.
    drop(worktrees);
    let later = mac.worktrees();
    assert_eq!(
        later.make(&ask, &[], &Stop::new()),
        Made::Ready(worktree.clone())
    );

    std::fs::remove_dir_all(&worktree.folder).unwrap();

    let missing = |app: &Worktrees| {
        assert_eq!(app.find("task-1"), found(false));
        assert_eq!(
            app.make(&ask, &[], &Stop::new()),
            Made::Missing(worktree.clone())
        );
        assert!(!worktree.folder.exists(), "the folder is made again");
    };
    // The run that saw the folder, then a later one.
    missing(&later);
    drop(later);
    let last = mac.worktrees();
    missing(&last);
    assert_eq!(last.find("task-2"), None);
}

/// Criterion 22: with the user's settings asking git to fill submodules, the submodule's folder stays empty and nothing
/// is fetched. Then git, asked to, fills it.
#[test]
fn submodule_folders_stay_empty_and_nothing_is_fetched() {
    let mac = Mac::new("worktree-submodule");
    let library = mac.repository("library");
    let repository = mac.repository("factory-app");
    mac.run_git(
        &repository,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            library.to_str().unwrap(),
            "lib",
        ],
    );
    mac.run_git(&repository, &["commit", "--quiet", "-m", "Library"]);
    mac.settings("[submodule]\n\trecurse = true\n[protocol \"file\"]\n\tallow = always\n");
    let git_data = |name: &str| snapshot(&repository.join(".git").join(name));
    let (objects, modules) = (git_data("objects"), git_data("modules"));

    let worktree = ready(mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    ));

    let lib = worktree.folder.join("lib");
    assert!(lib.is_dir(), "the submodule's folder is there");
    assert_eq!(snapshot(&lib), BTreeMap::new(), "and empty");
    assert_eq!(git_data("objects"), objects, "nothing is fetched");
    assert_eq!(git_data("modules"), modules, "no submodule is cloned");
    let worktree_data = mac.run_git(&worktree.folder, &["rev-parse", "--absolute-git-dir"]);
    assert!(!Path::new(&worktree_data).join("modules").exists());

    mac.run_git(
        &worktree.folder,
        &["submodule", "update", "--init", "--quiet"],
    );
    assert!(lib.join("README.md").is_file(), "git can fill the folder");
}

/// Criterion 24: only the user can open the worktrees folder, which E6 Code marks as its own. Branch names with slashes,
/// and repository names with a space or a leading dot, give folders directly in it, named by E6 Code with no space and
/// no leading dot. Git allows no branch name with a leading dot.
#[test]
fn the_worktrees_folder_is_the_users_alone_and_e6_code_names_each_folder_in_it() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    let mac = Mac::new("worktree-names");
    let worktrees = mac.worktrees();
    assert_eq!(worktrees.folder(), mac.worktrees_folder());
    let mut names = Vec::new();
    for (repository, branch) in [
        ("factory-app", "feature/login"),
        ("factory-app", "a/b/c"),
        ("factory-app", "feature-login"),
        ("my repo", "plain"),
        (".dotfiles", "feature/login"),
    ] {
        let top = mac.folder(repository);
        if !top.join(".git").exists() {
            mac.repository(repository);
        }
        let task = format!("task-{}", names.len());
        let worktree =
            ready(worktrees.make(&request(&task, &top, branch, "main"), &[], &Stop::new()));
        assert_eq!(
            worktree.folder.parent(),
            Some(mac.worktrees_folder().as_path())
        );
        let name = worktree
            .folder
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        assert!(
            name.chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)),
            "{name:?} holds a character E6 Code doesn't use"
        );
        assert!(!name.starts_with('.'), "{name:?} starts with a dot");
        assert_ne!(name, branch);
        names.push(name);
    }
    let mut distinct = names.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), names.len(), "{names:?}");

    let folder = std::fs::symlink_metadata(mac.worktrees_folder()).unwrap();
    assert!(folder.is_dir());
    assert_eq!(folder.permissions().mode() & 0o777, 0o700);
    assert_eq!(folder.uid(), std::fs::metadata(&mac.home).unwrap().uid());
    assert!(mac.worktrees_folder().join(MARKER_FILE).is_file());

    let top = mac.folder("factory-app");
    assert_eq!(
        worktrees.make(
            &request("task-dot", &top, ".hidden", "main"),
            &[],
            &Stop::new()
        ),
        Made::Refused(Refusal::NameNotAllowed)
    );

    let home = mac.home.clone();
    let development = Worktrees::new(&mac.home, true, &mac.folder("data-dev"), move || {
        Git::find(&Search::this_mac(), Some(home.clone()))
    });
    assert_eq!(development.folder(), mac.home.join(DEV_WORKTREES_FOLDER));
    let worktree =
        ready(development.make(&request("task-dev", &top, "dev", "main"), &[], &Stop::new()));
    assert_eq!(worktree.folder.parent(), Some(development.folder()));
}

/// A filter script at `path` that adds a line to the file `mark` each time it runs, and passes the file through.
fn marking_filter(path: &Path, mark: &Path) {
    script(
        path,
        &format!("#!/bin/sh\necho x >> '{}'\nexec /bin/cat\n", mark.display()),
    );
}

/// How many times the filter that adds to `mark` ran.
fn runs(mark: &Path) -> usize {
    std::fs::read_to_string(mark).map_or(0, |text| text.lines().count())
}

/// Criterion 23: a filter that the repository's own settings define runs only with a yes for its command's text, and
/// the caller gets each such filter's name and command. A changed command asks again, also in a worktree that exists,
/// where the check runs nothing.
#[test]
fn a_filter_of_the_repository_runs_only_with_a_yes_for_its_command() {
    let mac = Mac::new("worktree-filter-yes");
    let filters = mac.folder("filters");
    let mark = mac.root.path().join("mark");
    marking_filter(&filters.join("smudge.sh"), &mark);
    let (repository, agreed) = mac.filtered("factory-app", &filters.join("smudge.sh"));
    let worktrees = mac.worktrees();
    let ask = request("task-1", &repository, "feature", "main");

    let before = snapshot(mac.root.path());
    assert_eq!(
        worktrees.make(&ask, &[], &Stop::new()),
        Made::NeedsYes(agreed.clone())
    );
    assert_eq!(
        worktrees.make(&ask, &agreed[..1], &Stop::new()),
        Made::NeedsYes(agreed[1..].to_vec())
    );
    assert_eq!(snapshot(mac.root.path()), before, "nothing changes");
    assert_eq!(runs(&mark), 0);

    let worktree = ready(worktrees.make(&ask, &agreed, &Stop::new()));
    assert_eq!(runs(&mark), 1, "with the yes, the filter runs");
    assert_eq!(
        worktrees.check_filters(&worktree.folder, &agreed),
        Checked::Agreed
    );

    let changed = filters.join("changed.sh");
    marking_filter(&changed, &mark);
    mac.run_git(
        &repository,
        &["config", "filter.slow.smudge", changed.to_str().unwrap()],
    );
    let asked = vec![filter("slow", FilterKey::Smudge, changed.to_str().unwrap())];
    let in_worktree = snapshot(&worktree.folder);
    assert_eq!(
        worktrees.check_filters(&worktree.folder, &agreed),
        Checked::NeedsYes(asked.clone())
    );
    assert_eq!(snapshot(&worktree.folder), in_worktree);
    let other = request("task-2", &repository, "other", "main");
    assert_eq!(
        worktrees.make(&other, &agreed, &Stop::new()),
        Made::NeedsYes(asked.clone())
    );
    assert_eq!(runs(&mark), 1, "a changed command runs only after a yes");

    let both = [agreed[..1].to_vec(), asked].concat();
    assert_eq!(
        worktrees.check_filters(&worktree.folder, &both),
        Checked::Agreed
    );
    ready(worktrees.make(&other, &both, &Stop::new()));
    assert_eq!(runs(&mark), 2);
}

/// Criterion 23: the yes covers the command's text, not the file it runs, which can change with the base.
#[test]
fn the_yes_holds_when_the_file_a_command_runs_changes() {
    let mac = Mac::new("worktree-filter-file");
    let filters = mac.folder("filters");
    let mark = mac.root.path().join("mark");
    marking_filter(&filters.join("smudge.sh"), &mark);
    let (repository, agreed) = mac.filtered("factory-app", &filters.join("smudge.sh"));
    let worktrees = mac.worktrees();
    ready(worktrees.make(
        &request("task-1", &repository, "feature", "main"),
        &agreed,
        &Stop::new(),
    ));

    let other_mark = mac.root.path().join("other-mark");
    marking_filter(&filters.join("smudge.sh"), &other_mark);
    ready(worktrees.make(
        &request("task-2", &repository, "other", "main"),
        &agreed,
        &Stop::new(),
    ));
    assert_eq!((runs(&mark), runs(&other_mark)), (1, 1));
}

/// Criterion 23: filters that the user's own settings define run as in the user's own checkout, with no question.
#[test]
fn a_filter_of_the_users_settings_runs_without_a_question() {
    let mac = Mac::new("worktree-filter-user");
    let mark = mac.root.path().join("mark");
    let smudge = mac.folder("filters").join("smudge.sh");
    marking_filter(&smudge, &mark);
    mac.settings(&format!(
        "[filter \"user\"]\n\tclean = /bin/cat\n\tsmudge = {}\n\trequired = true\n",
        smudge.display()
    ));
    let repository = mac.repository("factory-app");
    write(
        &repository.join(".gitattributes"),
        b"filtered.txt filter=user\n",
    );
    write(&repository.join("filtered.txt"), b"filtered\n");
    mac.run_git(&repository, &["add", "--all"]);
    mac.run_git(&repository, &["commit", "--quiet", "-m", "Filtered"]);
    let before = runs(&mark);

    let worktree = ready(mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    ));

    assert_eq!(runs(&mark), before + 1, "the user's filter ran");
    assert_eq!(
        mac.worktrees().check_filters(&worktree.folder, &[]),
        Checked::Agreed
    );
}

/// Criterion 23: a filter in a file that the repository's settings include is the repository's own, and needs a yes.
#[test]
fn a_filter_in_a_file_the_repository_includes_needs_a_yes() {
    let mac = Mac::new("worktree-filter-include");
    let mark = mac.root.path().join("mark");
    let smudge = mac.folder("filters").join("smudge.sh");
    marking_filter(&smudge, &mark);
    let repository = mac.repository("factory-app");
    write(
        &repository.join(".gitattributes"),
        b"filtered.txt filter=kept\n",
    );
    write(&repository.join("filtered.txt"), b"filtered\n");
    mac.run_git(&repository, &["add", "--all"]);
    mac.run_git(&repository, &["commit", "--quiet", "-m", "Filtered"]);
    let included = mac.root.path().join("included.gitconfig");
    write(
        &included,
        format!("[filter \"kept\"]\n\tsmudge = {}\n", smudge.display()).as_bytes(),
    );
    mac.run_git(
        &repository,
        &["config", "include.path", included.to_str().unwrap()],
    );

    assert_eq!(
        mac.worktrees().make(
            &request("task-1", &repository, "feature", "main"),
            &[],
            &Stop::new(),
        ),
        Made::NeedsYes(vec![filter(
            "kept",
            FilterKey::Smudge,
            smudge.to_str().unwrap()
        )])
    );
    assert_eq!(runs(&mark), 0);
}

/// A Mac with the repository `factory-app` as `Mac::repository` makes it, and a third commit on `main` whose
/// `filtered.txt` goes through the filter `own`. The repository's own settings give `own` a smudge whose program isn't
/// found. The repository, and that smudge.
fn own_filter_missing(label: &str) -> (Mac, PathBuf, Filter) {
    let mac = Mac::new(label);
    let repository = mac.repository("factory-app");
    write(
        &repository.join(".gitattributes"),
        b"filtered.txt filter=own\n",
    );
    write(&repository.join("filtered.txt"), b"filtered\n");
    mac.run_git(&repository, &["add", "--all"]);
    mac.run_git(&repository, &["commit", "--quiet", "-m", "Filtered"]);
    let command = format!("{NO_SUCH_PROGRAM} %f");
    mac.run_git(&repository, &["config", "filter.own.smudge", &command]);
    (mac, repository, filter("own", FilterKey::Smudge, &command))
}

/// The refusal for the smudge `own`, whose program isn't found.
fn own_program_missing(own: &Filter) -> Made {
    Made::ProgramMissing(vec![MissingProgram {
        filter: own.clone(),
        program: NO_SUCH_PROGRAM.to_owned(),
    }])
}

/// Decision 0013: a program of the repository's own filter that isn't found is refused before the question, as no
/// yes could let the filter run.
#[test]
fn a_filter_of_the_repository_whose_program_is_not_found_is_refused_without_a_question() {
    let (mac, repository, own) = own_filter_missing("worktree-filter-own-missing");
    assert_nothing_made(
        &mac,
        &mac.worktrees(),
        &request("task-1", &repository, "feature", "main"),
        own_program_missing(&own),
    );
}

/// Decision 0013: a yes for the repository's own filter doesn't let it through when its program isn't found. Git
/// would fail, or leave the file without its filter.
#[test]
fn a_yes_does_not_let_through_a_filter_of_the_repository_whose_program_is_not_found() {
    let (mac, repository, own) = own_filter_missing("worktree-filter-own-agreed");
    let worktrees = mac.worktrees();
    let before = snapshot(mac.root.path());

    let made = worktrees.make(
        &request("task-1", &repository, "feature", "main"),
        std::slice::from_ref(&own),
        &Stop::new(),
    );

    assert_eq!(made, own_program_missing(&own));
    assert_eq!(snapshot(mac.root.path()), before, "nothing changes");
}

/// A program name that no Mac has.
const NO_SUCH_PROGRAM: &str = "e6-code-test-no-such-program";

/// A Mac whose user settings define the filter `user` with the lines `lines`, and its repository `factory-app` as
/// `Mac::repository` makes it, with a third commit on `main` whose `filtered.txt` goes through that filter. The
/// settings are written after the commit, so the setup runs none of the filter's commands.
fn user_filtered(label: &str, lines: &str) -> (Mac, PathBuf) {
    let mac = Mac::new(label);
    let repository = mac.repository("factory-app");
    write(
        &repository.join(".gitattributes"),
        b"filtered.txt filter=user\n",
    );
    write(&repository.join("filtered.txt"), b"filtered\n");
    mac.run_git(&repository, &["add", "--all"]);
    mac.run_git(&repository, &["commit", "--quiet", "-m", "Filtered"]);
    mac.settings(&format!("[filter \"user\"]\n{lines}"));
    (mac, repository)
}

/// Decision 0013: a filter whose smudge's program git can't find on the fixed `PATH`, and which is required or not as
/// `required` says, is refused before anything changes, and its program named.
fn assert_missing_smudge_refused(required: bool) {
    let command = format!("{NO_SUCH_PROGRAM} %f");
    let (mac, repository) = user_filtered(
        &format!("worktree-filter-missing-{required}"),
        &format!("\tclean = /bin/cat\n\tsmudge = {command}\n\trequired = {required}\n"),
    );
    assert_nothing_made(
        &mac,
        &mac.worktrees(),
        &request("task-1", &repository, "feature", "main"),
        Made::ProgramMissing(vec![MissingProgram {
            filter: filter("user", FilterKey::Smudge, &command),
            program: NO_SUCH_PROGRAM.to_owned(),
        }]),
    );
}

/// Git would fail.
#[test]
fn a_required_filter_whose_program_is_not_found_is_refused_and_named() {
    assert_missing_smudge_refused(true);
}

/// Git would leave the file without its filter.
#[test]
fn a_filter_not_required_whose_program_is_not_found_is_refused_and_named() {
    assert_missing_smudge_refused(false);
}

/// Decision 0013: git runs a filter's process in place of its smudge, and doesn't fall back to the smudge when the
/// process can't start. So a missing process program is refused, though the smudge's program is there.
#[test]
fn a_filter_whose_process_program_is_not_found_is_refused() {
    let (mac, repository) = user_filtered(
        "worktree-filter-process",
        &format!("\tclean = /bin/cat\n\tsmudge = tr a-z A-Z\n\tprocess = {NO_SUCH_PROGRAM}\n"),
    );
    assert_nothing_made(
        &mac,
        &mac.worktrees(),
        &request("task-1", &repository, "feature", "main"),
        Made::ProgramMissing(vec![MissingProgram {
            filter: filter("user", FilterKey::Process, NO_SUCH_PROGRAM),
            program: NO_SUCH_PROGRAM.to_owned(),
        }]),
    );
}

/// The bytes of `filtered.txt` in a worktree of `repository` that `mac` makes, which must be ready.
fn filtered_in_worktree(mac: &Mac, repository: &Path) -> Vec<u8> {
    let worktree = ready(mac.worktrees().make(
        &request("task-1", repository, "feature", "main"),
        &[],
        &Stop::new(),
    ));
    std::fs::read(worktree.folder.join("filtered.txt")).unwrap()
}

/// The control for the two tests above: a filter's program named with no folder is found where git looks for it,
/// and runs.
#[test]
fn a_filter_whose_program_git_finds_by_name_runs() {
    let (mac, repository) = user_filtered(
        "worktree-filter-found",
        "\tclean = cat\n\tsmudge = tr a-z A-Z\n\trequired = true\n",
    );
    assert_eq!(filtered_in_worktree(&mac, &repository), b"FILTERED\n");
}

/// Decision 0013: only the filters that the base's files use are looked up. The one used, with only a smudge, runs.
#[test]
fn a_filter_that_no_file_of_the_base_uses_is_not_looked_up() {
    let (mac, repository) = user_filtered(
        "worktree-filter-unused",
        &format!(
            "\tsmudge = tr a-z A-Z\n[filter \"unused\"]\n\tsmudge = {NO_SUCH_PROGRAM} %f\n\trequired = true\n"
        ),
    );
    assert_eq!(filtered_in_worktree(&mac, &repository), b"FILTERED\n");
}

/// Decision 0013: the files that use a filter are read from the base, not from the branch that is checked out. On
/// `main`, `README.md` goes through a filter whose program isn't found. The base `release` has no `.gitattributes`.
#[test]
fn a_filter_that_only_the_checked_out_branch_uses_is_not_looked_up() {
    let mac = Mac::new("worktree-filter-checked-out");
    let repository = mac.repository("factory-app");
    write(
        &repository.join(".gitattributes"),
        b"README.md filter=user\n",
    );
    mac.run_git(&repository, &["add", "--all"]);
    mac.run_git(&repository, &["commit", "--quiet", "-m", "Filtered"]);
    mac.settings(&format!(
        "[filter \"user\"]\n\tclean = /bin/cat\n\tsmudge = {NO_SUCH_PROGRAM} %f\n\trequired = true\n"
    ));

    let worktree = ready(mac.worktrees().make(
        &request("task-1", &repository, "feature", "release"),
        &[],
        &Stop::new(),
    ));

    assert_eq!(
        std::fs::read(worktree.folder.join("README.md")).unwrap(),
        b"# A repository\n"
    );
}

/// Decision 0013: the files of the base, and its own attributes, are looked up though another branch is checked out.
/// Only the base `filtered` has `only-here.txt`, which goes through a filter whose program isn't found.
#[test]
fn a_filter_that_only_the_base_uses_is_looked_up() {
    let mac = Mac::new("worktree-filter-base-only");
    let repository = mac.repository("factory-app");
    mac.run_git(&repository, &["switch", "--quiet", "--create", "filtered"]);
    write(
        &repository.join(".gitattributes"),
        b"only-here.txt filter=user\n",
    );
    write(&repository.join("only-here.txt"), b"only here\n");
    mac.run_git(&repository, &["add", "--all"]);
    mac.run_git(&repository, &["commit", "--quiet", "-m", "Filtered"]);
    mac.run_git(&repository, &["switch", "--quiet", "main"]);
    let command = format!("{NO_SUCH_PROGRAM} %f");
    mac.settings(&format!(
        "[filter \"user\"]\n\tclean = /bin/cat\n\tsmudge = {command}\n"
    ));

    assert_nothing_made(
        &mac,
        &mac.worktrees(),
        &request("task-1", &repository, "feature", "filtered"),
        Made::ProgramMissing(vec![MissingProgram {
            filter: filter("user", FilterKey::Smudge, &command),
            program: NO_SUCH_PROGRAM.to_owned(),
        }]),
    );
}

/// Decision 0013: a filter's program given from the home folder, with `~/`, is found there, and runs.
#[test]
fn a_filters_program_in_the_home_folder_is_found_and_runs() {
    let (mac, repository) = user_filtered(
        "worktree-filter-home",
        "\tclean = /bin/cat\n\tsmudge = ~/bin/upper.sh\n\trequired = true\n",
    );
    script(
        &mac.home.join("bin").join("upper.sh"),
        "#!/bin/sh\nexec tr a-z A-Z\n",
    );
    assert_eq!(filtered_in_worktree(&mac, &repository), b"FILTERED\n");
}

/// Decision 0013: a filter that the check lets through, because its program is found, and that then fails, fails the
/// make, though it isn't required: E6 Code makes it required. The failed make leaves no worktree and no branch.
#[test]
fn a_filter_not_required_that_fails_after_the_check_fails_the_make_and_leaves_nothing_new() {
    let (mac, repository) = user_filtered(
        "worktree-filter-pinned",
        &format!("\tclean = /bin/cat\n\tsmudge = sh -c {NO_SUCH_PROGRAM}\n"),
    );
    let worktrees = mac.worktrees();
    let before = snapshot(&repository);
    let listed = mac.branches_and_worktrees(&repository);

    let made = worktrees.make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );

    assert!(matches!(made, Made::Failed(_)), "{made:?}");
    assert_eq!(mac.in_worktrees_folder(), [MARKER_FILE]);
    assert_eq!(mac.branches_and_worktrees(&repository), listed);
    assert_eq!(snapshot(&repository), before);
    assert_eq!(worktrees.find("task-1"), None);
}

/// Decision 0013: a missing clean program is refused too. Git runs the clean when a file is added, so work committed
/// from the worktree would store the file without its filter.
#[test]
fn a_filter_whose_clean_program_is_not_found_is_refused() {
    let (mac, repository) = user_filtered(
        "worktree-filter-clean",
        &format!("\tclean = {NO_SUCH_PROGRAM}\n\tsmudge = cat\n"),
    );
    assert_nothing_made(
        &mac,
        &mac.worktrees(),
        &request("task-1", &repository, "feature", "main"),
        Made::ProgramMissing(vec![MissingProgram {
            filter: filter("user", FilterKey::Clean, NO_SUCH_PROGRAM),
            program: NO_SUCH_PROGRAM.to_owned(),
        }]),
    );
}

/// Decision 0013: a filter with only a clean isn't made required. Git, when making the worktree, would find no smudge
/// to run, and fail a required filter.
#[test]
fn a_filter_with_only_a_clean_is_not_made_required() {
    let (mac, repository) = user_filtered("worktree-filter-clean-only", "\tclean = tr a-z A-Z\n");
    assert_eq!(filtered_in_worktree(&mac, &repository), b"filtered\n");
}

/// Decision 0013: a process set to nothing turns its driver's clean and smudge off, so their programs aren't looked
/// up, and the driver isn't made required.
#[test]
fn a_filters_empty_process_turns_its_clean_and_smudge_off() {
    let (mac, repository) = user_filtered(
        "worktree-filter-empty-process",
        &format!(
            "\tclean = {NO_SUCH_PROGRAM}\n\tsmudge = {NO_SUCH_PROGRAM} %f\n\tprocess = \"\"\n"
        ),
    );
    assert_eq!(filtered_in_worktree(&mac, &repository), b"filtered\n");
}

/// The variable that starts `a_make_until_killed`, with the folder of the forced-quit test's Mac.
const KILLED_MAC_VAR: &str = "E6_CODE_TEST_WORKTREE_KILLED_MAC";

/// The app's half of the forced-quit test below, in a child process: it makes the worktree that the test's held filter
/// holds up, until the test kills it. It does nothing unless that test started it.
#[test]
fn a_make_until_killed() {
    let Ok(root) = std::env::var(KILLED_MAC_VAR) else {
        return;
    };
    let root = PathBuf::from(root);
    let home = root.join("home");
    let filter_folder = root.join("filter");
    let agreed = [
        filter(
            "slow",
            FilterKey::Clean,
            filter_folder.join("clean.sh").to_str().unwrap(),
        ),
        filter(
            "slow",
            FilterKey::Smudge,
            filter_folder.join("smudge.sh").to_str().unwrap(),
        ),
    ];
    let finder = home.clone();
    let worktrees = Worktrees::new(&home, false, &root.join("data"), move || {
        Git::find(&Search::this_mac(), Some(finder.clone()))
    });
    let made = worktrees.make(
        &request("task-1", &root.join("factory-app"), "feature", "main"),
        &agreed,
        &Stop::new(),
    );
    panic!("making the worktree ended before the test killed the app: {made:?}");
}

/// Criterion 14: the app is killed while a worktree is made, as by a forced quit or a crash. Its processes end. A start
/// for another task with that branch name is refused. A new start for the same task and name cleans up and succeeds,
/// and the cleanup runs no filter.
#[test]
fn after_a_forced_quit_the_same_task_can_make_its_worktree_again() {
    let mac = Mac::new("worktree-forced-quit");
    let held = Held::new(mac.folder("filter"));
    let (repository, mut agreed) = mac.filtered("factory-app", &held.script);
    let clean = held.folder.join("clean.sh");
    script(
        &clean,
        &format!(
            "#!/bin/sh\necho clean >> '{}'\nexec /bin/cat\n",
            held.folder.join("RUNS").display()
        ),
    );
    let clean = clean.to_str().unwrap();
    mac.run_git(&repository, &["config", "filter.slow.clean", clean]);
    agreed[0] = filter("slow", FilterKey::Clean, clean);

    let mut app = Command::new(std::env::current_exe().unwrap())
        .args([
            "a_make_until_killed",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(KILLED_MAC_VAR, mac.home.parent().unwrap())
        .stdout(Stdio::null())
        .spawn()
        .expect("cannot start the child test process");
    let (filter_pid, background) = held.started(|| app.try_wait().unwrap().is_some());
    app.kill().unwrap();
    app.wait().unwrap();
    wait_until_ended(filter_pid);
    wait_until_ended(background);
    assert_eq!(held.runs(), ["smudge"]);
    let stored = std::fs::read(mac.data.join(RECORDS_FILE)).unwrap();
    let stored: serde_json::Value = serde_json::from_slice(&stored).unwrap();
    let left = &stored["data"]["worktrees"][0];
    assert!(
        left["group"].is_i64(),
        "no process group is recorded: {left}"
    );
    assert_eq!(
        left["boot"],
        this_boot(),
        "the record doesn't hold when this Mac started: {left}"
    );

    let worktrees = mac.worktrees();
    let other = request("task-2", &repository, "feature", "main");
    assert_eq!(
        worktrees.make(&other, &agreed, &Stop::new()),
        Made::Refused(Refusal::Taken)
    );

    std::fs::remove_file(held.folder.join("HOLD")).unwrap();
    let worktree = ready(worktrees.make(
        &request("task-1", &repository, "feature", "main"),
        &agreed,
        &Stop::new(),
    ));
    assert_eq!(
        held.runs(),
        ["smudge", "smudge"],
        "the cleanup runs no filter"
    );
    assert_eq!(
        mac.run_git(&worktree.folder, &["rev-parse", "HEAD"]),
        mac.run_git(&repository, &["rev-parse", "main"])
    );
    let name = worktree.folder.file_name().unwrap().to_str().unwrap();
    assert_eq!(mac.in_worktrees_folder(), [MARKER_FILE, name]);
    assert_eq!(
        worktrees.make(&other, &agreed, &Stop::new()),
        Made::Refused(Refusal::Taken)
    );

    // As long as the file was: git takes a file whose length changed as changed, without the clean command.
    write(&worktree.folder.join("filtered.txt"), b"changed!\n");
    mac.run_git(&worktree.folder, &["status", "--porcelain"]);
    assert!(
        held.runs().contains(&"clean".to_owned()),
        "git runs the clean command when it reads a changed file"
    );
}

/// The variable that starts `print_this_boot`.
const BOOT_VAR: &str = "E6_CODE_TEST_WORKTREE_BOOT";

/// Prints when this Mac started, for `this_boot`, in a process of its own: the functions that read the login records
/// share one place in them across a process, and the app in the other tests reads them too. It does nothing unless
/// `this_boot` started it.
#[test]
fn print_this_boot() {
    if std::env::var_os(BOOT_VAR).is_none() {
        return;
    }
    let mut boot = None;
    // SAFETY: the utmpx functions read the login records one entry at a time, and each entry is read before the next
    // call. Nothing else in this process reads them.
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
    if let Some(boot) = boot {
        println!("\nboot={boot}");
    }
}

/// When this Mac started, in microseconds since 1970, from the last boot record in its login records.
fn this_boot() -> i64 {
    static BOOT: OnceLock<i64> = OnceLock::new();
    *BOOT.get_or_init(|| {
        let printed = Command::new(std::env::current_exe().unwrap())
            .args(["print_this_boot", "--exact", "--nocapture", "--test-threads=1"])
            .env(BOOT_VAR, "1")
            .stdin(Stdio::null())
            .output()
            .expect("cannot start the child test process");
        String::from_utf8_lossy(&printed.stdout)
            .lines()
            .find_map(|line| line.strip_prefix("boot=")?.parse().ok())
            .expect("this Mac's login records have no boot record, so the test can't tell when it started")
    })
}

/// Records, as an earlier run of the app would, that task-1's worktree of `repository`, on the branch `feature` at
/// `main`, was left part way while git ran in the process group `group`, in the boot that started at `boot`.
fn left_part_way(mac: &Mac, repository: &Path, group: i32, boot: Option<i64>) {
    let mut record = serde_json::json!({
        "task": "task-1",
        "repository": repository,
        "branch": "feature",
        "folder": mac.worktrees_folder().join("factory-app-feature"),
        "base": mac.run_git(repository, &["rev-parse", "main"]),
        "state": "making",
        "group": group,
    });
    if let Some(boot) = boot {
        record["boot"] = boot.into();
    }
    let stored =
        serde_json::json!({ "dataVersion": DATA_VERSION, "data": { "worktrees": [record] } });
    std::fs::write(mac.data.join(RECORDS_FILE), stored.to_string()).unwrap();
}

/// A program that sleeps in a process group of its own, as one that git started for a filter could, until it is ended.
struct Sleeping(std::process::Child);

impl Sleeping {
    fn new() -> Sleeping {
        use std::os::unix::process::CommandExt;
        let child = Command::new("/bin/sleep")
            .arg("60")
            .process_group(0)
            .stdin(Stdio::null())
            .spawn()
            .expect("cannot start sleep");
        Sleeping(child)
    }

    /// Its process group, whose number is its own.
    fn group(&self) -> i32 {
        i32::try_from(self.0.id()).unwrap()
    }

    /// Ends it, and waits until it is gone.
    fn end(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Drop for Sleeping {
    fn drop(&mut self) {
        self.end();
    }
}

/// Decision 0013: a process group that this app can't signal isn't one of a git it started, so a new start for a task
/// whose make an earlier run left part way doesn't wait for it.
#[test]
fn a_new_start_does_not_wait_for_a_process_group_it_cannot_signal() {
    let mac = Mac::new("worktree-group-not-ours");
    let repository = mac.repository("factory-app");
    let group = (2..100_000)
        .find(|&group| {
            // SAFETY: signal 0 only asks whether the group is there, and sends nothing.
            let there = unsafe { libc::killpg(group, 0) };
            there == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
        })
        .expect("this Mac has no process group that the test can't signal");
    left_part_way(&mac, &repository, group, None);

    let started = Instant::now();
    ready(mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    ));
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the start waited {:?}",
        started.elapsed()
    );
}

/// Decision 0013: a process group recorded in an earlier boot of the Mac ended with it, even when a process of this
/// boot has its number, so a new start doesn't wait for it.
#[test]
fn a_new_start_does_not_wait_for_a_process_group_of_an_earlier_boot() {
    let boot = this_boot();
    let mac = Mac::new("worktree-earlier-boot");
    let repository = mac.repository("factory-app");
    let mut same_number = Sleeping::new();
    left_part_way(
        &mac,
        &repository,
        same_number.group(),
        Some(boot - 60_000_000),
    );

    let started = Instant::now();
    let made = mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    let waited = started.elapsed();
    same_number.end();
    ready(made);
    assert!(
        waited < Duration::from_secs(5),
        "the start waited {waited:?}"
    );
}

/// Decision 0013: a process group recorded in this boot may still run a program that git started for the earlier run,
/// so a new start waits until it is gone.
#[test]
fn a_new_start_waits_for_a_process_group_of_this_boot() {
    let boot = this_boot();
    let mac = Mac::new("worktree-this-boot");
    let repository = mac.repository("factory-app");
    let mut left = Sleeping::new();
    left_part_way(&mac, &repository, left.group(), Some(boot));

    let worktrees = mac.worktrees();
    let ask = request("task-1", &repository, "feature", "main");
    std::thread::scope(|scope| {
        let making = scope.spawn(|| worktrees.make(&ask, &[], &Stop::new()));
        let waited = Instant::now();
        while waited.elapsed() < Duration::from_secs(1) {
            assert!(!making.is_finished(), "the start didn't wait for the group");
            std::thread::sleep(Duration::from_millis(20));
        }
        left.end();
        ready(making.join().unwrap());
    });
}

/// Decision 0013: while a process group recorded in this boot is still there, a new start waits 10 seconds, then fails
/// and keeps the record, and a start after the group is gone makes the worktree. Unlike the test above, what it checks
/// doesn't depend on how long a make takes on a busy Mac.
#[test]
fn a_new_start_fails_while_a_process_group_of_this_boot_is_still_there() {
    let boot = this_boot();
    let mac = Mac::new("worktree-this-boot-still-there");
    let repository = mac.repository("factory-app");
    let mut left = Sleeping::new();
    left_part_way(&mac, &repository, left.group(), Some(boot));
    let worktrees = mac.worktrees();
    let ask = request("task-1", &repository, "feature", "main");

    let started = Instant::now();
    let made = worktrees.make(&ask, &[], &Stop::new());
    let waited = started.elapsed();

    match &made {
        Made::Failed(message) => assert!(message.contains("is still running"), "{message}"),
        _ => panic!("the start didn't wait for the group: {made:?}"),
    }
    assert!(
        waited >= Duration::from_secs(10),
        "the start waited {waited:?}"
    );
    let stored = std::fs::read(mac.data.join(RECORDS_FILE)).unwrap();
    let stored: serde_json::Value = serde_json::from_slice(&stored).unwrap();
    let kept = &stored["data"]["worktrees"][0];
    assert_eq!(kept["task"], "task-1", "the record is gone: {stored}");
    assert_eq!(kept["state"], "making", "{kept}");
    left.end();
    ready(worktrees.make(&ask, &[], &Stop::new()));
}

/// The ways the repository's own settings can include a file under a condition, for
/// `conditional_settings_in_the_repository`: a name, the condition, and whether it is set in the repository's
/// worktree settings rather than its own.
fn condition_kinds(repository: &Path) -> Vec<(&'static str, String, bool)> {
    let worktrees_data = format!("{}/.git/worktrees/", repository.display());
    vec![
        ("onbranch", "onbranch:feature".to_owned(), false),
        ("gitdir", format!("gitdir:{worktrees_data}"), false),
        (
            "gitdir-i",
            format!("gitdir/i:{}", worktrees_data.to_uppercase()),
            false,
        ),
        (
            "hasconfig",
            "hasconfig:remote.*.url:https://example.invalid/**".to_owned(),
            false,
        ),
        ("worktree", "onbranch:main".to_owned(), true),
    ]
}

/// A Mac with the repository `factory-app` as `Mac::repository` makes it, and a third commit on `main` whose
/// `filtered.txt` goes through the filter `conditional`. The repository's settings include, under the condition of
/// `kind` (see `condition_kinds`), a file that defines a hook `conditional` for `post-checkout` and
/// `reference-transaction` and the filter's `smudge`. Neither is named anywhere else, and each writes a line to its
/// own file in the folder `marks`. The repository and the condition.
fn conditional_settings_in_the_repository(label: &str, kind: &str) -> (Mac, PathBuf, String) {
    let mac = Mac::new(label);
    let marks = mac.folder("marks");
    let smudge = mac.folder("filters").join("smudge.sh");
    marking_filter(&smudge, &marks.join("filter"));
    let repository = mac.repository("factory-app");
    write(
        &repository.join(".gitattributes"),
        b"filtered.txt filter=conditional\n",
    );
    write(&repository.join("filtered.txt"), b"filtered\n");
    mac.run_git(&repository, &["add", "--all"]);
    mac.run_git(&repository, &["commit", "--quiet", "-m", "Filtered"]);
    mac.run_git(
        &repository,
        &[
            "remote",
            "add",
            "origin",
            "https://example.invalid/factory-app",
        ],
    );

    let included = mac.root.path().join("conditional.gitconfig");
    write(
        &included,
        format!(
            "[hook \"conditional\"]\n\
             \tcommand = echo x >> '{hook}'\n\
             \tevent = post-checkout\n\
             \tevent = reference-transaction\n\
             [filter \"conditional\"]\n\
             \tsmudge = {smudge}\n",
            hook = marks.join("hook").display(),
            smudge = smudge.display(),
        )
        .as_bytes(),
    );
    let (_, condition, in_worktree) = condition_kinds(&repository)
        .into_iter()
        .find(|(name, _, _)| *name == kind)
        .unwrap();
    let key = format!("includeIf.{condition}.path");
    let mut args = vec!["config"];
    if in_worktree {
        mac.run_git(
            &repository,
            &["config", "extensions.worktreeConfig", "true"],
        );
        args.push("--worktree");
    }
    args.extend([key.as_str(), included.to_str().unwrap()]);
    mac.run_git(&repository, &args);
    (mac, repository, condition)
}

/// Decision 0013: a hook or filter that the repository's own settings include under a condition may hold only in the
/// new worktree, where the check, which runs in the repository folder, can't see it. Each such condition refuses the
/// make, whatever its kind, before git changes anything, so neither writes its mark. Plain git, for the kinds whose
/// condition holds in a new worktree, runs both.
#[test]
fn a_hook_or_filter_that_the_repository_includes_under_a_condition_never_runs() {
    let mut wrong = Vec::new();
    for kind in ["onbranch", "gitdir", "gitdir-i", "hasconfig", "worktree"] {
        let (mac, repository, _) =
            conditional_settings_in_the_repository(&format!("worktree-conditional-{kind}"), kind);
        let marks = mac.root.path().join("marks");
        let before = snapshot(mac.root.path());
        let made = mac.worktrees().make(
            &request("task-1", &repository, "feature", "main"),
            &[],
            &Stop::new(),
        );
        let left: Vec<PathBuf> = files(&marks).into_keys().collect();
        if !left.is_empty() {
            wrong.push(format!("{kind}: making the worktree left {left:?}"));
        }
        match &made {
            Made::Refused(Refusal::ConditionalSettings(settings))
                if !settings.is_empty()
                    && settings.iter().all(|setting| {
                        setting.key.starts_with("includeif.")
                            && setting.key.ends_with(".path")
                            && setting.value.ends_with("conditional.gitconfig")
                    }) => {}
            _ => wrong.push(format!("{kind}: {made:?}")),
        }
        if matches!(made, Made::Ready(_)) {
            wrong.push(format!("{kind}: the worktree was made"));
        } else if snapshot(mac.root.path()) != before {
            wrong.push(format!("{kind}: refusing changed a file ({made:?})"));
        }

        // Once a make is refused, nothing holds the branch name, and plain git can try the same.
        if kind != "worktree" && !matches!(made, Made::Ready(_)) {
            for path in &left {
                std::fs::remove_file(marks.join(path)).unwrap();
            }
            let plain = mac.root.path().join("plain");
            mac.run_git(
                &repository,
                &[
                    "worktree",
                    "add",
                    "--quiet",
                    "-b",
                    "feature",
                    plain.to_str().unwrap(),
                    "main",
                ],
            );
            let plain_left: Vec<PathBuf> = files(&marks).into_keys().collect();
            assert!(
                plain_left.contains(&PathBuf::from("hook")),
                "{kind}: plain git runs the hook, but left {plain_left:?}"
            );
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Whether a disk folder in the test's folder takes `first` and `second` as one name: `second` is found once only
/// `first` was made there.
fn same_on_disk(mac: &Mac, first: &str, second: &str) -> bool {
    let folder = mac.root.path().join("names");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir(&folder).unwrap();
    write(&folder.join(first), b"");
    let found = folder.join(second).exists();
    std::fs::remove_dir_all(&folder).unwrap();
    found
}

/// Decision 0013 and criterion 3: on a disk that ignores case, with `main` kept only in `packed-refs`, git finds no
/// branch `MAIN`, and making it would write a file that git then reads as `main`, which moves the user's branch.
/// Branch names are compared after case folding and Unicode normalisation, so the make is refused and `main` stays.
#[test]
fn a_branch_name_that_differs_from_a_packed_branch_only_in_case_is_refused() {
    let mac = Mac::new("worktree-refused-case");
    let repository = mac.repository("factory-app");
    mac.run_git(&repository, &["pack-refs", "--all"]);
    assert!(
        !repository.join(".git/refs/heads/main").exists(),
        "main is only in packed-refs"
    );
    assert!(
        same_on_disk(&mac, "main", "MAIN"),
        "the test needs a disk that ignores case"
    );
    let main = mac.run_git(&repository, &["rev-parse", "main"]);
    let made = mac.worktrees().make(
        &request("task-1", &repository, "MAIN", "release"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        mac.run_git(&repository, &["rev-parse", "main"]),
        main,
        "main moved: {made:?}"
    );
    assert_eq!(made, Made::Refused(Refusal::BranchExists));
}

/// Decision 0013: next to the branches `main`, `feature/a`, `café` and a few more, all only in `packed-refs`, a name is
/// refused that, after case folding and Unicode normalisation, equals one of them or `HEAD`, lies under or above one,
/// or shares a leading part with one that differs only in case or normalisation. So is each name that the disk takes
/// as one of theirs. Nothing changes.
#[test]
fn a_branch_name_that_folds_to_a_branch_or_head_is_refused() {
    let mac = Mac::new("worktree-refused-fold");
    let repository = mac.repository("factory-app");
    let composed = "caf\u{e9}";
    let others = ["kit", "strasse", "file", "\u{c5}ngstr\u{f6}m"];
    for branch in ["feature/a", composed].into_iter().chain(others) {
        mac.run_git(&repository, &["branch", branch, "main"]);
    }
    mac.run_git(&repository, &["pack-refs", "--all"]);
    let worktrees = mac.worktrees();

    let mut names = vec![
        // Equal, in case.
        "Main",
        "MAIN",
        "FEATURE/A",
        // Equal to `HEAD`.
        "head",
        "Head",
        // Under, above, and a leading part that differs only in case.
        "Main/x",
        "main/x",
        "FEATURE",
        "Feature/b",
        "FEATURE/a/b",
        // Equal, in Unicode normalisation and case.
        "cafe\u{301}",
        "CAF\u{c9}",
        "CAFE\u{301}",
        "caf\u{e9}/x",
    ];
    // Characters that the disk may take as others: each name that it takes as its branch's must be refused.
    for (existing, asked) in [
        ("kit", "\u{212a}it"),
        ("strasse", "stra\u{df}e"),
        ("file", "\u{fb01}le"),
        ("\u{c5}ngstr\u{f6}m", "\u{212b}ngstro\u{308}m"),
        ("\u{c5}ngstr\u{f6}m", "A\u{30a}NGSTR\u{d6}M"),
        ("main", "ma\u{130}n"),
        ("main", "\u{ff4d}ain"),
    ] {
        let same = same_on_disk(&mac, existing, asked);
        println!(
            "{existing:?} and {asked:?} on this disk: {}",
            if same { "one name" } else { "two names" }
        );
        if same {
            names.push(asked);
        }
    }

    let mut wrong = Vec::new();
    for (index, name) in names.into_iter().enumerate() {
        let ask = request(&format!("task-{index}"), &repository, name, "release");
        let before = snapshot(mac.root.path());
        let made = worktrees.make(&ask, &[], &Stop::new());
        if made != Made::Refused(Refusal::BranchExists) {
            wrong.push(format!("{name:?}: {made:?}"));
        } else if snapshot(mac.root.path()) != before {
            wrong.push(format!("{name:?}: refusing changed a file"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Decision 0013: names that only look like a branch's are not refused. Next to `main`, `feature/a` and `café`, packed,
/// and a loose `loose`, each of these is made, and a name equal to the loose branch in case is refused.
#[test]
fn a_branch_name_that_is_only_like_a_branch_is_made() {
    let mac = Mac::new("worktree-fold-controls");
    let repository = mac.repository("factory-app");
    for branch in ["feature/a", "caf\u{e9}"] {
        mac.run_git(&repository, &["branch", branch, "main"]);
    }
    mac.run_git(&repository, &["pack-refs", "--all"]);
    mac.run_git(&repository, &["branch", "loose", "release"]);
    let worktrees = mac.worktrees();
    for (index, name) in ["mainline", "feature/b", "feature-a", "cafe", "heads"]
        .into_iter()
        .enumerate()
    {
        ready(worktrees.make(
            &request(&format!("task-{index}"), &repository, name, "main"),
            &[],
            &Stop::new(),
        ));
    }
    let made = worktrees.make(
        &request("task-loose", &repository, "LOOSE", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(made, Made::Refused(Refusal::BranchExists));
}

/// A record, as an earlier run of the app would leave it, of `task`'s worktree of `repository` on `branch` at `main`,
/// in the folder `folder`, left part way with no process group.
fn part_way(
    mac: &Mac,
    task: &str,
    repository: &Path,
    branch: &str,
    folder: &Path,
) -> serde_json::Value {
    serde_json::json!({
        "task": task,
        "repository": repository,
        "branch": branch,
        "folder": folder,
        "base": mac.run_git(repository, &["rev-parse", "main"]),
        "state": "making",
    })
}

/// Adds `record` to the stored records, as an earlier run of the app would have.
fn add_record(mac: &Mac, record: serde_json::Value) {
    let path = mac.data.join(RECORDS_FILE);
    let mut stored: serde_json::Value = match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap(),
        Err(_) => serde_json::json!({ "dataVersion": DATA_VERSION, "data": { "worktrees": [] } }),
    };
    stored["data"]["worktrees"]
        .as_array_mut()
        .unwrap()
        .push(record);
    std::fs::write(path, stored.to_string()).unwrap();
}

/// The tasks in the stored records.
fn recorded_tasks(mac: &Mac) -> Vec<String> {
    let stored = std::fs::read(mac.data.join(RECORDS_FILE)).unwrap();
    let stored: serde_json::Value = serde_json::from_slice(&stored).unwrap();
    stored["data"]["worktrees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| record["task"].as_str().unwrap().to_owned())
        .collect()
}

/// Decision 0013: the cleanup of a make left part way removes only a worktree in a folder of its own in the worktrees
/// folder. When the recorded folder became a link to another worktree, which holds work, it removes nothing, fails, and
/// keeps the record.
#[test]
fn a_cleanup_whose_folder_became_a_link_removes_no_other_worktree() {
    let mac = Mac::new("worktree-cleanup-link");
    let repository = mac.repository("factory-app");
    let worktrees = mac.worktrees();
    ready(worktrees.make(
        &request("task-0", &repository, "first", "main"),
        &[],
        &Stop::new(),
    ));
    drop(worktrees);
    let other = mac.root.path().join("other");
    mac.run_git(
        &repository,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "work",
            other.to_str().unwrap(),
            "main",
        ],
    );
    write(&other.join("README.md"), b"# Work not committed\n");
    let link = mac.worktrees_folder().join("factory-app-feature");
    std::os::unix::fs::symlink(&other, &link).unwrap();
    add_record(
        &mac,
        part_way(&mac, "task-1", &repository, "feature", &link),
    );
    let listed = mac.branches_and_worktrees(&repository);

    let made = mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        std::fs::read(other.join("README.md")).ok(),
        Some(b"# Work not committed\n".to_vec()),
        "the other worktree's work is gone: {made:?}"
    );
    assert_eq!(mac.branches_and_worktrees(&repository), listed);
    assert!(matches!(made, Made::Failed(_)), "{made:?}");
    assert!(
        recorded_tasks(&mac).contains(&"task-1".to_owned()),
        "the record is gone"
    );
}

/// Decision 0013: git reads a repository's worktrees from its git common folder, so a request through the folder of
/// one of its worktrees is the same repository. While another task's worktree with that branch name is recorded as
/// being made, it is refused, and the other task's cleanup can't delete the branch it made.
#[test]
fn a_branch_name_taken_through_another_worktree_of_the_repository_is_refused() {
    let mac = Mac::new("worktree-taken-linked");
    let repository = mac.repository("factory-app");
    let linked = mac.root.path().join("linked");
    mac.run_git(
        &repository,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "side",
            linked.to_str().unwrap(),
            "main",
        ],
    );
    let folder = mac.worktrees_folder().join("factory-app-feature");
    add_record(
        &mac,
        part_way(&mac, "task-1", &repository, "feature", &folder),
    );

    let worktrees = mac.worktrees();
    let made = worktrees.make(
        &request("task-2", &linked, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(made, Made::Refused(Refusal::Taken));
}

/// Decision 0013: the cleanup of a make left part way deletes its branch only when no worktree has it checked out, so
/// a branch that the user checked out meanwhile, still at the base, stays.
#[test]
fn a_cleanup_keeps_a_branch_that_a_worktree_has_checked_out() {
    let mac = Mac::new("worktree-cleanup-checked-out");
    let repository = mac.repository("factory-app");
    interrupted_without_folder(&mac, &repository);
    let users = mac.root.path().join("users");
    mac.run_git(
        &repository,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            users.to_str().unwrap(),
            "main",
        ],
    );
    let listed = mac.branches_and_worktrees(&repository);

    let made = mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        mac.branches_and_worktrees(&repository),
        listed,
        "the cleanup changed the branches or worktrees: {made:?}"
    );
    assert_eq!(made, Made::Refused(Refusal::BranchExists));
}

/// Decision 0013: a make checks the repository during its turn, so a hook that the repository's settings add while it
/// waits for another make in the repository is seen, and turned off, before its git runs.
#[test]
fn a_hook_added_while_a_make_waits_for_its_turn_does_not_run() {
    let mac = Mac::new("worktree-wait-hook");
    let held = Held::new(mac.folder("filter"));
    let (repository, agreed) = mac.filtered("factory-app", &held.script);
    let mark = mac.root.path().join("mark");
    let worktrees = mac.worktrees();
    let held_up = request("task-1", &repository, "feature", "main");
    let waiting = request("task-2", &repository, "other", "release");

    let [first, second] = std::thread::scope(|scope| {
        let let_go = LetGo(&held);
        let first = scope.spawn(|| worktrees.make(&held_up, &agreed, &Stop::new()));
        held.started(|| first.is_finished());
        let names = mac.in_worktrees_folder();
        let second = scope.spawn(|| worktrees.make(&waiting, &agreed, &Stop::new()));
        // Until the second make has made its folder, which it did after its check before this fix, or 5 seconds.
        let waited = Instant::now() + Duration::from_secs(5);
        while mac.in_worktrees_folder() == names && Instant::now() < waited {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!second.is_finished(), "the second make didn't wait");
        // Only the second make's branch: the first one's git is running already.
        let hook = format!(
            "grep -q refs/heads/other && echo x >> '{}'; :",
            mark.display()
        );
        mac.run_git(&repository, &["config", "hook.late.command", &hook]);
        mac.run_git(
            &repository,
            &[
                "config",
                "--add",
                "hook.late.event",
                "reference-transaction",
            ],
        );
        drop(let_go);
        [first.join().unwrap(), second.join().unwrap()]
    });

    ready(first);
    ready(second);
    assert_eq!(runs(&mark), 0, "the hook ran");
}

/// Decision 0013: the records of one data folder belong to one run of the app. While one holds them, another one on the
/// same data folder makes nothing and changes nothing; once the first is gone, it can.
#[test]
fn a_second_holder_of_the_same_data_folder_makes_nothing() {
    let mac = Mac::new("worktree-second-holder");
    let repository = mac.repository("factory-app");
    let first = mac.worktrees();
    let second = mac.worktrees();
    let ask = request("task-1", &repository, "feature", "main");
    let before = snapshot(mac.root.path());
    let made = second.make(&ask, &[], &Stop::new());
    assert!(
        !matches!(made, Made::Ready(_)),
        "the second one made the worktree"
    );
    assert_eq!(
        snapshot(mac.root.path()),
        before,
        "the second one changed a file: {made:?}"
    );
    drop(second);
    drop(first);
    ready(mac.worktrees().make(&ask, &[], &Stop::new()));
}

/// Decision 0013: the cleanup compares branch names as a disk that ignores case does, so it keeps a branch that a
/// worktree has checked out and whose name differs from the made one only in case.
#[test]
fn a_cleanup_keeps_a_checked_out_branch_whose_name_differs_only_in_case() {
    let mac = Mac::new("worktree-cleanup-case");
    let repository = mac.repository("factory-app");
    interrupted_without_folder(&mac, &repository);
    let users = mac.root.path().join("users");
    mac.run_git(
        &repository,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "Feature",
            users.to_str().unwrap(),
            "main",
        ],
    );
    let listed = mac.branches_and_worktrees(&repository);

    let made = mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        mac.branches_and_worktrees(&repository),
        listed,
        "the cleanup changed the branches or worktrees: {made:?}"
    );
    assert_eq!(made, Made::Refused(Refusal::BranchExists));
}

/// Decision 0013: a branch name that another task's worktree has, made or being made, in another case is taken, as the
/// two branches would be one on a disk that ignores case.
#[test]
fn a_branch_name_that_another_tasks_worktree_has_in_another_case_is_refused() {
    let mac = Mac::new("worktree-taken-case");
    let repository = mac.repository("factory-app");
    let folder = mac.worktrees_folder().join("factory-app-feature");
    add_record(
        &mac,
        part_way(&mac, "task-1", &repository, "feature", &folder),
    );
    let listed = mac.branches_and_worktrees(&repository);

    let made = mac.worktrees().make(
        &request("task-2", &repository, "FEATURE", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(made, Made::Refused(Refusal::Taken));
    assert_eq!(mac.branches_and_worktrees(&repository), listed);
}

/// Decision 0013: a second holder of the data folder doesn't open the records, so it sets nothing aside, even a records
/// file that it can't read, which the first holder may write.
#[test]
fn a_second_holder_of_the_same_data_folder_changes_no_file() {
    let mac = Mac::new("worktree-second-holder-files");
    let first = mac.worktrees();
    write(&mac.data.join(RECORDS_FILE), b"not the records\n");
    let before = snapshot(mac.root.path());

    let second = mac.worktrees();
    assert_eq!(
        snapshot(mac.root.path()),
        before,
        "the second one changed a file"
    );
    drop(second);
    drop(first);
}

/// Decision 0013: a start tries for a while to hold the data folder, so a holder that lets go a moment later, as one
/// does while another thread's program start still shares its lock, doesn't keep the start from making worktrees.
#[test]
fn a_start_holds_the_data_folder_once_a_holder_lets_go_soon_after() {
    use std::os::fd::AsRawFd;
    let mac = Mac::new("worktree-holder-lets-go");
    let repository = mac.repository("factory-app");
    std::fs::create_dir_all(&mac.data).unwrap();
    let held = std::fs::File::open(&mac.data).unwrap();
    // SAFETY: flock only reads the descriptor, which `held` keeps open.
    assert_eq!(
        unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0
    );
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(held);
    });
    let worktrees = mac.worktrees();
    letting_go.join().unwrap();
    ready(worktrees.make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    ));
}

/// Decision 0013: the cleanup of a make left part way removes only the folder E6 Code made for that worktree. A record
/// whose folder is the worktrees folder's parent, the home folder here, removes nothing, fails and keeps the record.
#[test]
fn a_cleanup_whose_recorded_folder_is_above_the_worktrees_folder_removes_nothing() {
    let mac = Mac::new("worktree-cleanup-above");
    let repository = mac.repository("factory-app");
    ready(mac.worktrees().make(
        &request("task-0", &repository, "first", "main"),
        &[],
        &Stop::new(),
    ));
    write(&mac.home.join("keep.txt"), b"keep\n");
    let above = mac.worktrees_folder().join("..");
    add_record(
        &mac,
        part_way(&mac, "task-1", &repository, "feature", &above),
    );
    let home = snapshot(&mac.home);

    let made = mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        snapshot(&mac.home),
        home,
        "the home folder changed: {made:?}"
    );
    assert!(matches!(made, Made::Failed(_)), "{made:?}");
    assert!(
        recorded_tasks(&mac).contains(&"task-1".to_owned()),
        "the record is gone"
    );
}

/// Decision 0013: on a disk that ignores case, a folder name that differs from a recorded one only in case is the same
/// folder. A make in another repository doesn't get it, so the cleanup of the record left part way removes no other
/// task's worktree.
#[test]
fn a_cleanup_removes_no_worktree_whose_folder_differs_from_its_own_only_in_case() {
    let mac = Mac::new("worktree-cleanup-folder-case");
    assert!(
        same_on_disk(&mac, "App-feature", "app-feature"),
        "the test needs a disk that ignores case"
    );
    let app = mac.repository("App");
    let other = mac.repository("other/app");
    add_record(
        &mac,
        part_way(
            &mac,
            "task-1",
            &app,
            "feature",
            &mac.worktrees_folder().join("App-feature"),
        ),
    );
    let worktrees = mac.worktrees();
    let second = ready(worktrees.make(
        &request("task-2", &other, "feature", "main"),
        &[],
        &Stop::new(),
    ));
    write(&second.folder.join("work.txt"), b"work not committed\n");
    let kept = snapshot(&second.folder);
    let listed = mac.branches_and_worktrees(&other);

    let made = worktrees.make(
        &request("task-1", &app, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        snapshot(&second.folder),
        kept,
        "task-2's worktree changed: {made:?}"
    );
    assert_eq!(mac.branches_and_worktrees(&other), listed);
}

/// Decision 0013: a record left part way whose folder is another task's worktree, in the same repository, removes
/// nothing, fails and keeps the record.
#[test]
fn a_cleanup_whose_recorded_folder_is_another_tasks_worktree_removes_nothing() {
    let mac = Mac::new("worktree-cleanup-other-task");
    let repository = mac.repository("factory-app");
    let first = ready(mac.worktrees().make(
        &request("task-0", &repository, "first", "main"),
        &[],
        &Stop::new(),
    ));
    write(&first.folder.join("work.txt"), b"work not committed\n");
    add_record(
        &mac,
        part_way(&mac, "task-1", &repository, "feature", &first.folder),
    );
    let kept = snapshot(&first.folder);
    let listed = mac.branches_and_worktrees(&repository);

    let made = mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        snapshot(&first.folder),
        kept,
        "task-0's worktree changed: {made:?}"
    );
    assert_eq!(mac.branches_and_worktrees(&repository), listed);
    assert!(matches!(made, Made::Failed(_)), "{made:?}");
    assert!(
        recorded_tasks(&mac).contains(&"task-1".to_owned()),
        "the record is gone"
    );
}

/// Decision 0013: a folder that takes the place of the recorded one after the cleanup checked it, here while git
/// removes the worktree, is kept. A git that swaps the folder stands in for whatever swaps it.
#[test]
fn a_cleanup_keeps_a_folder_swapped_in_after_its_check() {
    let mac = Mac::new("worktree-cleanup-swapped");
    let repository = mac.repository("factory-app");
    let folder = interrupted_task(&mac, &repository).folder;
    let bin = mac.folder("bin");
    let moved = mac.root.path().join("moved");
    script(
        &bin.join("git"),
        &format!(
            "#!/bin/sh\ncase \" $* \" in *' worktree remove '*) /bin/mv '{folder}' '{moved}'; /bin/mkdir '{folder}'; \
             echo keep > '{folder}/keep.txt';; esac\nexec '{git}' \"$@\"\n",
            folder = folder.display(),
            moved = moved.display(),
            git = mac.git().program().display(),
        ),
    );
    let home = mac.home.clone();
    let worktrees = Worktrees::new(&mac.home, false, &mac.data, move || {
        let search = Search {
            path: Some(bin.clone().into_os_string()),
            usual_places: Vec::new(),
            developer_dir: None,
        };
        Git::find(&search, Some(home.clone()))
    });

    let made = worktrees.make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert!(moved.exists(), "git didn't swap the folder: {made:?}");
    assert_eq!(
        std::fs::read(folder.join("keep.txt")).ok(),
        Some(b"keep\n".to_vec()),
        "the folder swapped in is gone: {made:?}"
    );
}

/// Decision 0013: a branch name at which the repository has a symbolic ref, even one whose target isn't there and that
/// git doesn't list, is refused, so git writes no ref through it. Nothing in the repository's git data changes.
#[test]
fn a_branch_name_at_a_symbolic_ref_is_refused_and_no_ref_changes() {
    let mac = Mac::new("worktree-refused-symref");
    let repository = mac.repository("factory-app");
    mac.run_git(&repository, &["pack-refs", "--all"]);
    let main = mac.run_git(&repository, &["rev-parse", "main"]);
    let targets = [
        "refs/tags/x".to_owned(),
        "refs/heads/hidden".to_owned(),
        "MERGE_HEAD".to_owned(),
        format!("refs/replace/{main}"),
        // Next to the packed `release`.
        "refs/heads/Release".to_owned(),
    ];
    let worktrees = mac.worktrees();
    let mut wrong = Vec::new();
    for (index, target) in targets.iter().enumerate() {
        let name = format!("link-{index}");
        write(
            &repository.join(".git/refs/heads").join(&name),
            format!("ref: {target}\n").as_bytes(),
        );
        let before = snapshot(&repository.join(".git"));
        let made = worktrees.make(
            &request(&format!("task-{index}"), &repository, &name, "main"),
            &[],
            &Stop::new(),
        );
        if snapshot(&repository.join(".git")) != before {
            wrong.push(format!("{target}: the git data changed: {made:?}"));
        } else if made != Made::Refused(Refusal::BranchExists) {
            wrong.push(format!("{target}: {made:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Decision 0013: a branch name under a link in `refs/heads`, here to another repository's branches, is refused, so
/// git writes no ref into the other repository.
#[test]
fn a_branch_name_under_a_link_in_the_branches_is_refused() {
    let mac = Mac::new("worktree-refused-ref-link");
    let repository = mac.repository("factory-app");
    let other = mac.repository("other-app");
    std::os::unix::fs::symlink(
        other.join(".git/refs/heads"),
        repository.join(".git/refs/heads/team"),
    )
    .unwrap();
    let theirs = snapshot(&other.join(".git"));

    let made = mac.worktrees().make(
        &request("task-1", &repository, "team/x", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        snapshot(&other.join(".git")),
        theirs,
        "the other repository changed: {made:?}"
    );
    assert_eq!(made, Made::Refused(Refusal::BranchExists));
}

/// Decision 0013: the cleanup of a make left part way deletes no ref through a symbolic ref. When its branch became a
/// symbolic ref to `main`, at the base, `main` and the symbolic ref stay.
#[test]
fn a_cleanup_deletes_no_branch_through_a_symbolic_ref() {
    let mac = Mac::new("worktree-cleanup-symref");
    let repository = mac.repository("factory-app");
    interrupted_without_folder(&mac, &repository);
    write(
        &repository.join(".git/refs/heads/feature"),
        b"ref: refs/heads/main\n",
    );
    let refs = snapshot(&repository.join(".git/refs"));

    let made = mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        snapshot(&repository.join(".git/refs")),
        refs,
        "a ref changed: {made:?}"
    );
}

/// Decision 0013: a branch beside a loose branch in the same folder of `refs/heads` is made.
#[test]
fn a_branch_beside_a_loose_branch_in_its_folder_is_made() {
    let mac = Mac::new("worktree-beside-loose");
    let repository = mac.repository("factory-app");
    mac.run_git(&repository, &["branch", "team/a", "main"]);
    assert!(repository.join(".git/refs/heads/team/a").is_file());
    ready(mac.worktrees().make(
        &request("task-1", &repository, "team/b", "main"),
        &[],
        &Stop::new(),
    ));
}

/// Decision 0013: a branch that a worktree has checked out before its first commit is in no ref, but is the worktree's.
/// A name that equals it is refused, and nothing in the repository's git data changes.
#[test]
fn a_branch_name_that_a_worktree_has_checked_out_with_no_commit_is_refused() {
    let mac = Mac::new("worktree-refused-unborn");
    let repository = mac.repository("factory-app");
    let users = mac.root.path().join("users");
    mac.run_git(
        &repository,
        &[
            "worktree",
            "add",
            "--quiet",
            "--orphan",
            "-b",
            "fresh",
            users.to_str().unwrap(),
        ],
    );
    let before = snapshot(&repository.join(".git"));

    let made = mac.worktrees().make(
        &request("task-1", &repository, "fresh", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        snapshot(&repository.join(".git")),
        before,
        "the git data changed: {made:?}"
    );
    assert_eq!(made, Made::Refused(Refusal::BranchExists));
}

/// Decision 0013: a name part that ends in `.lock` in any case, which git allows but which on a disk that ignores
/// case is the lock file of another branch, is refused, and nothing in the repository's git data changes.
#[test]
fn a_branch_name_that_ends_in_lock_in_any_case_is_refused() {
    let mac = Mac::new("worktree-refused-lock");
    let repository = mac.repository("factory-app");
    assert!(
        repository.join(".git/refs/heads/main").is_file(),
        "main is a loose branch"
    );
    let mut names = vec!["main.LOCK", "main.Lock/x"];
    if same_on_disk(&mac, "main.lock", "main.loc\u{212a}") {
        names.push("main.loc\u{212a}");
    }
    let worktrees = mac.worktrees();
    let mut wrong = Vec::new();
    for (index, name) in names.into_iter().enumerate() {
        let before = snapshot(&repository.join(".git"));
        let made = worktrees.make(
            &request(&format!("task-{index}"), &repository, name, "main"),
            &[],
            &Stop::new(),
        );
        if snapshot(&repository.join(".git")) != before {
            wrong.push(format!("{name:?}: the git data changed: {made:?}"));
        } else if made != Made::Refused(Refusal::NameNotAllowed) {
            wrong.push(format!("{name:?}: {made:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Decision 0013: a name that the disk takes as a branch's though case folding and normalisation tell them apart is
/// refused, as the disk is asked. Each existing branch is only in `packed-refs`, and nothing changes.
#[test]
fn a_branch_name_that_the_disk_takes_as_a_branchs_is_refused() {
    let mac = Mac::new("worktree-refused-disk");
    let pairs = [
        ("\u{0412}", "\u{1c80}"),
        ("\u{0414}", "\u{1c81}"),
        ("\u{041e}", "\u{1c82}"),
        ("\u{0421}", "\u{1c83}"),
        ("\u{0422}", "\u{1c84}"),
        ("\u{0422}", "\u{1c85}"),
        ("\u{042a}", "\u{1c86}"),
        ("\u{0462}", "\u{1c87}"),
        ("\u{1c88}", "\u{a64a}"),
        ("\u{1c88}", "\u{a64b}"),
        ("\u{105c9}", "\u{105d2}\u{0307}"),
        ("\u{105e4}", "\u{105da}\u{0307}"),
        ("\u{10597}", "\u{10570}"),
    ];
    let worktrees = mac.worktrees();
    let mut wrong = Vec::new();
    let mut checked = 0;
    let directions = pairs.into_iter().flat_map(|(a, b)| [(a, b), (b, a)]);
    for (index, (existing, asked)) in directions.enumerate() {
        if !same_on_disk(&mac, existing, asked) {
            eprintln!("Disk distinguishes {existing:?} from {asked:?}");
            continue;
        }
        checked += 1;
        // A separate repository keeps another pair from causing the refusal.
        let repository = mac.repository(&format!("factory-app-{index}"));
        mac.run_git(&repository, &["branch", existing, "release"]);
        mac.run_git(&repository, &["pack-refs", "--all"]);
        let before = snapshot(&repository.join(".git"));
        let made = worktrees.make(
            &request(&format!("task-{index}"), &repository, asked, "main"),
            &[],
            &Stop::new(),
        );
        if snapshot(&repository.join(".git")) != before {
            wrong.push(format!("{asked:?}: the git data changed: {made:?}"));
        } else if made != Made::Refused(Refusal::BranchExists) {
            wrong.push(format!("{asked:?}: {made:?}"));
        }
    }
    assert!(checked > 0, "the disk merged none of the pairs");
    eprintln!("Checked {checked} directions");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Decision 0013: a worktree in the middle of a rebase has its branch checked out, though git lists it with no
/// branch, so the cleanup of a make left part way keeps that branch.
#[test]
fn a_cleanup_keeps_a_branch_that_a_worktree_is_rebasing() {
    let mac = Mac::new("worktree-cleanup-rebasing");
    let repository = mac.repository("factory-app");
    interrupted_without_folder(&mac, &repository);
    let users = mac.root.path().join("users");
    mac.run_git(
        &repository,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            users.to_str().unwrap(),
            "main",
        ],
    );
    // A rebase that stops at once, on a `break`, with the worktree's HEAD away from its branch.
    mac.run_git(
        &users,
        &[
            "-c",
            "sequence.editor=printf break >",
            "rebase",
            "--quiet",
            "--interactive",
            "main",
        ],
    );
    let state = repository.join(".git/worktrees/users/rebase-merge/head-name");
    assert_eq!(std::fs::read(&state).unwrap(), b"refs/heads/feature\n");
    let listed = mac.branches_and_worktrees(&repository);

    let made = mac.worktrees().make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(
        mac.branches_and_worktrees(&repository),
        listed,
        "the cleanup changed the branches or worktrees: {made:?}"
    );
    assert_eq!(made, Made::Refused(Refusal::BranchExists));
}

/// Decision 0013: a run holds the data folder it opened. When that folder is moved away and a new one made at its
/// path, a run that starts then holds the new one, and the first run makes nothing and writes no records over the
/// second run's.
#[test]
fn a_holder_whose_data_folder_was_moved_away_makes_nothing() {
    let mac = Mac::new("worktree-moved-holder");
    let repository = mac.repository("factory-app");
    let first = mac.worktrees();
    std::fs::rename(&mac.data, mac.root.path().join("data-moved")).unwrap();
    std::fs::create_dir(&mac.data).unwrap();
    let second = mac.worktrees();
    ready(second.make(
        &request("task-2", &repository, "second", "main"),
        &[],
        &Stop::new(),
    ));
    let listed = mac.branches_and_worktrees(&repository);

    let made = first.make(
        &request("task-1", &repository, "first", "main"),
        &[],
        &Stop::new(),
    );
    assert!(
        !matches!(made, Made::Ready(_)),
        "the first holder made a worktree"
    );
    assert_eq!(
        mac.branches_and_worktrees(&repository),
        listed,
        "the first holder changed the branches or worktrees: {made:?}"
    );
    assert_eq!(recorded_tasks(&mac), ["task-2"]);
}

/// Decision 0013: a run whose data folder was moved away and made again doesn't clean up what its records say was
/// left part way: the folder and the branch may now be the worktree of the run that holds the new data folder.
#[test]
fn a_holder_whose_data_folder_was_moved_away_cleans_up_nothing() {
    let mac = Mac::new("worktree-moved-holder-cleanup");
    let repository = mac.repository("factory-app");
    let folder = mac.worktrees_folder().join("factory-app-feature");
    add_record(
        &mac,
        part_way(&mac, "task-1", &repository, "feature", &folder),
    );
    let first = mac.worktrees();
    std::fs::rename(&mac.data, mac.root.path().join("data-moved")).unwrap();
    std::fs::create_dir(&mac.data).unwrap();
    let second = mac.worktrees();
    let made = ready(second.make(
        &request("task-2", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    ));
    assert_eq!(made.folder, folder, "the test needs the recorded folder");
    write(&folder.join("work.txt"), b"task-2's work\n");
    let listed = mac.branches_and_worktrees(&repository);
    let kept = files(&folder);

    let again = first.make(
        &request("task-1", &repository, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert!(
        !matches!(again, Made::Ready(_)),
        "the first holder made a worktree"
    );
    assert_eq!(
        mac.branches_and_worktrees(&repository),
        listed,
        "the first holder changed the branches or worktrees: {again:?}"
    );
    assert_eq!(files(&folder), kept, "task-2's files changed: {again:?}");
}

/// Leave the record in place, with its creation identity, before another worktree takes the branch.
fn interrupted_without_folder(mac: &Mac, repo: &Path) {
    let tree = interrupted_task(mac, repo);
    mac.run_git(repo, &["worktree", "remove", tree.folder.to_str().unwrap()]);
    mac.run_git(repo, &["branch", "-d", "feature"]);
}

/// Simulate a quit before saving Ready, retaining the actual creation record.
fn interrupted_task(mac: &Mac, repo: &Path) -> Worktree {
    let tree = ready(mac.worktrees().make(
        &request("task-1", repo, "feature", "main"),
        &[],
        &Stop::new(),
    ));
    let path = mac.data.join(RECORDS_FILE);
    let mut records: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    records["data"]["worktrees"][0]["state"] = "making".into();
    std::fs::write(path, records.to_string()).unwrap();
    tree
}

#[test]
fn ownership_recovery_preserves_registered_replacements() {
    let mac = Mac::new("worktree-replacement");
    let repo = mac.repository("app");
    let tree = interrupted_task(&mac, &repo);
    let path = tree.folder.to_str().unwrap();
    mac.run_git(&repo, &["worktree", "remove", path]);
    mac.run_git(&repo, &["worktree", "add", path, "feature"]);
    mac.busy(&tree.folder);
    let before = snapshot(&tree.folder);
    let listed = mac.branches_and_worktrees(&repo);
    let made = mac.worktrees().make(
        &request("task-1", &repo, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert!(
        tree.folder.join("untracked.txt").exists(),
        "replacement lost: {made:?}"
    );
    assert_eq!(snapshot(&tree.folder), before);
    assert_eq!(mac.branches_and_worktrees(&repo), listed);
    assert!(matches!(made, Made::Failed(_)));
    assert_eq!(recorded_tasks(&mac), ["task-1"]);
}

#[test]
fn ownership_missing_task_never_redirects_cleanup_to_a_clone() {
    let mut changed = Vec::new();
    for common_only in [false, true] {
        let mac = Mac::new("worktree-redirect");
        let repo = mac.repository("app");
        let tree = interrupted_task(&mac, &repo);
        mac.run_git(
            &repo,
            &["worktree", "remove", tree.folder.to_str().unwrap()],
        );
        let clone = mac.root.path().join("clone");
        mac.run_git(
            &repo,
            &["clone", "--no-local", ".", clone.to_str().unwrap()],
        );
        mac.run_git(&clone, &["branch", "feature", "main"]);
        assert_eq!(
            mac.run_git(&clone, &["rev-parse", "feature"]),
            mac.run_git(&repo, &["rev-parse", "feature"])
        );
        let original = mac.root.path().join("original");
        let (from, to) = if common_only {
            (repo.join(".git"), clone.join(".git"))
        } else {
            (repo.clone(), clone.clone())
        };
        std::fs::rename(&from, &original).unwrap();
        std::fs::rename(&to, &from).unwrap();
        let before = (snapshot(&original), snapshot(&repo));
        let made = mac.worktrees().make(
            &request("task-1", &repo, "feature", "main"),
            &[],
            &Stop::new(),
        );
        if before != (snapshot(&original), snapshot(&repo))
            || tree.folder.exists()
            || !matches!(made, Made::Failed(_))
        {
            changed.push((common_only, made));
        }
    }
    assert!(changed.is_empty(), "changed clone or original: {changed:?}");
}

#[test]
fn ownership_refuses_a_destination_in_the_source_before_creating_the_root() {
    let mac = Mac::new("worktree-home-source");
    let repo = mac.repository("home");
    let before = snapshot(&repo);
    let made = mac.worktrees().make(
        &request("task-1", &repo, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert!(
        !mac.worktrees_folder().exists(),
        "nested root created: {made:?}"
    );
    assert!(matches!(made, Made::Refused(_)));
    assert_eq!(snapshot(&repo), before);
}

#[test]
fn ownership_refuses_a_destination_when_the_marked_root_is_the_source() {
    use std::os::unix::fs::PermissionsExt;

    let mac = Mac::new("worktree-marked-source");
    let repo = mac.repository(&format!("home/{WORKTREES_FOLDER}"));
    std::fs::set_permissions(&repo, std::fs::Permissions::from_mode(0o700)).unwrap();
    write(&repo.join(MARKER_FILE), b"");
    let before = snapshot(&repo);
    let branches = mac.branches_and_worktrees(&repo);
    let made = mac.worktrees().make(
        &request("task-1", &repo, "feature", "main"),
        &[],
        &Stop::new(),
    );
    assert_eq!(made, Made::Refused(Refusal::DestinationInsideSource));
    assert_eq!(snapshot(&repo), before);
    assert_eq!(mac.branches_and_worktrees(&repo), branches);
}

#[test]
fn ownership_ready_lookups_leave_an_ordinary_replacement_alone() {
    let mac = Mac::new("worktree-ready-replaced");
    let repo = mac.repository("app");
    let ask = request("task-1", &repo, "feature", "main");
    let tree = ready(mac.worktrees().make(&ask, &[], &Stop::new()));
    std::fs::remove_dir_all(&tree.folder).unwrap();
    std::fs::create_dir(&tree.folder).unwrap();
    write(&tree.folder.join("mine"), b"keep");
    let before = snapshot(&tree.folder);
    let later = mac.worktrees();
    let present = later.find("task-1").unwrap().present;
    let made = later.make(&ask, &[], &Stop::new());
    assert_eq!(snapshot(&tree.folder), before);
    assert_eq!((present, made), (false, Made::Missing(tree)));
}

#[test]
fn ownership_recovery_keeps_the_original_folder_when_registration_changes() {
    let mut lost = Vec::new();
    for change in ["branch", "backlink", "registration"] {
        let mac = Mac::new("worktree-registration");
        let repo = mac.repository("app");
        let tree = interrupted_task(&mac, &repo);
        let admin = PathBuf::from(mac.run_git(&tree.folder, &["rev-parse", "--absolute-git-dir"]));
        match change {
            "branch" => {
                mac.run_git(&tree.folder, &["switch", "release"]);
            }
            "backlink" => write(&admin.join("gitdir"), b"/missing/.git\n"),
            _ => std::fs::rename(&admin, mac.root.path().join("saved")).unwrap(),
        }
        write(&tree.folder.join("mine"), b"keep");
        let before = snapshot(&repo);
        let made = mac.worktrees().make(
            &request("task-1", &repo, "feature", "main"),
            &[],
            &Stop::new(),
        );
        if !tree.folder.join("mine").exists()
            || before != snapshot(&repo)
            || !matches!(made, Made::Failed(_))
        {
            lost.push((change, made));
        }
    }
    assert!(lost.is_empty(), "changed uncertain worktrees: {lost:?}");
}
