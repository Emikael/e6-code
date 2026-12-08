//! Checks how the app tells what kind of folder it was given, how it finds git, and how it sets git up. Each test
//! builds a small Mac in a temporary folder: a home folder, a folder that stands for a disk's top folder, and the
//! repositories it needs, made with the git the app finds.

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{TempFolder, snapshot};
use e6_code::folder::{Kind, Places, Refusal, classify, initialize};
use e6_code::git::{Git, Search};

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

    /// What `folder` is, checked to write nothing anywhere in this Mac.
    fn classify(&self, folder: &Path) -> Kind {
        let before = snapshot(self.root.path());
        let kind = classify(folder, &self.git(), &self.places());
        assert_eq!(
            snapshot(self.root.path()),
            before,
            "telling what {} is wrote something",
            folder.display()
        );
        kind
    }

    /// Runs git for a test's setup, in `folder`, with this Mac's home folder and a fixed author.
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
            "git {args:?} failed in {}: {}",
            folder.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// A git repository at `relative`, with one commit.
    fn repository(&self, relative: &str) -> PathBuf {
        let top = self.folder(relative);
        self.run_git(&top, &["init", "--quiet"]);
        std::fs::write(top.join("README.md"), "# A repository\n").unwrap();
        self.run_git(&top, &["add", "README.md"]);
        self.run_git(&top, &["commit", "--quiet", "-m", "First"]);
        top
    }

    /// A linked worktree of `main` at `relative`, on a new branch.
    fn worktree(&self, main: &Path, relative: &str, branch: &str) -> PathBuf {
        let path = self.root.path().join(relative);
        let target = path.to_str().unwrap();
        self.run_git(main, &["worktree", "add", "--quiet", "-b", branch, target]);
        std::fs::canonicalize(path).unwrap()
    }

    /// A repository at `relative` with another one as its submodule `name`, whose git data git keeps in the outer
    /// repository's `.git/modules`. Returns the submodule's folder.
    fn submodule(&self, relative: &str, name: &str) -> PathBuf {
        let source = self.repository(&format!("sources/{name}"));
        let outer = self.repository(relative);
        self.run_git(
            &outer,
            &[
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                "--quiet",
                source.to_str().unwrap(),
                name,
            ],
        );
        self.run_git(&outer, &["commit", "--quiet", "-m", "Submodule"]);
        outer.join(name)
    }

    /// A repository `name` in the folder `parent`, with one commit, whose git data is kept apart from it, in
    /// `<name>.git` beside it: what `git init --separate-git-dir` sets up.
    fn apart(&self, parent: &str, name: &str) -> PathBuf {
        let parent = self.folder(parent);
        let git_data = format!("{name}.git");
        self.run_git(
            &parent,
            &["init", "--quiet", "--separate-git-dir", &git_data, name],
        );
        let top = parent.join(name);
        std::fs::write(top.join("README.md"), "# A repository\n").unwrap();
        self.run_git(&top, &["add", "README.md"]);
        self.run_git(&top, &["commit", "--quiet", "-m", "First"]);
        top
    }

    /// Sets the `core.worktree` in the `config` of the git data at `git_data` to `value`, as a user can by hand.
    fn set_work_tree(&self, git_data: &Path, value: &str) {
        self.set_in(git_data, "config", "core.worktree", value);
    }

    /// Sets `key` to `value` in the settings file `file` of the git data at `git_data`, as a user can by hand.
    fn set_in(&self, git_data: &Path, file: &str, key: &str, value: &str) {
        let file = git_data.join(file);
        self.run_git(
            git_data,
            &["config", "--file", file.to_str().unwrap(), key, value],
        );
    }
}

#[test]
fn the_top_folder_of_a_repository_can_be_added_as_it_is() {
    let mac = Mac::new("folder-top");
    let top = mac.repository("code/factory-app");
    assert_eq!(mac.classify(&top), Kind::Repository(top.clone()));
    let link = mac.root.path().join("link");
    std::os::unix::fs::symlink(&top, &link).unwrap();
    assert_eq!(mac.classify(&link), Kind::Repository(top));
}

