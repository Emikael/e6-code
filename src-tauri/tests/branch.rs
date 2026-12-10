//! Checks how the app reads a repository's branch and remote (BD-007) with the git it finds. Each test builds a small
//! Mac in a temporary folder: a home folder, whose git settings the reads use, a folder that stands for a disk's top
//! folder, and repositories made with that git.

#[allow(dead_code, reason = "not every test program uses every helper")]
mod common;

use std::collections::BTreeMap;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use common::TempFolder;
use e6_code::branch::{Info, Reading, Seen, read};
use e6_code::folder::{Places, Presence};
use e6_code::git::{Git, Search};

/// A user name and a token that no read gives out, in pieces a search finds in any form: plain, percent-encoded, or
/// cut at a separator.
const SECRETS: [&str; 4] = ["e6user", "ZQX", "e6tok", "SECRET"];

/// A home folder and a disk's top folder, in a temporary folder.
struct Mac {
    root: TempFolder,
    home: PathBuf,
    disk: PathBuf,
}

impl Mac {
    fn new(label: &str) -> Mac {
        let root = TempFolder::new(label);
        for name in ["home", "disk"] {
            std::fs::create_dir(root.path().join(name)).unwrap();
        }
        let home = std::fs::canonicalize(root.path().join("home")).unwrap();
        let disk = std::fs::canonicalize(root.path().join("disk")).unwrap();
        Mac { root, home, disk }
    }

    fn root(&self) -> PathBuf {
        std::fs::canonicalize(self.root.path()).unwrap()
    }

    fn places(&self) -> Places {
        Places::new(Some(self.home.clone()), vec![self.disk.clone()])
    }

    fn git(&self) -> Git {
        Git::find(&Search::this_mac(), Some(self.home.clone()))
            .expect("the tests need git on this Mac")
    }

    /// The folder at `relative`, made with its parents, as its real path.
    fn folder(&self, relative: &str) -> PathBuf {
        let path = self.root.path().join(relative);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::canonicalize(path).unwrap()
    }

    /// Runs git for a test's setup, in `folder`, with this Mac's home folder and a fixed author. Its output, trimmed.
    fn run_git(&self, folder: &Path, args: &[&str]) -> String {
        let output = Command::new(self.git().program())
            .args(args)
            .current_dir(folder)
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C")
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
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?} in {}: {}",
            folder.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    /// A repository at `relative` on `branch`, with one commit.
    fn repository(&self, relative: &str, branch: &str) -> PathBuf {
        let top = self.empty_repository(relative, branch);
        std::fs::write(top.join("README.md"), "# A repository\n").unwrap();
        self.run_git(&top, &["add", "README.md"]);
        self.run_git(&top, &["commit", "--quiet", "-m", "First"]);
        top
    }

    /// A repository at `relative` on `branch`, with no commit.
    fn empty_repository(&self, relative: &str, branch: &str) -> PathBuf {
        let top = self.folder(relative);
        self.run_git(&top, &["init", "--quiet", "-b", branch]);
        top
    }

    /// The git settings in the home folder.
    fn settings(&self, text: &str) {
        std::fs::write(self.home.join(".gitconfig"), text).unwrap();
    }

    /// A first read of `folder`.
    fn read(&self, folder: &Path) -> Reading {
        read(&self.git(), &self.places(), folder, &Seen::default())
    }

    /// What a first read of `folder` shows, which must be a repository git reads.
    fn info(&self, folder: &Path) -> Info {
        match self.read(folder) {
            Reading::Read(Some(info), _) => info,
            other => panic!("{} read as {other:?}", folder.display()),
        }
    }

    /// The remote a first read of `folder` shows, if any.
    fn remote(&self, folder: &Path) -> Option<String> {
        self.info(folder)
            .remote
            .map(|remote| remote.as_str().to_owned())
    }
}

/// A file's contents (none for a folder), permissions, size, and the times it was last changed.
type Stamp = (Option<Vec<u8>>, u32, u64, i64, i64, i64, i64);

