//! Checks that one copy of the app runs at a time for a data folder. The copy that runs first is a child process, a
//! second run of this test program, because a process never blocks itself. Each test keeps its data in a temporary
//! folder it creates, which stands for the app's data folder.

#[allow(dead_code, reason = "not every test program uses every helper")]
mod common;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use common::TempFolder;
use e6_code::one_copy::{Claim, LOCK_FILE, claim};
use e6_code::session::{self, DEV_IDENTIFIER};

const FOLDER_VAR: &str = "E6_CODE_TEST_ONE_COPY_FOLDER";
const ANSWER_DELAY_VAR: &str = "E6_CODE_TEST_ONE_COPY_ANSWER_DELAY_MS";
const HOLDING: &str = "e6-code-test: the first copy holds the claim";
const NOT_FIRST: &str = "e6-code-test: another copy holds the claim";
const SHOWN: &str = "e6-code-test: the first copy was asked for its window";
const WAIT: Duration = Duration::from_secs(20);

/// The copy that runs first, in a child process, until it is killed.
struct FirstCopyProcess {
    child: Child,
    said: Receiver<&'static str>,
}

impl FirstCopyProcess {
    fn start(folder: &Path) -> FirstCopyProcess {
        FirstCopyProcess::start_answering_after(folder, Duration::ZERO)
    }

    /// Starts a copy that waits for `delay` after it has the claim before it answers later copies, as the app does
    /// while it sets up its window.
    fn start_answering_after(folder: &Path, delay: Duration) -> FirstCopyProcess {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "a_first_copy_until_killed",
                "--exact",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(FOLDER_VAR, folder)
            .env(ANSWER_DELAY_VAR, delay.as_millis().to_string())
            .stdout(Stdio::piped())
            .spawn()
            .expect("cannot start the child test process");
        let stdout = child.stdout.take().unwrap();
        let (sender, said) = mpsc::channel();
        std::thread::spawn(move || {
            // The test runner prints the test's name on the same line, before the child's own output.
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                for marker in [HOLDING, NOT_FIRST, SHOWN] {
                    if line.contains(marker) {
                        let _ = sender.send(marker);
                    }
                }
            }
        });
        let copy = FirstCopyProcess { child, said };
        copy.expect(HOLDING);
        copy
    }

    fn expect(&self, marker: &str) {
        match self.said.recv_timeout(WAIT) {
            Ok(said) => assert_eq!(said, marker),
            Err(err) => panic!("the first copy never said {marker:?} ({err})"),
        }
    }

    /// Checks that the copy says nothing for `time`: no later copy asked it for its window.
    fn expect_silence_for(&self, time: Duration, copy: &str) {
        if let Ok(said) = self.said.recv_timeout(time) {
            panic!("{copy} should not have been reached, but it said {said:?}");
        }
    }

    /// Stops the copy with SIGKILL, as a crash or a forced quit would: it gets no chance to clean up.
    fn kill(mut self) {
        self.stop();
    }

    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for FirstCopyProcess {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The first copy's half of the tests below, in a child process. It does nothing unless one of them started it.
#[test]
fn a_first_copy_until_killed() {
    let Ok(folder) = std::env::var(FOLDER_VAR) else {
        return;
    };
    let delay = std::env::var(ANSWER_DELAY_VAR).unwrap().parse().unwrap();
    let Claim::First(mut first) = claim(Path::new(&folder)).unwrap() else {
        say(NOT_FIRST);
        return;
    };
    say(HOLDING);
    std::thread::sleep(Duration::from_millis(delay));
    first.answer(|| say(SHOWN)).unwrap();
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}

fn say(marker: &str) {
    println!("{marker}");
    std::io::stdout().flush().unwrap();
}

/// The data folder, inside a new temporary folder. It doesn't exist yet: the first start makes it.
fn data_folder(temp: &TempFolder) -> PathBuf {
    temp.path().join("data")
}

/// What a write would change in an entry of a folder: its kind and permissions, size, and times of change.
#[derive(Debug, PartialEq)]
struct Entry {
    mode: u32,
    len: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

/// Every entry under `folder`, by path relative to it.
fn listing(folder: &Path) -> BTreeMap<PathBuf, Entry> {
    let mut found = BTreeMap::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let meta = std::fs::symlink_metadata(&path).unwrap();
            if meta.is_dir() {
                pending.push(path.clone());
            }
            let entry = Entry {
                mode: meta.mode(),
                len: meta.len(),
                modified: (meta.mtime(), meta.mtime_nsec()),
                changed: (meta.ctime(), meta.ctime_nsec()),
            };
            found.insert(path.strip_prefix(folder).unwrap().to_path_buf(), entry);
        }
    }
    found
}

#[test]
fn the_first_copy_writes_only_its_lock_file_in_its_own_folder() {
    let temp = TempFolder::new("one-copy");
    let folder = data_folder(&temp);
    let lock = Path::new("data").join(LOCK_FILE);

    let claimed = claim(&folder).unwrap();

    assert!(matches!(claimed, Claim::First(_)), "{claimed:?}");
    let after = listing(temp.path());
    assert_eq!(after.keys().collect::<Vec<_>>(), [Path::new("data"), &lock]);
    assert_eq!(after[&lock].len, 0);
}

