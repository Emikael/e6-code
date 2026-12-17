//! Checks the flow that adds a repository: from the folder the user chose or dropped to the offer or message the app
//! shows, and what is added and saved. The window's part is checked in the web UI's tests. Each test builds a small
//! Mac in a temporary folder, as `folder.rs` does, and keeps the app's data in another one.

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use common::{TempFolder, snapshot};
use e6_code::adding::{Busy, BusyStep, Flow, Job, Prompt, Tools};
use e6_code::agents::offer::Offer;
use e6_code::agents::roster::{AGENTS_FILE, AgentName, Changed, Roster, Start, Started};
use e6_code::coding_tools::Runs;
use e6_code::folder::{Places, Refusal};
use e6_code::git::{Git, Search, TIME_LIMIT};
use e6_code::repositories::{Colour, REPOSITORIES_FILE, Repositories};
use e6_code::store::DATA_VERSION;

struct Bench {
    mac: TempFolder,
    data: TempFolder,
    home: PathBuf,
    disk: PathBuf,
    tools: Tools,
    flow: Flow,
}

impl Bench {
    fn new(label: &str) -> Bench {
        let mac = TempFolder::new(label);
        let data = TempFolder::new(&format!("{label}-data"));
        for name in ["home", "disk"] {
            std::fs::create_dir(mac.path().join(name)).unwrap();
        }
        let home = std::fs::canonicalize(mac.path().join("home")).unwrap();
        let disk = std::fs::canonicalize(mac.path().join("disk")).unwrap();
        let tools = Tools::new(
            Search::this_mac(),
            Places::new(Some(home.clone()), vec![disk.clone()]),
            TIME_LIMIT,
        );
        let flow = Flow::new(Repositories::load(data.path(), false));
        Bench {
            mac,
            data,
            home,
            disk,
            tools,
            flow,
        }
    }

    /// Makes the app run `script` as git, alone in its folder, and stop each command after 2 seconds: time enough for a
    /// real git command on a busy machine, and far less than the app's 30.
    fn use_git(&mut self, script: &str) {
        let bin = self.folder("bin");
        let git = bin.join("git");
        std::fs::write(&git, script).unwrap();
        std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).unwrap();
        self.tools = Tools::new(
            Search {
                path: Some(bin.into_os_string()),
                usual_places: vec![],
                developer_dir: None,
            },
            Places::new(Some(self.home.clone()), vec![self.disk.clone()]),
            Duration::from_secs(2),
        );
    }

    /// Quits and starts again with the same data.
    fn restart(&mut self) {
        self.flow = Flow::new(Repositories::load(self.data.path(), false));
    }

    fn folder(&self, relative: &str) -> PathBuf {
        let path = self.mac.path().join(relative);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::canonicalize(path).unwrap()
    }

    fn run_git(&self, folder: &Path, args: &[&str]) {
        let git = Git::find(&Search::this_mac(), None).expect("the tests need git on this Mac");
        let output = Command::new(git.program())
            .args(args)
            .current_dir(folder)
            .env_clear()
            .env("HOME", &self.home)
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
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn repository(&self, relative: &str) -> PathBuf {
        let top = self.folder(relative);
        self.run_git(&top, &["init", "--quiet"]);
        std::fs::write(top.join("README.md"), "# A repository\n").unwrap();
        self.run_git(&top, &["add", "README.md"]);
        self.run_git(&top, &["commit", "--quiet", "-m", "First"]);
        top
    }

    /// Runs a job the way the app does on another thread, then hands its result back to the flow.
    fn settle(&mut self, job: Option<Job>) {
        if let Some(job) = job {
            let done = job.run(&self.tools);
            self.flow.finish(done);
        }
    }

    /// Chooses `folder` in the folder chooser, and waits for the app to check it.
    fn choose(&mut self, folder: &Path) {
        assert!(self.flow.choose(), "the folder chooser opens");
        let job = self.flow.chosen(Some(folder.to_path_buf()));
        self.settle(job);
    }

    fn accept(&mut self) {
        let job = self.flow.accept();
        self.settle(job);
    }

    fn names(&self) -> Vec<String> {
        self.flow
            .view()
            .repositories
            .into_iter()
            .map(|item| item.name)
            .collect()
    }

    fn prompt(&self) -> Option<Prompt> {
        self.flow.view().prompt
    }

    /// The number the window gets with the prompt that shows.
    fn prompt_serial(&self) -> serde_json::Value {
        serde_json::to_value(self.flow.view()).unwrap()["promptSerial"].clone()
    }

    /// The names stored for the next run.
    fn stored_names(&self) -> Vec<String> {
        Flow::new(Repositories::load(self.data.path(), false))
            .view()
            .repositories
            .into_iter()
            .map(|item| item.name)
            .collect()
    }
}