/// Every file, folder and link under `folder`, the folder itself included. Reading a file changes none of its stamp.
fn stamped(folder: &Path) -> BTreeMap<PathBuf, Stamp> {
    let mut found = BTreeMap::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(path) = pending.pop() {
        let metadata = std::fs::symlink_metadata(&path).unwrap();
        let contents = if metadata.is_dir() {
            for entry in std::fs::read_dir(&path).unwrap() {
                pending.push(entry.unwrap().path());
            }
            None
        } else if metadata.is_symlink() {
            Some(
                std::fs::read_link(&path)
                    .unwrap()
                    .into_os_string()
                    .into_encoded_bytes(),
            )
        } else {
            Some(std::fs::read(&path).unwrap())
        };
        found.insert(
            path.strip_prefix(folder).unwrap().to_path_buf(),
            (
                contents,
                metadata.mode(),
                metadata.size(),
                metadata.mtime(),
                metadata.mtime_nsec(),
                metadata.ctime(),
                metadata.ctime_nsec(),
            ),
        );
    }
    found
}

#[test]
fn the_branch_line_shows_the_branch_checked_out() {
    let mac = Mac::new("branch-checked-out");
    let docs = mac.repository("code/docs-site", "main");
    assert_eq!(
        mac.info(&docs),
        Info {
            branch: "main".to_owned(),
            remote: None
        }
    );

    mac.run_git(&docs, &["switch", "--quiet", "-c", "feature/login-form"]);
    assert_eq!(mac.info(&docs).branch, "feature/login-form");
}

#[test]
fn a_detached_checkout_shows_its_short_commit_id() {
    let mac = Mac::new("branch-detached");
    let docs = mac.repository("code/docs-site", "main");
    mac.run_git(
        &docs,
        &["commit", "--quiet", "--allow-empty", "-m", "Second"],
    );
    mac.run_git(&docs, &["checkout", "--quiet", "--detach", "HEAD~1"]);
    let short = mac.run_git(&docs, &["rev-parse", "--short", "HEAD"]);
    assert!(short.len() >= 7, "git's short id is {short:?}");

    assert_eq!(mac.info(&docs).branch, short);
}

#[test]
fn a_repository_with_no_commit_shows_its_branch_name() {
    let mac = Mac::new("branch-unborn");
    let fresh = mac.empty_repository("code/fresh", "trunk");
    let table = mac.folder("code/table");
    mac.run_git(
        &table,
        &[
            "init",
            "--quiet",
            "--ref-format=reftable",
            "-b",
            "trunk-table",
        ],
    );

    assert_eq!(mac.info(&fresh).branch, "trunk");
    assert_eq!(mac.info(&table).branch, "trunk-table");
}

#[test]
fn a_repository_git_cannot_read_has_no_branch_line() {
    let mac = Mac::new("branch-unreadable");
    let healthy = mac.repository("code/healthy", "main");
    let plain = mac.folder("code/plain");
    let broken = mac.repository("code/broken", "main");
    std::fs::write(broken.join(".git/HEAD"), "not a reference\n").unwrap();
    let outer = mac.repository("code/outer", "outer-branch");
    let inner = mac.repository("code/outer/inner", "main");
    std::fs::remove_dir_all(inner.join(".git")).unwrap();
    let pointing = mac.folder("code/pointing");
    std::fs::write(pointing.join(".git"), "gitdir: /nowhere/at/all\n").unwrap();

    assert_eq!(mac.info(&healthy).branch, "main");
    assert_eq!(mac.info(&outer).branch, "outer-branch");
    for folder in [&plain, &broken, &inner, &pointing] {
        assert!(
            matches!(mac.read(folder), Reading::Read(None, _)),
            "{} read as {:?}",
            folder.display(),
            mac.read(folder)
        );
    }
}

#[test]
fn a_missing_or_refused_folder_reads_as_absent() {
    let mac = Mac::new("branch-absent");
    let gone = mac.repository("code/gone", "main");
    std::fs::remove_dir_all(&gone).unwrap();
    let locked = mac.repository("code/locked", "main");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

    let gone_read = mac.read(&gone);
    let locked_read = mac.read(&locked);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();

    assert_eq!(gone_read, Reading::Absent(Presence::Missing));
    assert_eq!(locked_read, Reading::Absent(Presence::Refused));
}

