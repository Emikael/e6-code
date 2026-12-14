//! Checks making a worktree per task (BD-012, first pull request) with the git this Mac has. Each test builds a small
//! Mac in a temporary folder: a home folder, whose git settings git reads and where the worktrees folder goes, the
//! app's data folder, and repositories made with that git. Tasks come with BD-011, so the tests name them.

#[allow(dead_code, reason = "not every test program uses every helper")]
mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::{TempFolder, snapshot};
use e6_code::git::{Git, Search};
use e6_code::worktree::{
    Base, MARKER_FILE, Made, Refusal, Request, Stop, WORKTREES_FOLDER, Worktree, Worktrees,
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
#[test]
fn making_a_worktree_leaves_the_repository_folder_as_it_was() {
    let mac = Mac::new("worktree-untouched");
    mac.settings("[worktree]\n\tuseRelativePaths = true\n");
    let repository = mac.repository("factory-app");
    mac.busy(&repository);
    let before = snapshot(&repository);
    let state = mac.state(&repository);

    ready(mac.worktrees().make(
        &request("task-1", &repository, "feature/login", "main"),
        &[],
        &Stop::new(),
    ));

    let after = snapshot(&repository);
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
    ];
    for (refusal, reason) in reasons {
        assert_eq!(refusal.reason(), reason);
        assert_eq!(refusal.to_string(), reason);
    }
}

/// Makes a worktree with `worktrees` for `request`, which must be refused for `refusal`, with nothing in the test's
/// folder changed: no repository, no git data, no home folder and no data folder.
fn assert_refused(mac: &Mac, worktrees: &Worktrees, request: &Request, refusal: Refusal) {
    let before = snapshot(mac.root.path());
    assert_eq!(
        worktrees.make(request, &[], &Stop::new()),
        Made::Refused(refusal),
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