fn name(text: &str) -> String {
    text.to_owned()
}

#[test]
fn the_top_folder_of_a_git_repository_is_added_and_opens_and_its_folder_is_unchanged() {
    let mut bench = Bench::new("adding-top");
    let top = bench.repository("code/factory-app");
    let before = snapshot(&top);
    assert!(bench.flow.choose());
    let job = bench.flow.chosen(Some(top.clone()));
    assert_eq!(
        bench.flow.view().busy,
        Some(Busy {
            name: name("factory-app"),
            step: BusyStep::Adding
        }),
        "the dock shows the item with its progress line at once"
    );
    bench.settle(job);
    let view = bench.flow.view();
    assert_eq!(view.prompt, None);
    assert_eq!(view.busy, None);
    assert_eq!(view.repositories.len(), 1);
    assert_eq!(view.repositories[0].name, "factory-app");
    assert_eq!(view.repositories[0].colour, Colour::Ocean);
    assert_eq!(view.open, Some(0));
    assert_eq!(
        snapshot(&top),
        before,
        "adding wrote into the folder or its git data"
    );
    assert_eq!(bench.stored_names(), ["factory-app"]);
}

/// BD-010 criterion 22: creating the agents, the team or one agent, writes nothing into the repository that was added
/// and opened before the choice, beside the agents' own file in the app's data folder.
#[test]
fn starting_with_the_team_or_one_agent_leaves_the_repository_folder_unchanged() {
    for (label, start) in [("agents-team", Start::Team), ("agents-one", Start::One)] {
        let mut bench = Bench::new(label);
        let top = bench.repository("code/factory-app");
        bench.choose(&top);
        assert_eq!(bench.names(), ["factory-app"]);
        let before = snapshot(&top);
        let mut roster = Roster::load(Some(bench.data.path()), false);
        assert_eq!(roster.start(start, Offer::Table), Started::Created);
        assert!(!roster.agents().is_empty());
        assert_eq!(
            snapshot(&top),
            before,
            "{label}: the start wrote into the repository folder or its git data"
        );
        bench.restart();
        assert_eq!(bench.names(), ["factory-app"]);
    }
}

/// BD-010 criterion 22, for Settings › Agents: a rename, a tool change, a new agent and a removal write nothing into
/// the repository, and the agents' file then holds the choice and each agent's name, role, tool and look, nothing more,
/// also after a restart.
#[test]
fn changes_in_settings_leave_the_repository_folder_unchanged_and_store_no_more_than_the_agents() {
    let mut bench = Bench::new("agents-settings");
    let top = bench.repository("code/factory-app");
    bench.choose(&top);
    let before = snapshot(&top);
    let mut roster = Roster::load(Some(bench.data.path()), false);
    assert_eq!(roster.start(Start::Team, Offer::Table), Started::Created);
    assert_eq!(
        roster.rename("Fixer", &AgentName::parse("Mender").unwrap()),
        Changed::Saved
    );
    assert_eq!(roster.agents()[3].name, "Ops");
    assert_eq!(roster.agents()[3].tool, Runs::ClaudeCode);
    assert_eq!(roster.set_tool("Ops", Runs::ClaudeCode), Changed::Saved);
    assert_eq!(
        roster.add(&AgentName::parse("Tester").unwrap(), "", Runs::Codex),
        Changed::Saved
    );
    let scout = roster.key("Scout").unwrap();
    assert_eq!(roster.remove(&scout), Changed::Saved);
    assert_eq!(
        snapshot(&top),
        before,
        "a change in Settings wrote into the repository folder or its git data"
    );

    bench.restart();
    assert_eq!(bench.names(), ["factory-app"]);
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(bench.data.path().join(AGENTS_FILE)).unwrap())
            .unwrap();
    assert_eq!(stored["dataVersion"], DATA_VERSION);
    assert_eq!(stored["data"]["chosen"], true);
    let data: Vec<&String> = stored["data"].as_object().unwrap().keys().collect();
    assert_eq!(data, ["agents", "chosen"]);
    let agents = stored["data"]["agents"].as_array().unwrap();
    let names: Vec<&str> = agents
        .iter()
        .map(|agent| agent["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Builder", "Reviewer", "Mender", "Ops", "Tester"]);
    assert_eq!(agents[3]["tool"], "codex");
    let reloaded = Roster::load(Some(bench.data.path()), false);
    assert_eq!(reloaded.agents()[3].name, "Ops");
    assert_eq!(reloaded.agents()[3].tool, Runs::Codex);
    for agent in agents {
        let fields: Vec<&String> = agent.as_object().unwrap().keys().collect();
        assert_eq!(fields, ["look", "name", "role", "tool"], "{agent}");
    }
    assert_eq!(snapshot(&top), before);
}