#[test]
fn the_header_shows_origin_else_the_first_remote_as_owner_and_name_or_host_and_path() {
    let mac = Mac::new("branch-remotes");
    let alone = mac.repository("code/alone", "main");
    let github = mac.repository("code/github", "main");
    mac.run_git(
        &github,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/acme/docs-site.git",
        ],
    );
    let several = mac.repository("code/several", "main");
    mac.run_git(
        &several,
        &[
            "remote",
            "add",
            "upstream",
            "https://gitlab.example.com/up/stream.git",
        ],
    );
    mac.run_git(
        &several,
        &[
            "remote",
            "add",
            "origin",
            "git@github.com:acme/docs-site.git",
        ],
    );
    let no_origin = mac.repository("code/no-origin", "main");
    mac.run_git(
        &no_origin,
        &["remote", "add", "zeta", "https://git.example.com/z/one.git"],
    );
    mac.run_git(
        &no_origin,
        &[
            "remote",
            "add",
            "alpha",
            "https://git.example.com/a/two.git",
        ],
    );
    let dotted = mac.repository("code/dotted", "main");
    mac.run_git(
        &dotted,
        &[
            "remote",
            "add",
            "my.fork",
            "ssh://git@git.example.com:2222/me/fork.git",
        ],
    );
    let dashed = mac.repository("code/dashed", "main");
    mac.run_git(
        &dashed,
        &[
            "config",
            "remote.-x.url",
            "https://git.example.com/dash/name.git",
        ],
    );

    assert_eq!(mac.info(&alone).branch, "main");
    assert_eq!(mac.remote(&alone), None);
    assert_eq!(mac.remote(&github).as_deref(), Some("acme/docs-site"));
    assert_eq!(mac.remote(&several).as_deref(), Some("acme/docs-site"));
    assert_eq!(
        mac.remote(&no_origin).as_deref(),
        Some("git.example.com/z/one")
    );
    assert_eq!(
        mac.remote(&dotted).as_deref(),
        Some("git.example.com/me/fork")
    );
    assert_eq!(
        mac.remote(&dashed).as_deref(),
        Some("git.example.com/dash/name")
    );
}

#[test]
fn the_header_shows_the_address_git_uses_after_its_insteadof_rules_without_the_token() {
    let mac = Mac::new("branch-insteadof");
    mac.settings(
        "[url \"https://e6user-ZQX:e6tok-SECRET@git.example.com/\"]\n\tinsteadOf = corp:\n\
         [url \"https://e6tok-SECRET@github.com/\"]\n\tinsteadOf = gh:\n",
    );
    let corp = mac.repository("code/corp", "main");
    mac.run_git(&corp, &["remote", "add", "origin", "corp:team/app.git"]);
    let hub = mac.repository("code/hub", "main");
    mac.run_git(&hub, &["remote", "add", "origin", "gh:acme/docs-site"]);

    for (folder, shown) in [
        (&corp, "git.example.com/team/app"),
        (&hub, "acme/docs-site"),
    ] {
        let reading = mac.read(folder);
        let Reading::Read(Some(info), _) = &reading else {
            panic!("{} read as {reading:?}", folder.display());
        };
        assert_eq!(
            info.remote.as_ref().map(|remote| remote.as_str()),
            Some(shown)
        );
        let given = format!("{reading:?}");
        for secret in SECRETS {
            assert!(!given.contains(secret), "a read gave {given}");
        }
    }
}

#[test]
fn a_user_name_or_token_in_a_remote_address_is_never_in_what_a_read_gives() {
    let mac = Mac::new("branch-credentials");
    let addresses = [
        (
            "https://e6user-ZQX:e6tok-SECRET@github.com/acme/docs-site.git",
            "acme/docs-site",
        ),
        (
            "https://e6tok-SECRET@git.example.com/team/app.git",
            "git.example.com/team/app",
        ),
        (
            "ssh://e6user-ZQX:e6tok-SECRET@git.example.com:2222/team/app.git",
            "git.example.com/team/app",
        ),
        (
            "e6user-ZQX@git.example.com:team/app.git",
            "git.example.com/team/app",
        ),
        (
            "https://e6user%2DZQX:e6tok%2FSECRET%40x@git.example.com/team/app.git",
            "git.example.com/team/app",
        ),
    ];
    for (number, (address, shown)) in addresses.iter().enumerate() {
        let top = mac.repository(&format!("code/app-{number}"), "main");
        mac.run_git(&top, &["remote", "add", "origin", address]);

        let reading = mac.read(&top);
        let Reading::Read(Some(info), _) = &reading else {
            panic!("{address} read as {reading:?}");
        };
        assert_eq!(
            info.remote.as_ref().map(|remote| remote.as_str()),
            Some(*shown),
            "{address}"
        );
        let given = format!("{reading:?}");
        for secret in SECRETS {
            assert!(!given.contains(secret), "{address} gave {given}");
        }
    }
}