#[test]
fn a_folder_below_a_repository_s_top_offers_the_top_folder() {
    let mac = Mac::new("folder-below");
    let top = mac.repository("code/factory-app");
    let below = mac.folder("code/factory-app/src/deep");
    assert_eq!(mac.classify(&below), Kind::BelowTop(top.clone()));
    assert_eq!(mac.classify(&top.join(".git")), Kind::BelowTop(top.clone()));
    assert_eq!(
        mac.classify(&top.join(".git").join("objects")),
        Kind::BelowTop(top)
    );
}

#[test]
fn a_linked_worktree_and_a_folder_below_it_offer_the_main_repository_s_top_folder() {
    let mac = Mac::new("folder-worktree");
    let main = mac.repository("code/factory-app");
    let worktree = mac.worktree(&main, "code/factory-app-fix", "fix");
    let below = mac.folder("code/factory-app-fix/src");
    assert_eq!(mac.classify(&worktree), Kind::LinkedWorktree(main.clone()));
    assert_eq!(mac.classify(&below), Kind::LinkedWorktree(main));
}

#[test]
fn a_bare_repository_and_a_folder_in_it_are_refused() {
    let mac = Mac::new("folder-bare");
    let bare = mac.folder("code/factory-app.git");
    mac.run_git(&bare, &["init", "--quiet", "--bare"]);
    assert_eq!(mac.classify(&bare), Kind::Refused(Refusal::Bare));
    assert_eq!(
        mac.classify(&bare.join("objects")),
        Kind::Refused(Refusal::Bare)
    );
}

#[test]
fn a_linked_worktree_whose_main_repository_is_bare_is_refused_and_so_is_a_folder_below_it() {
    let mac = Mac::new("folder-worktree-bare");
    let source = mac.repository("source");
    let code = mac.folder("code");
    mac.run_git(
        &code,
        &[
            "clone",
            "--quiet",
            "--bare",
            source.to_str().unwrap(),
            "factory-app.git",
        ],
    );
    let worktree = mac.worktree(&code.join("factory-app.git"), "code/fix", "fix");
    let below = mac.folder("code/fix/src");
    assert_eq!(mac.classify(&worktree), Kind::Refused(Refusal::MainBare));
    assert_eq!(mac.classify(&below), Kind::Refused(Refusal::MainBare));
}

#[test]
fn a_linked_worktree_whose_main_repository_is_gone_is_refused_and_so_is_a_folder_below_it() {
    let mac = Mac::new("folder-worktree-gone");
    let main = mac.repository("code/factory-app");
    let worktree = mac.worktree(&main, "code/fix", "fix");
    let below = mac.folder("code/fix/src");
    std::fs::rename(&main, mac.root.path().join("moved")).unwrap();
    assert_eq!(mac.classify(&worktree), Kind::Refused(Refusal::MainGone));
    assert_eq!(mac.classify(&below), Kind::Refused(Refusal::MainGone));
}

/// A repository whose `core.worktree` names a folder above it: git works in that folder, so the repository's own
/// folder is no top folder any more, and its linked worktree is refused as its main repository is gone.
#[test]
fn a_linked_worktree_whose_main_repository_works_in_a_folder_above_it_is_refused() {
    let mac = Mac::new("folder-worktree-main-above");
    let main = mac.repository("code/factory-app");
    let worktree = mac.worktree(&main, "code/fix", "fix");
    mac.set_work_tree(&main.join(".git"), mac.folder("code").to_str().unwrap());
    assert_eq!(mac.classify(&worktree), Kind::Refused(Refusal::MainGone));
}

#[test]
fn a_linked_worktree_of_a_submodule_and_the_submodule_s_git_data_offer_the_submodule_s_folder() {
    let mac = Mac::new("folder-submodule");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    let below = mac.folder("code/lib-fix/src");
    assert_eq!(mac.classify(&lib), Kind::Repository(lib.clone()));
    assert_eq!(mac.classify(&worktree), Kind::LinkedWorktree(lib.clone()));
    assert_eq!(mac.classify(&below), Kind::LinkedWorktree(lib.clone()));
    assert_eq!(mac.classify(&git_data), Kind::BelowTop(lib.clone()));
    assert_eq!(mac.classify(&git_data.join("objects")), Kind::BelowTop(lib));
}