#[test]
fn a_folder_that_is_not_a_git_repository_gets_the_offer_and_stays_unchanged_until_it_is_chosen() {
    let mut bench = Bench::new("adding-init");
    std::fs::write(
        bench.home.join(".gitconfig"),
        "[init]\n\tdefaultBranch = zebra-trunk\n",
    )
    .unwrap();
    let folder = bench.folder("code/notes");
    std::fs::write(folder.join("todo.txt"), "Buy milk\n").unwrap();
    let before = snapshot(&folder);

    bench.choose(&folder);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::OfferInit {
            name: name("notes")
        })
    );
    assert_eq!(snapshot(&folder), before);
    assert!(bench.names().is_empty());

    bench.flow.leave();
    assert_eq!(bench.prompt(), None);
    assert_eq!(snapshot(&folder), before);
    assert!(bench.names().is_empty());
    assert!(bench.stored_names().is_empty());

    bench.choose(&folder);
    let job = bench.flow.accept();
    assert_eq!(
        bench.flow.view().busy,
        Some(Busy {
            name: name("notes"),
            step: BusyStep::SettingUp
        }),
        "the dock shows the item with its progress line while git is set up"
    );
    assert_eq!(bench.prompt(), None);
    bench.settle(job);
    assert_eq!(bench.flow.view().busy, None);
    assert_eq!(bench.names(), ["notes"]);
    assert_eq!(bench.flow.view().open, Some(0));
    assert_eq!(
        std::fs::read_to_string(folder.join(".git").join("HEAD")).unwrap(),
        "ref: refs/heads/zebra-trunk\n"
    );
    let after = snapshot(&folder);
    let outside_git: std::collections::BTreeMap<_, _> = after
        .into_iter()
        .filter(|(path, _)| !path.starts_with(".git"))
        .collect();
    assert_eq!(outside_git, before);
    assert_eq!(bench.stored_names(), ["notes"]);
}

#[test]
fn an_added_folder_added_again_shows_the_already_message_and_open_it_opens_it() {
    let mut bench = Bench::new("adding-already");
    let first = bench.repository("code/Factory-App");
    let second = bench.repository("code/second");
    bench.choose(&first);
    bench.choose(&second);
    assert_eq!(bench.flow.view().open, Some(1));

    let link = bench.mac.path().join("link");
    std::os::unix::fs::symlink(&first, &link).unwrap();
    let other_case = bench.mac.path().join("code").join("factory-app");
    assert!(
        other_case.is_dir(),
        "the temporary folder's disk ignores letter case"
    );
    for again in [first.clone(), link, other_case, first.join("src")] {
        std::fs::create_dir_all(first.join("src")).unwrap();
        bench.choose(&again);
        assert_eq!(
            bench.prompt(),
            Some(Prompt::Already {
                name: name("Factory-App")
            }),
            "{}",
            again.display()
        );
        bench.flow.leave();
    }
    bench.choose(&first);
    bench.flow.open_it().unwrap();
    let view = bench.flow.view();
    assert_eq!(view.prompt, None);
    assert_eq!(view.open, Some(0));
    assert_eq!(view.repositories.len(), 2);
    assert_eq!(view.repositories[0].colour, Colour::Ocean);
}

#[test]
fn an_unreadable_folder_a_dropped_file_and_a_failed_git_setup_add_nothing() {
    let mut bench = Bench::new("adding-failures");
    let locked = bench.folder("code/locked");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    bench.choose(&locked);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        bench.prompt(),
        Some(Prompt::Unreadable {
            name: name("locked")
        })
    );
    assert!(
        bench.flow.choose_another(),
        "Choose another folder opens the chooser"
    );
    assert_eq!(bench.prompt(), None);
    assert!(bench.flow.chosen(None).is_none());

    let broken = bench.folder("code/broken");
    std::fs::create_dir(broken.join(".git")).unwrap();
    bench.choose(&broken);
    assert!(
        matches!(&bench.prompt(), Some(Prompt::Failed { name, message }) if name == "broken" && !message.is_empty()),
        "{:?}",
        bench.prompt()
    );
    bench.flow.leave();

    let file = bench.mac.path().join("notes.txt");
    std::fs::write(&file, "A file\n").unwrap();
    let job = bench.flow.dropped(vec![file]);
    bench.settle(job);
    assert_eq!(bench.prompt(), Some(Prompt::NotAFolder));
    bench.flow.leave();

    let read_only = bench.folder("code/read-only");
    bench.choose(&read_only);
    std::fs::set_permissions(&read_only, std::fs::Permissions::from_mode(0o555)).unwrap();
    bench.accept();
    std::fs::set_permissions(&read_only, std::fs::Permissions::from_mode(0o755)).unwrap();
    let view = bench.flow.view();
    assert!(
        matches!(&view.prompt, Some(Prompt::InitFailed { name, message }) if name == "read-only" && !message.is_empty()),
        "{:?}",
        view.prompt
    );
    assert_eq!(view.busy, None, "the dock item goes");
    assert!(view.repositories.is_empty());
    assert!(!read_only.join(".git").exists());
    assert!(bench.stored_names().is_empty());
}