#[test]
fn a_read_with_what_was_seen_is_unchanged_until_the_branch_or_the_remote_changes() {
    let mac = Mac::new("branch-seen");
    let docs = mac.repository("code/docs-site", "main");
    let table = mac.folder("code/table");
    mac.run_git(
        &table,
        &["init", "--quiet", "--ref-format=reftable", "-b", "main"],
    );
    mac.run_git(
        &table,
        &["commit", "--quiet", "--allow-empty", "-m", "First"],
    );
    let git = mac.git();
    let places = mac.places();

    // Reads `folder` with what the last read of it saw, as the app does, and keeps what this one saw.
    let read_again = |folder: &Path, seen: &mut Seen| -> Option<Option<Info>> {
        match read(&git, &places, folder, seen) {
            Reading::Unchanged => None,
            Reading::Read(info, now) => {
                *seen = now;
                Some(info)
            }
            other => panic!("{} read as {other:?}", folder.display()),
        }
    };
    let branch = |info: Option<Option<Info>>| info.map(|info| info.map(|info| info.branch));

    let mut seen = Seen::default();
    assert_eq!(
        branch(read_again(&docs, &mut seen)),
        Some(Some("main".to_owned()))
    );
    assert_eq!(read_again(&docs, &mut seen), None);

    mac.run_git(&docs, &["switch", "--quiet", "-c", "next"]);
    assert_eq!(
        branch(read_again(&docs, &mut seen)),
        Some(Some("next".to_owned()))
    );
    assert_eq!(read_again(&docs, &mut seen), None);

    mac.run_git(
        &docs,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/acme/docs-site.git",
        ],
    );
    let with_remote = read_again(&docs, &mut seen).expect("the new remote went unnoticed");
    assert_eq!(
        with_remote
            .and_then(|info| info.remote)
            .map(|remote| remote.as_str().to_owned()),
        Some("acme/docs-site".to_owned())
    );

    mac.run_git(&docs, &["checkout", "--quiet", "--detach"]);
    let short = mac.run_git(&docs, &["rev-parse", "--short", "HEAD"]);
    assert_eq!(branch(read_again(&docs, &mut seen)), Some(Some(short)));

    std::fs::write(docs.join(".git/HEAD"), "not a reference\n").unwrap();
    assert_eq!(read_again(&docs, &mut seen), Some(None));

    let mut table_seen = Seen::default();
    assert_eq!(
        branch(read_again(&table, &mut table_seen)),
        Some(Some("main".to_owned()))
    );
    assert_eq!(read_again(&table, &mut table_seen), None);
    mac.run_git(&table, &["switch", "--quiet", "-c", "next"]);
    assert_eq!(
        branch(read_again(&table, &mut table_seen)),
        Some(Some("next".to_owned()))
    );

    std::fs::remove_dir_all(&table).unwrap();
    assert_eq!(
        read(&git, &places, &table, &table_seen),
        Reading::Absent(Presence::Missing)
    );
}