#[test]
fn the_first_copy_starts_answering_only_once() {
    let temp = TempFolder::new("one-copy");
    let Claim::First(mut first) = claim(&data_folder(&temp)).unwrap() else {
        panic!("another copy holds a new folder");
    };

    first.answer(|| {}).unwrap();
    assert!(first.answer(|| {}).is_err());
}

#[test]
fn a_second_copy_brings_the_first_window_to_the_front_and_writes_nothing() {
    let temp = TempFolder::new("one-copy");
    let folder = data_folder(&temp);
    let first = FirstCopyProcess::start(&folder);
    let before = listing(temp.path());

    let claimed = claim(&folder).unwrap();

    assert!(
        matches!(claimed, Claim::Running { asked: Ok(()) }),
        "{claimed:?}"
    );
    first.expect(SHOWN);
    assert_eq!(listing(temp.path()), before);
}

#[test]
fn a_second_copy_that_starts_while_the_first_sets_up_is_still_answered() {
    let temp = TempFolder::new("one-copy");
    let folder = data_folder(&temp);
    let first = FirstCopyProcess::start_answering_after(&folder, Duration::from_secs(1));

    let claimed = claim(&folder).unwrap();

    assert!(
        matches!(claimed, Claim::Running { asked: Ok(()) }),
        "{claimed:?}"
    );
    first.expect(SHOWN);
}

#[test]
fn a_copy_stopped_by_force_leaves_nothing_that_blocks_the_next_start() {
    let temp = TempFolder::new("one-copy");
    let folder = data_folder(&temp);
    FirstCopyProcess::start(&folder).kill();

    let claimed = claim(&folder).unwrap();
    assert!(matches!(claimed, Claim::First(_)), "{claimed:?}");
    drop(claimed);

    // The next copy to run first is reached as usual.
    let next = FirstCopyProcess::start(&folder);
    let claimed = claim(&folder).unwrap();
    assert!(
        matches!(claimed, Claim::Running { asked: Ok(()) }),
        "{claimed:?}"
    );
    next.expect(SHOWN);
}

#[test]
fn a_copy_in_a_folder_with_a_long_path_is_reached() {
    let temp = TempFolder::new("one-copy");
    let folder = temp
        .path()
        .join("a-folder-name-that-makes-the-path-long-".repeat(3))
        .join("data");
    // Longer than the 104 bytes a Unix socket's path may have on macOS.
    assert!(folder.join(LOCK_FILE).as_os_str().len() > 104);
    let first = FirstCopyProcess::start(&folder);

    let claimed = claim(&folder).unwrap();

    assert!(
        matches!(claimed, Claim::Running { asked: Ok(()) }),
        "{claimed:?}"
    );
    first.expect(SHOWN);
}

#[test]
fn a_lock_that_names_no_process_is_never_signalled() {
    let temp = TempFolder::new("one-copy");
    let folder = data_folder(&temp);
    std::fs::create_dir(&folder).unwrap();
    // A lock taken with flock(2), by another program, blocks the claim but doesn't say which process holds it.
    let lock = File::create(folder.join(LOCK_FILE)).unwrap();
    lock.try_lock().unwrap();

    let claimed = claim(&folder).unwrap();

    assert!(
        matches!(claimed, Claim::Running { asked: Err(_) }),
        "{claimed:?}"
    );
}

#[test]
fn a_data_folder_that_cannot_be_made_is_an_error() {
    let temp = TempFolder::new("one-copy");
    let folder = data_folder(&temp);
    std::fs::write(&folder, b"a file where the folder goes").unwrap();

    assert!(claim(&folder).is_err());
}

/// The identifier of the app `cargo build` makes, from its configuration.
fn identifier() -> String {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    config["identifier"].as_str().unwrap().to_owned()
}

/// Runs the app's program with `home` as its home folder, until it ends or `WAIT` passes. Returns how it ended, if it
/// did, and what it wrote to its standard error.
fn run_app(home: &Path) -> (Option<ExitStatus>, String) {
    let mut app = Command::new(env!("CARGO_BIN_EXE_e6-code"))
        .env("HOME", home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("cannot start the app");
    let mut stderr = app.stderr.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });
    let deadline = Instant::now() + WAIT;
    let status = loop {
        if let Some(status) = app.try_wait().unwrap() {
            break Some(status);
        }
        if Instant::now() > deadline {
            let _ = app.kill();
            let _ = app.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    (status, reader.join().unwrap())
}

/// `cargo test` makes a debug build of the app's program, and runs it directly, outside any app bundle. A debug build
/// is a development run, so it uses the development folder, never a release build's. A copy holds each folder, so the
/// program finds its folder taken whichever one it uses, and quits without opening a window.
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "`cargo test --release` makes a release build of the app"
)]
fn a_debug_build_started_again_brings_the_development_window_to_the_front_and_quits_without_writing()
 {
    let temp = TempFolder::new("one-copy");
    let home = temp.path().join("home");
    let release = FirstCopyProcess::start(&session::data_folder(&home, &identifier()));
    let development = FirstCopyProcess::start(&session::data_folder(&home, DEV_IDENTIFIER));
    let before = listing(temp.path());

    let (status, errors) = run_app(&home);

    assert!(
        status.is_some_and(|status| status.success()),
        "the app ended with {status:?} and wrote: {errors}"
    );
    release.expect_silence_for(Duration::from_secs(2), "the release build's copy");
    development.expect(SHOWN);
    assert_eq!(listing(temp.path()), before);
}