#[test]
fn a_folder_below_a_top_and_a_linked_worktree_get_offers_and_refusals_write_nothing() {
    let mut bench = Bench::new("adding-offers");
    let top = bench.repository("code/factory-app");
    let below = bench.folder("code/factory-app/src");
    let worktree_path = bench.mac.path().join("code/factory-app-fix");
    bench.run_git(
        &top,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "fix",
            worktree_path.to_str().unwrap(),
        ],
    );
    let below_worktree = bench.folder("code/factory-app-fix/docs");
    let bare = bench.folder("code/archive.git");
    bench.run_git(&bare, &["init", "--quiet", "--bare"]);
    let home = bench.home.clone();
    let before = snapshot(bench.mac.path());

    bench.choose(&below);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::OfferTop {
            name: name("src"),
            top: name("factory-app")
        })
    );
    bench.flow.leave();
    bench.choose(&worktree_path);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::OfferMain {
            name: name("factory-app-fix"),
            main: name("factory-app")
        })
    );
    bench.flow.leave();
    bench.choose(&below_worktree);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::OfferMain {
            name: name("docs"),
            main: name("factory-app")
        })
    );
    bench.flow.leave();
    bench.choose(&bare);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::Refused {
            name: name("archive.git"),
            reason: Refusal::Bare
        })
    );
    bench.flow.leave();
    bench.choose(&home);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::HomeOrDiskTop { name: name("home") })
    );
    bench.flow.leave();
    assert!(bench.names().is_empty());
    assert_eq!(
        snapshot(bench.mac.path()),
        before,
        "an offer or a refusal wrote something"
    );

    bench.choose(&below);
    bench.accept();
    assert_eq!(bench.names(), ["factory-app"]);
    bench.choose(&worktree_path);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::Already {
            name: name("factory-app")
        }),
        "the offer's folder is already there"
    );
}

#[test]
fn accepting_the_offer_for_a_linked_worktree_adds_the_main_repository() {
    let mut bench = Bench::new("adding-worktree");
    let top = bench.repository("code/factory-app");
    let worktree_path = bench.mac.path().join("code/fix");
    bench.run_git(
        &top,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "fix",
            worktree_path.to_str().unwrap(),
        ],
    );
    bench.choose(&worktree_path);
    bench.accept();
    assert_eq!(bench.names(), ["factory-app"]);
    assert_eq!(
        bench.flow.view().repositories[0].path,
        top.to_str().unwrap()
    );
}

#[test]
fn a_submodule_s_linked_worktree_and_git_data_offer_its_folder_and_accepting_adds_it() {
    let mut bench = Bench::new("adding-submodule");
    let source = bench.repository("sources/lib");
    let app = bench.repository("code/factory-app");
    bench.run_git(
        &app,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            source.to_str().unwrap(),
            "lib",
        ],
    );
    let lib = app.join("lib");
    let git_data = app.join(".git/modules/lib");
    let worktree_path = bench.mac.path().join("code/lib-fix");
    bench.run_git(
        &lib,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "fix",
            worktree_path.to_str().unwrap(),
        ],
    );

    bench.choose(&git_data);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::OfferTop {
            name: name("lib"),
            top: name("lib")
        })
    );
    bench.flow.leave();
    bench.choose(&worktree_path);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::OfferMain {
            name: name("lib-fix"),
            main: name("lib")
        })
    );
    bench.accept();
    assert_eq!(bench.prompt(), None, "accepting the offer adds its folder");
    assert_eq!(bench.names(), ["lib"]);
    assert_eq!(
        bench.flow.view().repositories[0].path,
        lib.to_str().unwrap()
    );
    assert_eq!(bench.stored_names(), ["lib"]);
    bench.choose(&git_data);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::Already { name: name("lib") }),
        "the git data's offer is for the folder now added"
    );
}

