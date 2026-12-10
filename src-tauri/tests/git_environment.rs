//! Checks that git gets nothing from the app's own environment (BD-003, "Nothing from the folder runs"): a `GIT_DIR` or
//! git settings that the app was started with don't reach git, and git always runs with no pager, no file system
//! monitor and no hooks, and with the settings in `SETTINGS`. The app's environment is changed at the start of the one
//! test here, so it has a test binary of its own.

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{TempFolder, snapshot};
use e6_code::adding::{Flow, Prompt, Tools};
use e6_code::folder::Places;
use e6_code::git::{Git, Search, TIME_LIMIT};
use e6_code::repositories::Repositories;

/// What git is run with before what the app asks it, each time.
const PROTECTIONS: &str = " --no-pager -c core.fsmonitor=false -c core.hooksPath=/dev/null ";

/// What git's environment holds each time: no lock that git can do without, no prompt, no trace written, and no
/// object fetched for a partial clone.
const SETTINGS: [&str; 6] = [
    "GIT_OPTIONAL_LOCKS=0",
    "GIT_TERMINAL_PROMPT=0",
    "GIT_TRACE2=0",
    "GIT_TRACE2_EVENT=0",
    "GIT_TRACE2_PERF=0",
    "GIT_NO_LAZY_FETCH=1",
];

/// Makes a repository with one commit at `top`, with a git that gets nothing from this test's environment.
fn repository(git: &Git, home: &Path, top: &Path) {
    std::fs::create_dir_all(top).unwrap();
    std::fs::write(top.join("README.md"), "# A repository\n").unwrap();
    for args in [
        &["init", "--quiet"][..],
        &["add", "README.md"],
        &["commit", "--quiet", "-m", "First"],
    ] {
        let output = Command::new(git.program())
            .args(["-c", "maintenance.auto=false"])
            .args(args)
            .current_dir(top)
            .env_clear()
            .env("HOME", home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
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
}

#[test]
fn git_gets_nothing_from_the_apps_environment_and_runs_with_no_pager_monitor_or_hooks() {
    let mac = TempFolder::new("git-environment");
    let root = std::fs::canonicalize(mac.path()).unwrap();
    let elsewhere = root.join("elsewhere");
    let template = root.join("planted-template");
    let planted: [(&str, String); 7] = [
        ("GIT_DIR", elsewhere.join(".git").display().to_string()),
        ("GIT_WORK_TREE", elsewhere.display().to_string()),
        (
            "GIT_CONFIG_PARAMETERS",
            format!("'init.templatedir'='{}'", template.display()),
        ),
        ("GIT_CONFIG_COUNT", "1".to_owned()),
        ("GIT_CONFIG_KEY_0", "init.defaultBranch".to_owned()),
        ("GIT_CONFIG_VALUE_0", "planted-branch".to_owned()),
        ("E6_CODE_TEST_PLANTED", "1".to_owned()),
    ];
    for (name, value) in &planted {
        // SAFETY: this is the only test in its binary, and it changes the environment before it starts a thread or a
        // program, so nothing reads the environment meanwhile.
        unsafe { std::env::set_var(name, value) };
    }

    for name in ["home", "disk", "bin", "code/notes"] {
        std::fs::create_dir_all(root.join(name)).unwrap();
    }
    std::fs::create_dir_all(&template).unwrap();
    std::fs::write(template.join("planted"), "from the planted template\n").unwrap();
    let home = root.join("home");
    let notes = root.join("code/notes");
    let top = root.join("code/factory-app");
    let real = Git::find(&Search::this_mac(), None).expect("the tests need git on this Mac");
    repository(&real, &home, &elsewhere);
    repository(&real, &home, &top);
    let elsewhere_before = snapshot(&elsewhere);

    // A git that writes down what it was run with, then runs the real one.
    let calls = root.join("git-calls");
    let recorder = root.join("bin/git");
    std::fs::write(
        &recorder,
        format!(
            "#!/bin/sh\n{{ printf 'args:'; printf ' %s' \"$@\"; printf '\\n'; /usr/bin/env; }} >> '{}'\nexec '{}' \"$@\"\n",
            calls.display(),
            real.program().display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&recorder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let tools = Tools::new(
        Search {
            path: Some(root.join("bin").into_os_string()),
            usual_places: vec![],
            developer_dir: None,
        },
        Places::new(Some(home), vec![root.join("disk")]),
        TIME_LIMIT,
    );
    let data = TempFolder::new("git-environment-data");
    let mut flow = Flow::new(Repositories::load(data.path(), false));
    let add = |flow: &mut Flow, folder: &PathBuf| {
        assert!(flow.choose());
        if let Some(job) = flow.chosen(Some(folder.clone())) {
            flow.finish(job.run(&tools));
        }
    };

    add(&mut flow, &notes);
    assert_eq!(
        flow.view().prompt,
        Some(Prompt::OfferInit {
            name: "notes".to_owned()
        }),
        "notes was taken for the repository that GIT_DIR names"
    );
    if let Some(job) = flow.accept() {
        flow.finish(job.run(&tools));
    }
    add(&mut flow, &top);
    let names: Vec<String> = flow
        .view()
        .repositories
        .into_iter()
        .map(|item| item.name)
        .collect();
    assert_eq!(names, ["notes", "factory-app"]);

    assert_eq!(
        snapshot(&elsewhere),
        elsewhere_before,
        "git changed the repository that GIT_DIR names"
    );
    let head = std::fs::read_to_string(notes.join(".git/HEAD")).unwrap();
    assert!(
        !head.contains("planted-branch"),
        "git took GIT_CONFIG_COUNT's branch: {head}"
    );
    assert!(
        !notes.join(".git/planted").exists(),
        "git took GIT_CONFIG_PARAMETERS's template"
    );

    let calls = std::fs::read_to_string(&calls).unwrap();
    // Each run: the line with its arguments, then its environment, a line for each variable.
    let runs: Vec<&str> = calls.split("args:").skip(1).collect();
    for run in &runs {
        let (args, environment) = run.split_once('\n').unwrap_or((run, ""));
        assert!(
            args.starts_with(PROTECTIONS),
            "git ran without{PROTECTIONS}first:{args}"
        );
        for setting in SETTINGS {
            assert!(
                environment.lines().any(|line| line == setting),
                "git ran without {setting}:{args}"
            );
        }
        for line in environment.lines() {
            for (name, _) in &planted {
                assert!(
                    !line.starts_with(&format!("{name}=")),
                    "git got the app's {line}"
                );
            }
        }
    }
    assert!(runs.len() >= 3, "git ran {} times:\n{calls}", runs.len());
}