/// A linked worktree keeps which branch it has checked out in its own git data, and in a reftable repository in its
/// own reftable. A read notices it switch to a branch that already exists, which changes nothing the main worktree has.
#[test]
fn a_read_notices_a_linked_worktree_switch_branch() {
    let mac = Mac::new("branch-worktree");
    let git = mac.git();
    let places = mac.places();
    for format in ["files", "reftable"] {
        let main = mac.folder(&format!("code/{format}"));
        let format_option = format!("--ref-format={format}");
        mac.run_git(&main, &["init", "--quiet", &format_option, "-b", "main"]);
        mac.run_git(
            &main,
            &["commit", "--quiet", "--allow-empty", "-m", "First"],
        );
        mac.run_git(&main, &["branch", "existing"]);
        let tree = mac.root().join(format!("code/{format}-tree"));
        mac.run_git(
            &main,
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "tree",
                tree.to_str().unwrap(),
            ],
        );

        let Reading::Read(Some(info), seen) = read(&git, &places, &tree, &Seen::default()) else {
            panic!("the {format} worktree wasn't read");
        };
        assert_eq!(info.branch, "tree", "{format}");
        assert_eq!(
            read(&git, &places, &tree, &seen),
            Reading::Unchanged,
            "{format}"
        );

        mac.run_git(&tree, &["switch", "--quiet", "existing"]);
        match read(&git, &places, &tree, &seen) {
            Reading::Read(Some(info), _) => assert_eq!(info.branch, "existing", "{format}"),
            other => panic!("the {format} worktree's switch went unnoticed: {other:?}"),
        }
    }
}

/// The `.git` in a repository's folder can be a file that names its git data elsewhere. A read notices it name other
/// git data, which changes nothing in the git data it named before.
#[test]
fn a_read_notices_the_folders_git_file_name_other_git_data() {
    let mac = Mac::new("branch-git-file");
    let data = mac.folder("data");
    let (one, two) = (data.join("one"), data.join("two"));
    let docs = mac.folder("code/docs-site");
    let other = mac.folder("code/other");
    for (folder, branch, git_data) in [(&docs, "main", &one), (&other, "next", &two)] {
        let separate = format!("--separate-git-dir={}", git_data.display());
        mac.run_git(folder, &["init", "--quiet", "-b", branch, &separate]);
    }
    let git = mac.git();
    let places = mac.places();

    let Reading::Read(Some(info), seen) = read(&git, &places, &docs, &Seen::default()) else {
        panic!("docs-site wasn't read");
    };
    assert_eq!(info.branch, "main");
    assert_eq!(read(&git, &places, &docs, &seen), Reading::Unchanged);

    std::fs::write(docs.join(".git"), format!("gitdir: {}\n", two.display())).unwrap();
    match read(&git, &places, &docs, &seen) {
        Reading::Read(Some(info), _) => assert_eq!(info.branch, "next"),
        other => panic!("the .git file's new git data went unnoticed: {other:?}"),
    }
}

/// With `extensions.worktreeConfig` set, a worktree can keep settings of its own in its git data, a remote's address
/// among them. A read notices a remote set there, which changes nothing in the repository's shared settings.
#[test]
fn a_read_notices_a_remote_set_in_the_worktrees_own_settings() {
    let mac = Mac::new("branch-worktree-config");
    let docs = mac.repository("code/docs-site", "main");
    mac.run_git(&docs, &["config", "extensions.worktreeConfig", "true"]);
    let git = mac.git();
    let places = mac.places();

    let Reading::Read(Some(info), seen) = read(&git, &places, &docs, &Seen::default()) else {
        panic!("docs-site wasn't read");
    };
    assert_eq!(info.remote, None);
    assert_eq!(read(&git, &places, &docs, &seen), Reading::Unchanged);

    let address = "https://github.com/acme/docs-site.git";
    mac.run_git(
        &docs,
        &["config", "--worktree", "remote.origin.url", address],
    );
    assert!(docs.join(".git/config.worktree").is_file());
    match read(&git, &places, &docs, &seen) {
        Reading::Read(Some(info), _) => assert_eq!(
            info.remote.map(|remote| remote.as_str().to_owned()),
            Some("acme/docs-site".to_owned())
        ),
        other => panic!("the remote in the worktree's own settings went unnoticed: {other:?}"),
    }
}