#[test]
fn git_data_kept_apart_from_its_folder_and_its_linked_worktrees_are_refused_and_nothing_is_added() {
    let mut bench = Bench::new("adding-apart");
    let code = bench.folder("code");
    bench.run_git(
        &code,
        &[
            "init",
            "--quiet",
            "--separate-git-dir",
            "notes.git",
            "notes",
        ],
    );
    let notes = code.join("notes");
    std::fs::write(notes.join("README.md"), "# Notes\n").unwrap();
    bench.run_git(&notes, &["add", "README.md"]);
    bench.run_git(&notes, &["commit", "--quiet", "-m", "First"]);
    let worktree_path = code.join("notes-fix");
    bench.run_git(
        &notes,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "fix",
            worktree_path.to_str().unwrap(),
        ],
    );
    let before = snapshot(bench.mac.path());

    bench.choose(&worktree_path);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::Refused {
            name: name("notes-fix"),
            reason: Refusal::MainUnrecorded
        })
    );
    bench.accept();
    bench.flow.leave();
    bench.choose(&code.join("notes.git"));
    assert_eq!(
        bench.prompt(),
        Some(Prompt::Refused {
            name: name("notes.git"),
            reason: Refusal::GitDataWithoutFolder
        })
    );
    bench.accept();
    bench.flow.leave();
    assert!(bench.names().is_empty());
    assert!(bench.stored_names().is_empty());
    assert_eq!(
        snapshot(bench.mac.path()),
        before,
        "a refusal wrote something"
    );

    bench.choose(&notes);
    assert_eq!(bench.names(), ["notes"], "the folder itself is added");
}

#[test]
fn with_no_git_several_dropped_folders_or_a_failed_save_nothing_is_added_also_after_a_restart() {
    let mut bench = Bench::new("adding-nothing");
    let top = bench.repository("code/factory-app");
    let notes = bench.folder("code/notes");

    let mut no_git = Bench::new("adding-no-git");
    no_git.tools = Tools::new(
        Search {
            path: Some("".into()),
            usual_places: vec![],
            developer_dir: None,
        },
        Places::new(Some(no_git.home.clone()), vec![no_git.disk.clone()]),
        TIME_LIMIT,
    );
    no_git.choose(&top);
    assert_eq!(no_git.prompt(), Some(Prompt::NoGit));
    no_git.restart();
    assert!(no_git.names().is_empty());

    let job = bench.flow.dropped(vec![top.clone(), notes.clone()]);
    bench.settle(job);
    assert_eq!(bench.prompt(), Some(Prompt::SeveralFolders));
    bench.flow.leave();
    assert!(bench.stored_names().is_empty());

    let newer = format!("{{\"dataVersion\":{},\"data\":{{}}}}", DATA_VERSION + 1);
    std::fs::write(bench.data.path().join(REPOSITORIES_FILE), &newer).unwrap();
    bench.restart();
    bench.choose(&top);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::NotSaved {
            name: name("factory-app")
        })
    );
    assert!(bench.names().is_empty());
    bench.restart();
    assert!(bench.names().is_empty());
    assert_eq!(
        std::fs::read_to_string(bench.data.path().join(REPOSITORIES_FILE)).unwrap(),
        newer
    );
}

