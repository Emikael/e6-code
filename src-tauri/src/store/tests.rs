//! Stops a save part way, as a crash or a forced quit would, then reads what is left.
//!
//! The test runs this test program again as a child process that runs only `save_until_stopped`. The child saves new
//! data and, at the step of the save it was given, prints a line and waits. The test then kills it, so the save never
//! finishes, and reads the stored file. Data in the system's file cache survives a killed process, so this proves the
//! save against a crash or a forced quit. A power loss can also drop what is still in that cache; the save syncs its
//! data to the disk before the stored file holds it, and no test here cuts the power.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::{Found, SET_ASIDE_FOLDER, Step, Store};

/// The folder the child saves in.
const FOLDER_VAR: &str = "E6_CODE_TEST_SAVE_FOLDER";
/// The step the child stops at.
const STOP_VAR: &str = "E6_CODE_TEST_SAVE_STOP";
/// The start of the line the child prints when it has stopped.
const STOPPED: &str = "e6-code-test: save stopped at";

const NAME: &str = "note.json";
const STEPS: [Step; 4] = [
    Step::PartWritten,
    Step::Written,
    Step::Synced,
    Step::Replaced,
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Note {
    text: String,
}

fn note(text: &str) -> Note {
    Note {
        text: text.to_owned(),
    }
}

/// A new, empty folder under the system's temporary folder, removed when dropped.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> TempFolder {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "e6-code-test-store-save-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path)
            .unwrap_or_else(|err| panic!("cannot create {}: {err}", path.display()));
        TempFolder(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_save_stopped_at_any_step_leaves_the_data_from_before_or_after_it() {
    let mut failures = Vec::new();
    for before in [None, Some(note("before"))] {
        for step in STEPS {
            let temp = TempFolder::new();
            let folder = temp.path();
            if let Some(before) = &before {
                let (store, _) = Store::open::<Note>(folder, NAME);
                assert!(store.save(before).unwrap());
            }

            stop_a_save(folder, step);

            let case = format!("stopped at {step:?}, with {before:?} stored before");
            let (store, found) = Store::open::<Note>(folder, NAME);
            let from_before = match &before {
                Some(before) => Found::Data(before.clone()),
                None => Found::Nothing,
            };
            if found != from_before && found != Found::Data(note("after")) {
                failures.push(format!("{case}: read {found:?}"));
                continue;
            }
            if folder.join(SET_ASIDE_FOLDER).exists() {
                failures.push(format!("{case}: something was set aside"));
            }
            assert!(store.save(&note("next")).unwrap(), "{case}");
            assert_eq!(
                Store::open::<Note>(folder, NAME).1,
                Found::Data(note("next")),
                "{case}: the next save"
            );
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// Runs `save_until_stopped` in a child process that stops at `step`, waits until it has, then kills it.
fn stop_a_save(folder: &Path, step: Step) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "store::tests::save_until_stopped",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(FOLDER_VAR, folder)
        .env(STOP_VAR, format!("{step:?}"))
        .stdout(Stdio::piped())
        .spawn()
        .expect("cannot start the child test process");
    let stdout = child.stdout.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        // The test runner prints the test's name on the same line, before the child's own output.
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(start) = line.find(STOPPED) {
                let _ = sender.send(line[start..].to_owned());
            }
        }
    });
    let stopped = receiver.recv_timeout(Duration::from_secs(60));
    // On Unix this sends SIGKILL: the child gets no chance to finish or clean up.
    let _ = child.kill();
    let status = child.wait().unwrap();
    let line = stopped
        .unwrap_or_else(|err| panic!("the child never stopped at {step:?} ({err}, {status})"));
    assert_eq!(line, format!("{STOPPED} {step:?}"));
}

/// The child's half of the test above. It does nothing unless that test started it.
#[test]
fn save_until_stopped() {
    let (Ok(folder), Ok(stop)) = (std::env::var(FOLDER_VAR), std::env::var(STOP_VAR)) else {
        return;
    };
    let (store, _) = Store::open::<Note>(Path::new(&folder), NAME);
    store
        .save_with(&note("after"), &mut |step| {
            if format!("{step:?}") == stop {
                println!("{STOPPED} {step:?}");
                std::io::stdout().flush().unwrap();
                loop {
                    std::thread::sleep(Duration::from_secs(3600));
                }
            }
        })
        .unwrap();
    panic!("the save never reached {stop}");
}