/// `git sparse-checkout set` in a submodule moves the git data's `core.worktree` out of its `config`, into its
/// `config.worktree`, which git reads once `extensions.worktreeConfig` is on. The submodule's folder is still offered.
#[test]
fn a_submodule_with_a_sparse_checkout_offers_its_folder_for_its_git_data_and_linked_worktree() {
    let mac = Mac::new("folder-submodule-sparse");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    mac.run_git(&lib, &["sparse-checkout", "set", "docs"]);
    let setting = |file: &str| {
        std::fs::read_to_string(git_data.join(file))
            .unwrap_or_default()
            .contains("worktree =")
    };
    assert!(
        !setting("config") && setting("config.worktree"),
        "git left core.worktree where it was"
    );
    assert_eq!(
        (mac.classify(&git_data), mac.classify(&worktree)),
        (Kind::BelowTop(lib.clone()), Kind::LinkedWorktree(lib))
    );
}

/// Git reads the git data's `config.worktree` only while `extensions.worktreeConfig` is on; turning it off after a
/// sparse checkout leaves the file in place. A `core.worktree` there that names another repository changes nothing.
#[test]
fn a_submodule_s_config_worktree_counts_only_while_its_extension_is_on() {
    let mac = Mac::new("folder-submodule-extension-off");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    let other = mac.repository("code/other");
    mac.set_in(
        &git_data,
        "config.worktree",
        "core.worktree",
        other.to_str().unwrap(),
    );
    assert_eq!(
        (mac.classify(&git_data), mac.classify(&worktree)),
        (Kind::BelowTop(lib.clone()), Kind::LinkedWorktree(lib))
    );
}

/// With `extensions.worktreeConfig` on and no `core.worktree` in `config.worktree`, git reads the one that
/// `git submodule` put in `config`. The submodule's folder is still offered.
#[test]
fn a_submodule_s_worktree_setting_left_in_config_counts_with_the_extension_on() {
    let mac = Mac::new("folder-submodule-extension-on");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    mac.set_in(&git_data, "config", "extensions.worktreeConfig", "true");
    assert_eq!(
        (mac.classify(&git_data), mac.classify(&worktree)),
        (Kind::BelowTop(lib.clone()), Kind::LinkedWorktree(lib))
    );
}

/// With `extensions.worktreeConfig` on and a `core.worktree` in both files, git takes the one in `config.worktree`:
/// here the submodule's folder, where `config` names another repository. The submodule's folder is offered.
#[test]
fn a_submodule_s_config_worktree_comes_before_its_config_with_the_extension_on() {
    let mac = Mac::new("folder-submodule-both-files");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    let other = mac.repository("code/other");
    mac.set_in(&git_data, "config", "extensions.worktreeConfig", "true");
    mac.set_in(
        &git_data,
        "config.worktree",
        "core.worktree",
        lib.to_str().unwrap(),
    );
    mac.set_work_tree(&git_data, other.to_str().unwrap());
    assert_eq!(
        (mac.classify(&git_data), mac.classify(&worktree)),
        (Kind::BelowTop(lib.clone()), Kind::LinkedWorktree(lib))
    );
}

/// Git reads `extensions.worktreeConfig` as a yes-or-no setting, so `yes`, `on` and `1` turn it on as `true` does.
/// With it on in any of these spellings and `core.worktree` only in `config.worktree`, the submodule's folder is
/// offered.
#[test]
fn a_submodule_s_config_worktree_counts_with_the_extension_on_in_each_spelling_git_takes_for_true()
{
    let mac = Mac::new("folder-submodule-extension-spelling");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    let config = git_data.join("config");
    let config = config.to_str().unwrap();
    let named = mac.run_git(
        &git_data,
        &["config", "--file", config, "--get", "core.worktree"],
    );
    let named = named.trim_end();
    mac.run_git(
        &git_data,
        &["config", "--file", config, "--unset", "core.worktree"],
    );
    mac.set_in(&git_data, "config.worktree", "core.worktree", named);
    for spelling in ["yes", "on", "1"] {
        mac.set_in(&git_data, "config", "extensions.worktreeConfig", spelling);
        assert_eq!(
            mac.run_git(&git_data, &["config", "--get", "core.worktree"])
                .trim_end(),
            named,
            "git itself didn't read config.worktree with extensions.worktreeConfig = {spelling}"
        );
        assert_eq!(
            (mac.classify(&git_data), mac.classify(&worktree)),
            (
                Kind::BelowTop(lib.clone()),
                Kind::LinkedWorktree(lib.clone())
            ),
            "extensions.worktreeConfig = {spelling}"
        );
    }
}