#[test]
fn when_the_save_fails_after_git_was_set_up_git_stays_and_adding_again_adds_the_repository() {
    let mut bench = Bench::new("adding-init-not-saved");
    let notes = bench.folder("code/notes");
    bench.choose(&notes);
    let job = bench.flow.accept().expect("setting git up runs as a job");
    std::fs::set_permissions(bench.data.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
    let done = job.run(&bench.tools);
    bench.flow.finish(done);
    std::fs::set_permissions(bench.data.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        bench.prompt(),
        Some(Prompt::GitSetUpNotAdded {
            name: name("notes")
        })
    );
    assert!(notes.join(".git").is_dir(), "git's data stays");
    assert!(bench.names().is_empty());
    bench.restart();
    assert!(bench.names().is_empty());

    bench.choose(&notes);
    assert_eq!(bench.prompt(), None, "it is a git repository now");
    assert_eq!(bench.names(), ["notes"]);
}

#[test]
fn with_repositories_present_a_dropped_folder_adds_nothing() {
    let mut bench = Bench::new("adding-drop-later");
    let first = bench.repository("code/first");
    let second = bench.repository("code/second");
    let job = bench.flow.dropped(vec![first]);
    bench.settle(job);
    assert_eq!(bench.names(), ["first"], "a drop on first run adds");
    assert!(bench.flow.dropped(vec![second]).is_none());
    assert_eq!(bench.prompt(), None);
    assert_eq!(bench.names(), ["first"]);
}

#[test]
fn one_flow_at_a_time_and_cancelling_the_chooser_changes_nothing() {
    let mut bench = Bench::new("adding-one-at-a-time");
    let notes = bench.folder("code/notes");
    assert!(bench.flow.choose());
    assert!(bench.flow.view().choosing);
    assert!(!bench.flow.choose(), "the chooser is already open");
    assert!(bench.flow.chosen(None).is_none());
    assert!(!bench.flow.view().choosing);
    assert_eq!(bench.prompt(), None);

    bench.choose(&notes);
    let offer = bench.prompt();
    assert!(matches!(offer, Some(Prompt::OfferInit { .. })));
    assert!(bench.flow.choose(), "⌘O works while an offer shows");
    assert_eq!(
        bench.prompt(),
        offer,
        "the offer stays while the chooser is open"
    );
    assert!(bench.flow.chosen(None).is_none());
    assert_eq!(bench.prompt(), offer, "cancelling leaves the offer");

    let job = bench.flow.accept();
    assert!(job.is_some());
    assert!(
        !bench.flow.choose(),
        "nothing else starts while git is set up"
    );
    assert!(bench.flow.dropped(vec![notes.clone()]).is_none());
    bench.settle(job);
    assert_eq!(bench.names(), ["notes"]);
}

/// BD-003 criterion 20: a late "didn't open", with no chooser open, changes nothing: no message, and an offer that
/// shows stays with its number.
#[test]
fn a_late_didnt_open_with_no_chooser_open_changes_nothing() {
    let mut bench = Bench::new("adding-late-didnt-open");
    let notes = bench.folder("code/notes");
    let before = serde_json::to_value(bench.flow.view()).unwrap();
    bench.flow.didnt_open();
    assert_eq!(
        serde_json::to_value(bench.flow.view()).unwrap(),
        before,
        "no chooser was open, so nothing shows"
    );

    bench.choose(&notes);
    assert!(matches!(bench.prompt(), Some(Prompt::OfferInit { .. })));
    let before = serde_json::to_value(bench.flow.view()).unwrap();
    bench.flow.didnt_open();
    assert_eq!(
        serde_json::to_value(bench.flow.view()).unwrap(),
        before,
        "the offer stays with its number"
    );
}

/// The list is checked again when a job ends: a folder the list came to hold while its job ran isn't added twice, and
/// the "already" message shows instead.
#[test]
fn a_folder_held_by_the_time_its_job_ends_shows_the_already_message_and_is_not_added_twice() {
    let mut bench = Bench::new("adding-held-at-the-end");
    let other = bench.repository("code/other");
    let top = bench.repository("code/Factory-App");
    bench.choose(&other);
    assert!(bench.flow.choose());
    let job = bench.flow.chosen(Some(top.clone())).expect("a job runs");
    let (first, second) = (job.run(&bench.tools), job.run(&bench.tools));
    bench.flow.finish(first);
    assert_eq!(bench.names(), ["other", "Factory-App"]);
    bench.flow.open(0).unwrap();

    bench.flow.finish(second);
    assert_eq!(bench.names(), ["other", "Factory-App"]);
    assert_eq!(bench.stored_names(), ["other", "Factory-App"]);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::Already {
            name: name("Factory-App")
        })
    );
    assert_eq!(bench.flow.view().open, Some(0));
    bench.flow.open_it().unwrap();
    assert_eq!(bench.flow.view().open, Some(1));
}

/// One flow at a time: while the folder chooser is open, the offer that still shows can't be accepted.
#[test]
fn an_offer_cannot_be_accepted_while_the_folder_chooser_is_open() {
    let mut bench = Bench::new("adding-accept-while-choosing");
    let notes = bench.folder("code/notes");
    bench.choose(&notes);
    let offer = bench.prompt();
    assert!(matches!(offer, Some(Prompt::OfferInit { .. })), "{offer:?}");

    assert!(bench.flow.choose());
    assert!(
        bench.flow.accept().is_none(),
        "the offer was accepted while the chooser was open"
    );
    let view = bench.flow.view();
    assert_eq!(view.busy, None);
    assert_eq!(view.prompt, offer);
    assert!(view.choosing);
    assert!(bench.names().is_empty());
    assert!(!notes.join(".git").exists());

    // Once the chooser closes without a folder, the offer can be accepted again.
    assert!(bench.flow.chosen(None).is_none());
    bench.accept();
    assert_eq!(bench.names(), ["notes"]);
}