/// Programs that only leave a mark: each adds its kind to the file `marks` when it runs.
fn canaries(mac: &Mac) -> PathBuf {
    let root = mac.root();
    let folder = root.join("canary");
    std::fs::create_dir_all(&folder).unwrap();
    for kind in [
        "fsmonitor",
        "hook",
        "pager",
        "editor",
        "ssh",
        "askpass",
        "credential",
        "ext",
        "external-diff",
        "textconv",
        "filter",
        "gpg",
        "alternate-refs",
        "lazy",
    ] {
        let program = folder.join(kind);
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\necho {kind} >> '{}'\nexit 1\n",
                root.join("marks").display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    folder
}

/// Every hook git knows, so any that a command runs leaves a mark.
const HOOKS: &[&str] = &[
    "applypatch-msg",
    "pre-applypatch",
    "post-applypatch",
    "pre-commit",
    "pre-merge-commit",
    "prepare-commit-msg",
    "commit-msg",
    "post-commit",
    "pre-rebase",
    "post-checkout",
    "post-merge",
    "pre-push",
    "pre-receive",
    "update",
    "proc-receive",
    "post-receive",
    "post-update",
    "reference-transaction",
    "push-to-checkout",
    "pre-auto-gc",
    "post-rewrite",
    "sendemail-validate",
    "fsmonitor-watchman",
    "p4-changelist",
    "p4-prepare-changelist",
    "p4-post-changelist",
    "p4-pre-submit",
    "post-index-change",
];

/// Settings that name a canary for every program git can be told to run, with trace output written into `traces`.
fn armed_settings(canary: &Path, hooks: &Path, traces: &Path) -> String {
    let c = |kind: &str| canary.join(kind).display().to_string();
    format!(
        "[core]\n\tfsmonitor = {fsmonitor}\n\thooksPath = {hooks}\n\tpager = {pager}\n\teditor = {editor}\n\
         \tsshCommand = {ssh}\n\taskPass = {askpass}\n\talternateRefsCommand = {alternate}\n\
         [sequence]\n\teditor = {editor}\n[pager]\n\tsymbolic-ref = {pager}\n\trev-parse = {pager}\n\
         \tconfig = {pager}\n\tremote = {pager}\n[credential]\n\thelper = !{credential}\n\
         [diff]\n\texternal = {diff}\n[diff \"canary\"]\n\ttextconv = {textconv}\n\
         [filter \"canary\"]\n\tclean = {filter}\n\tsmudge = {filter}\n\tprocess = {filter}\n\
         [gpg]\n\tprogram = {gpg}\n[protocol \"ext\"]\n\tallow = always\n\
         [trace2]\n\tnormalTarget = {normal}\n\teventTarget = {event}\n\tperfTarget = {perf}\n",
        fsmonitor = c("fsmonitor"),
        hooks = hooks.display(),
        pager = c("pager"),
        editor = c("editor"),
        ssh = c("ssh"),
        askpass = c("askpass"),
        alternate = c("alternate-refs"),
        credential = c("credential"),
        diff = c("external-diff"),
        textconv = c("textconv"),
        filter = c("filter"),
        gpg = c("gpg"),
        normal = traces.join("trace-normal.log").display(),
        event = traces.join("trace-event.log").display(),
        perf = traces.join("trace-perf.log").display(),
    )
}

#[test]
fn a_read_writes_nothing_and_runs_nothing_that_the_folder_or_the_git_settings_name() {
    let mac = Mac::new("branch-read-only");
    let canary = canaries(&mac);
    let marks = mac.root().join("marks");

    // Plain repositories of each kind the branch line reads.
    let born = mac.repository("code/born", "main");
    mac.run_git(
        &born,
        &[
            "remote",
            "add",
            "origin",
            "https://e6user-ZQX:e6tok-SECRET@github.com/acme/born.git",
        ],
    );
    let unborn = mac.empty_repository("code/unborn", "trunk");
    let detached = mac.repository("code/detached", "main");
    mac.run_git(&detached, &["checkout", "--quiet", "--detach"]);
    let short = mac.run_git(&detached, &["rev-parse", "--short", "HEAD"]);
    let table = mac.folder("code/table");
    mac.run_git(
        &table,
        &["init", "--quiet", "--ref-format=reftable", "-b", "main"],
    );
    let corp = mac.repository("code/corp", "main");
    mac.run_git(&corp, &["remote", "add", "origin", "corp:team/app.git"]);

    // A repository whose own settings and hooks name the canaries, with a remote git would reach through one.
    let armed = mac.repository("code/armed", "main");
    std::fs::write(
        armed.join(".gitattributes"),
        "* filter=canary diff=canary\n",
    )
    .unwrap();
    let hooks = mac.folder("hooks");
    for hook in HOOKS {
        for folder in [&hooks, &armed.join(".git/hooks")] {
            std::fs::copy(canary.join("hook"), folder.join(hook)).unwrap();
        }
    }
    let armed_config = armed.join(".git/config");
    let mut config = std::fs::read_to_string(&armed_config).unwrap();
    config.push_str(&armed_settings(&canary, &hooks, &armed.join(".git")));
    config.push_str(&format!(
        "[remote \"origin\"]\n\turl = ext::{} %S\n\tfetch = +refs/heads/*:refs/remotes/origin/*\n",
        canary.join("ext").display()
    ));
    std::fs::write(&armed_config, config).unwrap();

    // A partial clone whose checkout is a commit it doesn't have, which git would fetch through a canary.
    let lazy = mac.repository("code/lazy", "main");
    let missing = "1234567890abcdef1234567890abcdef12345678";
    let lazy_config = lazy.join(".git/config");
    let mut config = std::fs::read_to_string(&lazy_config)
        .unwrap()
        .replace("repositoryformatversion = 0", "repositoryformatversion = 1");
    config.push_str(&format!(
        "[extensions]\n\tpartialClone = lazy\n[remote \"lazy\"]\n\turl = ext::{} %S\n\tpromisor = true\n",
        canary.join("lazy").display()
    ));
    std::fs::write(&lazy_config, config).unwrap();
    std::fs::write(lazy.join(".git/HEAD"), format!("{missing}\n")).unwrap();

    // The home folder's settings name the canaries too, write git's trace output into the armed repository, and
    // rewrite an address to one with a token.
    mac.settings(&format!(
        "{}[url \"https://e6user-ZQX:e6tok-SECRET@git.example.com/\"]\n\tinsteadOf = corp:\n",
        armed_settings(&canary, &hooks, &armed.join(".git"))
    ));

    let before = stamped(&mac.root());
    let git = mac.git();
    let places = mac.places();
    let mut shown = Vec::new();
    for folder in [&born, &unborn, &detached, &table, &corp, &armed, &lazy] {
        let Reading::Read(info, seen) = read(&git, &places, folder, &Seen::default()) else {
            panic!("{} read as something else", folder.display());
        };
        assert_eq!(
            read(&git, &places, folder, &seen),
            Reading::Unchanged,
            "{}",
            folder.display()
        );
        shown.push(info.map(|info| {
            (
                info.branch,
                info.remote.map(|remote| remote.as_str().to_owned()),
            )
        }));
    }
    let after = stamped(&mac.root());

    let some =
        |branch: &str, remote: Option<&str>| Some((branch.to_owned(), remote.map(str::to_owned)));
    assert_eq!(
        shown,
        [
            some("main", Some("acme/born")),
            some("trunk", None),
            some(&short, None),
            some("main", None),
            some("main", Some("git.example.com/team/app")),
            some("main", None),
            some(&missing[..7], None),
        ]
    );
    let changed: Vec<&PathBuf> = before
        .keys()
        .chain(after.keys())
        .filter(|path| before.get(*path) != after.get(*path))
        .collect();
    assert!(changed.is_empty(), "the reads changed {changed:?}");
    assert!(
        !marks.exists(),
        "the reads ran {}",
        std::fs::read_to_string(&marks).unwrap()
    );

    // The canaries are armed: git run without the app's care runs them, and writes its trace output. Some of these
    // fail once a canary refuses, which doesn't matter here.
    for (folder, args) in [
        (&armed, &["status", "--short"][..]),
        (
            &armed,
            &["commit", "--quiet", "--allow-empty", "-m", "Armed"],
        ),
        (&armed, &["ls-remote", "origin"]),
        (&lazy, &["cat-file", "-t", missing]),
    ] {
        Command::new(mac.git().program())
            .args(args)
            .current_dir(folder)
            .env_clear()
            .env("HOME", &mac.home)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .output()
            .unwrap();
    }
    let ran = std::fs::read_to_string(&marks).unwrap_or_default();
    for kind in ["fsmonitor", "hook", "ext", "lazy"] {
        assert!(
            ran.lines().any(|line| line == kind),
            "the {kind} canary never ran: {ran:?}"
        );
    }
    assert!(armed.join(".git/trace-normal.log").exists());
}