#[test]
fn a_linked_worktree_of_a_submodule_whose_folder_is_gone_is_refused_as_its_main_repository_is_gone()
{
    let mac = Mac::new("folder-submodule-gone");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    std::fs::rename(&lib, mac.root.path().join("moved")).unwrap();
    assert_eq!(mac.classify(&worktree), Kind::Refused(Refusal::MainGone));
    // As `git submodule deinit` leaves it: an empty folder, in the repository around it.
    std::fs::create_dir(&lib).unwrap();
    assert_eq!(mac.classify(&worktree), Kind::Refused(Refusal::MainGone));
    assert_eq!(
        mac.classify(&git_data),
        Kind::Refused(Refusal::GitDataWithoutFolder)
    );
}

/// A submodule's git data whose `core.worktree` names the folder of another repository: that folder works with its own
/// git data, not this one, so it isn't offered for the git data or for the submodule's linked worktree.
#[test]
fn a_submodule_s_git_data_whose_worktree_setting_names_another_repository_is_refused() {
    let mac = Mac::new("folder-submodule-elsewhere");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    let other = mac.repository("code/other");
    mac.set_work_tree(&git_data, other.to_str().unwrap());
    assert_eq!(
        (mac.classify(&git_data), mac.classify(&worktree)),
        (
            Kind::Refused(Refusal::GitDataWithoutFolder),
            Kind::Refused(Refusal::MainGone)
        )
    );
}

/// A submodule's git data whose `core.worktree` is `.`: git then works in the git data itself, which is never offered,
/// for the git data or for the submodule's linked worktree.
#[test]
fn a_submodule_s_git_data_whose_worktree_setting_names_the_git_data_itself_is_refused() {
    let mac = Mac::new("folder-submodule-itself");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    mac.set_work_tree(&git_data, ".");
    assert_eq!(
        (mac.classify(&git_data), mac.classify(&worktree)),
        (
            Kind::Refused(Refusal::GitDataWithoutFolder),
            Kind::Refused(Refusal::MainGone)
        )
    );
}

/// A submodule's git data whose `core.worktree` names one of its own linked worktrees: that folder works with the git
/// data as a linked worktree, not as its main folder, so it isn't offered, for the git data or for itself.
#[test]
fn a_submodule_s_git_data_whose_worktree_setting_names_its_linked_worktree_is_refused() {
    let mac = Mac::new("folder-submodule-own-worktree");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");
    let worktree = mac.worktree(&lib, "code/lib-fix", "fix");
    mac.set_work_tree(&git_data, worktree.to_str().unwrap());
    assert_eq!(
        (mac.classify(&git_data), mac.classify(&worktree)),
        (
            Kind::Refused(Refusal::GitDataWithoutFolder),
            Kind::Refused(Refusal::MainGone)
        )
    );
}