/// Criterion 12 through the flow: adding and opening a repository, and setting git up in a folder, run no program that
/// the repository or the user's git settings name, and leave the repository byte for byte unchanged.
#[test]
fn adding_and_opening_runs_nothing_the_repository_or_the_git_settings_name() {
    let mut bench = Bench::new("adding-no-mark");
    let top = bench.repository("code/factory-app");
    let other = bench.repository("code/website");
    let notes = bench.folder("code/notes");
    let src = bench.folder("code/factory-app/src");

    let mark = bench.mac.path().join("mark");
    let marker = bench.mac.path().join("marker");
    std::fs::write(
        &marker,
        format!(
            "#!/bin/sh\necho \"$0 $*\" >> '{}'\ncat >/dev/null 2>&1\nexit 0\n",
            mark.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&marker, std::fs::Permissions::from_mode(0o755)).unwrap();
    let hooks = bench.folder("marking-hooks");
    for hook in [
        "post-checkout",
        "post-index-change",
        "reference-transaction",
        "post-merge",
        "pre-auto-gc",
        "fsmonitor-watchman",
    ] {
        std::fs::copy(&marker, hooks.join(hook)).unwrap();
        std::fs::copy(&marker, top.join(".git").join("hooks").join(hook)).unwrap();
    }
    let marker = marker.to_str().unwrap();
    for (key, value) in [
        ("core.fsmonitor", marker),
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
        bench.run_git(&top, &["config", key, value]);
    }
    std::fs::write(top.join(".gitattributes"), "* filter=mark diff=mark\n").unwrap();
    // The user's own git settings name the marking hooks for every repository.
    std::fs::write(
        bench.home.join(".gitconfig"),
        format!(
            "[core]\n\thooksPath = {}\n\tfsmonitor = {marker}\n\tpager = {marker}\n",
            hooks.display()
        ),
    )
    .unwrap();

    bench.run_git(&top, &["status", "--short"]);
    assert!(
        mark.exists(),
        "the control: git status in this repository leaves the mark"
    );
    std::fs::remove_file(&mark).unwrap();
    let before = snapshot(&top);

    bench.choose(&top);
    bench.choose(&other);
    bench.choose(&src);
    assert_eq!(
        bench.prompt(),
        Some(Prompt::Already {
            name: name("factory-app")
        })
    );
    bench.flow.leave();
    bench.choose(&notes);
    assert!(matches!(bench.prompt(), Some(Prompt::OfferInit { .. })));
    bench.accept();
    bench.flow.open(0).unwrap();

    assert_eq!(bench.names(), ["factory-app", "website", "notes"]);
    assert_eq!(bench.flow.view().open, Some(0));
    assert!(notes.join(".git").is_dir());
    let marks = std::fs::read_to_string(&mark).unwrap_or_default();
    assert!(
        marks.is_empty(),
        "adding, opening or setting git up ran a program the repository or the git settings name:\n{marks}"
    );
    assert_eq!(
        snapshot(&top),
        before,
        "adding or opening changed the repository"
    );
}

/// A git that gives no answer is stopped after the time limit: the job ends with a message, nothing is added, and the
/// folder chooser opens again.
#[test]
fn a_git_that_gives_no_answer_is_stopped_and_adding_can_start_again() {
    let mut bench = Bench::new("adding-git-hangs");
    let notes = bench.folder("code/notes");
    bench.use_git("#!/bin/sh\nsleep 30\n");

    let started = Instant::now();
    bench.choose(&notes);
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "the check waited {:?} for git",
        started.elapsed()
    );
    let view = bench.flow.view();
    assert_eq!(view.busy, None);
    assert!(
        matches!(&view.prompt, Some(Prompt::Failed { name, .. }) if name == "notes"),
        "{:?}",
        view.prompt
    );
    bench.flow.leave();
    assert!(bench.flow.choose(), "the folder chooser opens again");
    assert!(bench.names().is_empty());
}

/// The tests above stop git sooner, so this one holds the app's own limit to the 30 seconds decision 0004 gives.
#[test]
fn the_app_stops_a_git_command_after_30_seconds() {
    assert_eq!(TIME_LIMIT, Duration::from_secs(30));
}

/// The same while git is set up after "Initialize git": the message says git couldn't be set up, and nothing is added.
#[test]
fn a_git_init_that_gives_no_answer_is_stopped_and_nothing_is_added() {
    let mut bench = Bench::new("adding-git-init-hangs");
    let notes = bench.folder("code/notes");
    // The folder is checked with the git on this Mac, at the app's own limit. Setting git up then runs the git below,
    // which passes every command to that git but `init`, which gets no answer.
    bench.choose(&notes);
    assert!(matches!(bench.prompt(), Some(Prompt::OfferInit { .. })));
    let real = Git::find(&Search::this_mac(), None).expect("the tests need git on this Mac");
    bench.use_git(&format!(
        "#!/bin/sh\nfor arg in \"$@\"; do\n  if [ \"$arg\" = init ]; then sleep 30; fi\ndone\nexec '{}' \"$@\"\n",
        real.program().display()
    ));

    let started = Instant::now();
    bench.accept();
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "setting git up waited {:?}",
        started.elapsed()
    );
    let view = bench.flow.view();
    assert_eq!(view.busy, None);
    assert!(
        matches!(&view.prompt, Some(Prompt::InitFailed { name, .. }) if name == "notes"),
        "{:?}",
        view.prompt
    );
    bench.flow.leave();
    assert!(bench.flow.choose(), "the folder chooser opens again");
    assert!(bench.stored_names().is_empty());
}