/// Each git command that tells what a folder is stops its search for a repository before the home folder, the one
/// that reads the git data's `core.worktree` included.
#[test]
fn every_git_command_that_tells_what_a_folder_is_stops_its_search_before_the_home_folder() {
    let mac = Mac::new("folder-ceilings");
    let lib = mac.submodule("code/factory-app", "lib");
    let git_data = mac.folder("code/factory-app/.git/modules/lib");

    // A git that writes down its ceilings and what it was asked, then runs the real one.
    let bin = TempFolder::new("folder-ceilings-bin");
    let calls = bin.path().join("calls");
    let recorder = bin.path().join("git");
    std::fs::write(
        &recorder,
        format!(
            "#!/bin/sh\nprintf '%s\\t%s\\n' \"${{GIT_CEILING_DIRECTORIES-none}}\" \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
            calls.display(),
            mac.git().program().display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&recorder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let search = Search {
        path: Some(bin.path().as_os_str().to_owned()),
        usual_places: vec![],
        developer_dir: None,
    };
    let git = Git::find(&search, Some(mac.home.clone())).unwrap();
    assert_eq!(git.program(), recorder);

    assert_eq!(
        classify(&git_data, &git, &mac.places()),
        Kind::BelowTop(lib)
    );
    let calls = std::fs::read_to_string(&calls).unwrap();
    assert!(
        calls.contains("core.worktree"),
        "git wasn't asked for core.worktree:\n{calls}"
    );
    for line in calls.lines() {
        let (ceilings, args) = line.split_once('\t').unwrap();
        assert!(
            ceilings
                .split(':')
                .any(|ceiling| Path::new(ceiling) == mac.home),
            "git searched with the ceilings {ceilings:?} for: {args}"
        );
    }
}

#[test]
fn git_data_kept_apart_from_its_folder_is_refused_and_so_are_its_linked_worktrees() {
    let mac = Mac::new("folder-apart");
    let notes = mac.apart("code", "notes");
    let git_data = mac.folder("code/notes.git");
    let worktree = mac.worktree(&notes, "code/notes-fix", "fix");
    let below = mac.folder("code/notes-fix/src");
    assert_eq!(mac.classify(&notes), Kind::Repository(notes.clone()));
    for folder in [&worktree, &below] {
        assert_eq!(
            mac.classify(folder),
            Kind::Refused(Refusal::MainUnrecorded),
            "{}",
            folder.display()
        );
    }
    for folder in [git_data.clone(), git_data.join("objects")] {
        assert_eq!(
            mac.classify(&folder),
            Kind::Refused(Refusal::GitDataWithoutFolder),
            "{}",
            folder.display()
        );
    }
}

#[test]
fn a_linked_worktree_whose_main_repository_has_its_top_at_the_home_folder_or_a_disk_s_top_is_refused()
 {
    let mac = Mac::new("folder-worktree-home");
    mac.repository("home");
    mac.repository("disk");
    let from_home = mac.worktree(&mac.home, "code/from-home", "from-home");
    let from_disk = mac.worktree(&mac.disk, "code/from-disk", "from-disk");
    let below = mac.folder("code/from-disk/src");
    for folder in [from_home, from_disk, below] {
        assert_eq!(
            mac.classify(&folder),
            Kind::Refused(Refusal::MainAtHomeOrDiskTop),
            "{}",
            folder.display()
        );
    }
}

#[test]
fn a_folder_that_is_not_a_git_repository_offers_to_set_git_up() {
    let mac = Mac::new("folder-not-git");
    let folder = mac.folder("code/notes");
    std::fs::write(folder.join("todo.txt"), "Buy milk\n").unwrap();
    assert_eq!(mac.classify(&folder), Kind::NotGit(folder));
}

#[test]
fn the_home_folder_and_a_disk_s_top_folder_that_are_not_git_repositories_get_no_offer() {
    let mac = Mac::new("folder-home-not-git");
    assert_eq!(mac.classify(&mac.home), Kind::HomeOrDiskTop);
    assert_eq!(mac.classify(&mac.disk), Kind::HomeOrDiskTop);
    assert_eq!(
        classify(Path::new("/"), &mac.git(), &mac.places()),
        Kind::HomeOrDiskTop
    );
}

#[test]
fn a_repository_at_the_home_folder_or_a_disk_s_top_does_not_count_for_the_folders_below_it() {
    let mac = Mac::new("folder-home-git");
    mac.repository("home");
    mac.repository("disk");
    let in_home = mac.folder("home/code/notes");
    let on_disk = mac.folder("disk/code/notes");
    assert_eq!(mac.classify(&in_home), Kind::NotGit(in_home));
    assert_eq!(mac.classify(&on_disk), Kind::NotGit(on_disk));
    assert_eq!(
        mac.classify(&mac.home),
        Kind::Repository(mac.home.clone()),
        "the top folder itself still follows the table"
    );
    assert_eq!(mac.classify(&mac.disk), Kind::Repository(mac.disk.clone()));
    let other = mac.repository("home/code/factory-app");
    let below_other = mac.folder("home/code/factory-app/src");
    assert_eq!(mac.classify(&below_other), Kind::BelowTop(other));
}

#[test]
fn the_git_data_of_a_repository_at_the_home_folder_or_a_disk_s_top_is_refused_and_never_offers_that_folder()
 {
    let mac = Mac::new("folder-home-git-data");
    mac.repository("home");
    mac.repository("disk");
    for folder in [
        mac.folder("home/.git"),
        mac.folder("home/.git/objects"),
        mac.folder("disk/.git"),
        mac.folder("disk/.git/refs"),
    ] {
        assert_eq!(
            mac.classify(&folder),
            Kind::Refused(Refusal::GitDataAtHomeOrDiskTop),
            "{}",
            folder.display()
        );
    }
}

/// `/dev` is where macOS mounts its device file system, so it is a disk's top folder that `Places` isn't told about.
#[test]
fn a_folder_a_disk_is_mounted_at_gets_no_offer() {
    let mac = Mac::new("folder-mount-point");
    let dev = Path::new("/dev");
    let disk_of =
        |path: &Path| std::os::unix::fs::MetadataExt::dev(&std::fs::metadata(path).unwrap());
    assert_ne!(
        disk_of(dev),
        disk_of(Path::new("/")),
        "the control: a disk of its own is mounted at /dev"
    );
    assert_eq!(
        classify(dev, &mac.git(), &mac.places()),
        Kind::HomeOrDiskTop
    );
}

#[test]
fn a_folder_the_app_cannot_read_and_a_file_are_told_apart() {
    let mac = Mac::new("folder-unreadable");
    let locked = mac.folder("code/locked");
    let file = mac.root.path().join("code/notes.txt");
    std::fs::write(&file, "A file\n").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let kind = classify(&locked, &mac.git(), &mac.places());
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(kind, Kind::Unreadable);
    assert_eq!(mac.classify(&file), Kind::NotAFolder);
}

#[test]
fn a_git_failure_other_than_no_repository_never_offers_to_set_git_up() {
    let mac = Mac::new("folder-git-fails");
    let empty_git_data = mac.folder("code/broken");
    std::fs::create_dir(empty_git_data.join(".git")).unwrap();
    let below_it = mac.folder("code/broken/src");
    let bad_gitfile = mac.folder("code/bad-gitfile");
    std::fs::write(bad_gitfile.join(".git"), "not a gitfile\n").unwrap();
    for folder in [&empty_git_data, &below_it, &bad_gitfile] {
        let kind = mac.classify(folder);
        assert!(
            matches!(kind, Kind::Failed(_)),
            "{}: {kind:?}",
            folder.display()
        );
    }

    let plain = mac.folder("code/plain");
    let bin = mac.folder("failing-bin");
    let script = bin.join("git");
    std::fs::write(
        &script,
        "#!/bin/sh\necho 'fatal: detected dubious ownership' >&2\nexit 128\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let alone = Search {
        path: Some(bin.into_os_string()),
        usual_places: vec![],
        developer_dir: None,
    };
    let failing = Git::find(&alone, Some(mac.home.clone())).expect("the failing git is found");
    let kind = classify(&plain, &failing, &mac.places());
    assert!(matches!(kind, Kind::Failed(_)), "{kind:?}");
    assert!(initialize(&plain, &failing, &mac.places()).is_err());
    assert!(!plain.join(".git").exists());
}

#[test]
fn adding_a_repository_runs_nothing_its_hooks_or_git_settings_name_and_writes_nothing() {
    let mac = Mac::new("folder-no-mark");
    let top = mac.repository("code/factory-app");
    let worktree = mac.worktree(&top, "code/factory-app-fix", "fix");
    let mark = mac.root.path().join("mark");
    let marker = mac.root.path().join("marker");
    std::fs::write(
        &marker,
        format!(
            "#!/bin/sh\necho \"$0 $*\" >> '{}'\ncat >/dev/null 2>&1\nexit 0\n",
            mark.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&marker, std::fs::Permissions::from_mode(0o755)).unwrap();
    let marker = marker.to_str().unwrap();
    let hooks = top.join(".git").join("hooks");
    for hook in [
        "post-checkout",
        "post-index-change",
        "reference-transaction",
        "post-merge",
        "pre-auto-gc",
        "fsmonitor-watchman",
    ] {
        std::fs::copy(marker, hooks.join(hook)).unwrap();
    }
    for (key, value) in [
        ("core.fsmonitor", marker),
        ("core.hooksPath", hooks.to_str().unwrap()),
        ("core.pager", marker),
        ("core.editor", marker),
        ("core.sshCommand", marker),
        ("core.askPass", marker),
        ("credential.helper", marker),
        ("diff.external", marker),
        ("filter.mark.clean", marker),
        // No `filter.mark.process`: git would wait for the marker's handshake.
        ("filter.mark.smudge", marker),
        ("gpg.program", marker),
    ] {
        mac.run_git(&top, &["config", key, value]);
    }
    std::fs::write(top.join(".gitattributes"), "* filter=mark diff=mark\n").unwrap();

    mac.run_git(&top, &["status", "--short"]);
    assert!(
        mark.exists(),
        "the control: git status in this repository leaves the mark"
    );
    std::fs::remove_file(&mark).unwrap();

    for folder in [
        top.clone(),
        top.join(".git"),
        mac.folder("code/factory-app/src"),
        worktree,
    ] {
        mac.classify(&folder);
        assert!(
            !mark.exists(),
            "telling what {} is ran a program the repository names",
            folder.display()
        );
    }
}

#[test]
fn setting_git_up_makes_an_empty_repository_on_the_settings_branch_and_changes_no_file() {
    let mac = Mac::new("folder-init");
    std::fs::write(
        mac.home.join(".gitconfig"),
        "[init]\n\tdefaultBranch = zebra-trunk\n",
    )
    .unwrap();
    let folder = mac.folder("code/notes");
    std::fs::write(folder.join("todo.txt"), "Buy milk\n").unwrap();
    std::fs::create_dir(folder.join("drafts")).unwrap();
    std::fs::write(folder.join("drafts").join("a.md"), "# Draft\n").unwrap();
    let before = snapshot(&folder);

    assert_eq!(
        initialize(&folder, &mac.git(), &mac.places()).unwrap(),
        folder
    );

    let after = snapshot(&folder);
    let outside_git: std::collections::BTreeMap<_, _> = after
        .iter()
        .filter(|(path, _)| !path.starts_with(".git"))
        .map(|(path, bytes)| (path.clone(), bytes.clone()))
        .collect();
    assert_eq!(
        outside_git, before,
        "only git's data was added, and no file changed"
    );
    assert!(folder.join(".git").is_dir());
    assert_eq!(
        std::fs::read_to_string(folder.join(".git").join("HEAD")).unwrap(),
        "ref: refs/heads/zebra-trunk\n"
    );
    let commits = Command::new(mac.git().program())
        .args(["rev-parse", "--verify", "--quiet", "HEAD"])
        .current_dir(&folder)
        .env_clear()
        .env("HOME", &mac.home)
        .status()
        .unwrap();
    assert!(!commits.success(), "the new repository has no commit");
    assert_eq!(mac.classify(&folder), Kind::Repository(folder));
}

#[test]
fn git_is_never_set_up_in_the_home_folder_a_disk_s_top_or_inside_a_repository() {
    let mac = Mac::new("folder-init-refused");
    let top = mac.repository("code/factory-app");
    let below = mac.folder("code/factory-app/src");
    let bare = mac.folder("code/bare.git");
    mac.run_git(&bare, &["init", "--quiet", "--bare"]);
    for folder in [&mac.home, &mac.disk, &top, &below, &bare] {
        let before = snapshot(mac.root.path());
        assert!(
            initialize(folder, &mac.git(), &mac.places()).is_err(),
            "{}",
            folder.display()
        );
        assert_eq!(snapshot(mac.root.path()), before, "{}", folder.display());
    }
}

#[test]
fn a_failure_while_setting_git_up_is_reported_and_leaves_no_repository() {
    let mac = Mac::new("folder-init-fails");
    let folder = mac.folder("code/read-only");
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    let result = initialize(&folder, &mac.git(), &mac.places());
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let message = result.expect_err("git can't be set up in a read-only folder");
    assert!(!message.to_string().is_empty());
    assert!(!folder.join(".git").exists());
}

#[test]
fn git_is_looked_for_on_the_path_in_the_usual_places_and_in_the_developer_tools() {
    let tools = TempFolder::new("folder-find-git");
    let make = |relative: &str, mode: u32| {
        let path = tools.path().join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        path
    };
    let not_runnable = make("plain/git", 0o644);
    let on_path = make("bin/git", 0o755);
    let usual = make("usual/git", 0o755);
    let developer = make("Developer/usr/bin/git", 0o755);
    let search = |path: &str, usual_places: Vec<PathBuf>, developer_dir: Option<PathBuf>| {
        Git::find(
            &Search {
                path: Some(path.into()),
                usual_places,
                developer_dir,
            },
            None,
        )
        .map(|git| git.program().to_path_buf())
    };
    let dir = |file: &Path| file.parent().unwrap().to_path_buf();

    assert_eq!(search("", vec![], None), None, "no git anywhere");
    assert_eq!(
        search("/usr/bin", vec![], None),
        None,
        "/usr/bin/git only asks macOS to install the developer tools"
    );
    assert_eq!(
        search(dir(&not_runnable).to_str().unwrap(), vec![], None),
        None
    );
    let path = format!(
        "{}:{}",
        dir(&not_runnable).display(),
        dir(&on_path).display()
    );
    assert_eq!(
        search(&path, vec![dir(&usual)], None),
        Some(on_path.clone())
    );
    assert_eq!(
        search("", vec![dir(&usual)], Some(tools.path().join("Developer"))),
        Some(usual)
    );
    assert_eq!(
        search("", vec![], Some(tools.path().join("Developer"))),
        Some(developer)
    );
    assert!(not_runnable.exists());
}

/// Whether a listed repository's folder is there (BD-006): each way a folder can go, and each way macOS can keep the
/// app out, with nothing written to the folder.
#[test]
fn a_listed_folder_is_found_missing_or_refused() {
    use e6_code::folder::{Presence, presence};
    let root = TempFolder::new("folder-presence");
    let at = |name: &str| root.path().join(name);
    for name in ["here", "moved", "locked", "locked-above"] {
        std::fs::create_dir(at(name)).unwrap();
    }
    std::fs::create_dir(at("locked-above/inner")).unwrap();
    std::fs::write(at("a-file"), "not a folder").unwrap();
    std::os::unix::fs::symlink(at("here"), at("linked")).unwrap();
    std::fs::rename(at("moved"), at("moved-away")).unwrap();
    let before = snapshot(root.path());
    std::os::unix::fs::symlink(at("nowhere"), at("dangling")).unwrap();
    std::fs::set_permissions(at("locked"), std::fs::Permissions::from_mode(0o000)).unwrap();
    std::fs::set_permissions(at("locked-above"), std::fs::Permissions::from_mode(0o000)).unwrap();
    let seen: Vec<_> = [
        "here",
        "linked",
        "gone",
        "moved",
        "a-file",
        "dangling",
        "locked",
        "locked-above/inner",
    ]
    .iter()
    .map(|name| (*name, presence(&at(name))))
    .collect();
    std::fs::set_permissions(at("locked"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::set_permissions(at("locked-above"), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        seen,
        [
            ("here", Presence::Found),
            ("linked", Presence::Found),
            ("gone", Presence::Missing),
            ("moved", Presence::Missing),
            ("a-file", Presence::Missing),
            ("dangling", Presence::Missing),
            ("locked", Presence::Refused),
            ("locked-above/inner", Presence::Refused),
        ]
    );
    std::fs::remove_file(at("dangling")).unwrap();
    assert_eq!(snapshot(root.path()), before, "checking wrote nothing");
}