#[test]
fn opening_another_repository_is_kept_after_a_restart() {
    let mut bench = Bench::new("adding-open");
    let first = bench.repository("code/first");
    let second = bench.repository("code/second");
    bench.choose(&first);
    bench.choose(&second);
    bench.flow.open(0).unwrap();
    assert_eq!(bench.flow.view().open, Some(0));
    bench.restart();
    assert_eq!(bench.flow.view().open, Some(0));
    assert_eq!(bench.names(), ["first", "second"]);
}

/// Each prompt the window shows comes with a number, so the page gives a prompt focus when it shows, the same words
/// again included, and leaves focus where the user moved it while the folder chooser opens and closes.
#[test]
fn a_prompt_keeps_its_number_while_the_folder_chooser_opens_and_closes_and_gets_a_new_one_when_it_shows_again()
 {
    let mut bench = Bench::new("adding-prompt-serial");
    let notes = bench.folder("code/notes");
    bench.choose(&notes);
    assert!(matches!(bench.prompt(), Some(Prompt::OfferInit { .. })));
    let offered = bench.prompt_serial();
    assert!(
        offered.is_u64(),
        "the view has no number for the prompt: {offered}"
    );

    assert!(bench.flow.choose());
    assert_eq!(bench.prompt_serial(), offered, "the folder chooser opened");
    assert!(bench.flow.chosen(None).is_none());
    assert!(matches!(bench.prompt(), Some(Prompt::OfferInit { .. })));
    assert_eq!(bench.prompt_serial(), offered, "the folder chooser closed");

    bench.choose(&notes);
    assert!(matches!(bench.prompt(), Some(Prompt::OfferInit { .. })));
    assert_ne!(
        bench.prompt_serial(),
        offered,
        "the same offer showed again"
    );
}

/// The message for several dropped folders gets a new number each time it shows, so the page gives it focus again.
#[test]
fn several_folders_dropped_twice_show_the_message_with_a_new_number_each_time() {
    let mut bench = Bench::new("adding-several-serial");
    let first = bench.folder("code/first");
    let second = bench.folder("code/second");
    let mut serials = vec![bench.prompt_serial().as_u64().unwrap()];
    for _ in 0..2 {
        assert!(
            bench
                .flow
                .dropped(vec![first.clone(), second.clone()])
                .is_none()
        );
        assert_eq!(bench.prompt(), Some(Prompt::SeveralFolders));
        serials.push(bench.prompt_serial().as_u64().unwrap());
    }
    assert!(
        serials.windows(2).all(|pair| pair[0] < pair[1]),
        "the numbers didn't rise with each message: {serials:?}"
    );
}

#[test]
fn the_view_is_sent_to_the_window_with_these_names() {
    let mut bench = Bench::new("adding-view");
    let top = bench.repository("code/factory-app");
    bench.choose(&top);
    let below = bench.folder("code/factory-app/src");
    bench.choose(&below);
    let view = serde_json::to_value(bench.flow.view()).unwrap();
    assert_eq!(
        view,
        serde_json::json!({
            "repositories": [{
                "path": top,
                "name": "factory-app",
                "colour": "ocean",
                "folder": "found",
                "branch": null,
                "remote": null,
            }],
            "open": 0,
            "busy": null,
            "prompt": { "kind": "already", "name": "factory-app" },
            "promptSerial": 1,
            "choosing": false,
            "removed": null,
        })
    );
    bench.flow.leave();
    let reasons: Vec<_> = [
        Refusal::Bare,
        Refusal::MainBare,
        Refusal::MainGone,
        Refusal::MainAtHomeOrDiskTop,
        Refusal::MainUnrecorded,
        Refusal::GitDataAtHomeOrDiskTop,
        Refusal::GitDataWithoutFolder,
    ]
    .into_iter()
    .map(|reason| serde_json::to_value(reason).unwrap())
    .collect();
    assert_eq!(
        reasons,
        [
            "bare",
            "mainBare",
            "mainGone",
            "mainAtHomeOrDiskTop",
            "mainUnrecorded",
            "gitDataAtHomeOrDiskTop",
            "gitDataWithoutFolder"
        ]
    );
    let busy = Busy {
        name: name("notes"),
        step: BusyStep::SettingUp,
    };
    assert_eq!(
        serde_json::to_value(busy).unwrap(),
        serde_json::json!({ "name": "notes", "step": "settingUp" })
    );
}
