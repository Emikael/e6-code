//! BD-007 criterion 5, for the app as a whole: a remote address that holds a user name and a token shows as what the
//! header shows and nothing more. The app starts as at launch, with its main window, and its dock reads repositories
//! made with the installed git on a small Mac in a temporary folder: in https, ssh:// and scp-like forms, percent-encoded,
//! and through an `insteadOf` rule in the home folder's git settings whose replacement holds the token. Neither the user
//! name nor the token is then in any event the page gets, in the stored data, or in what the app writes to its standard
//! output and error. The app runs in a child process, a second run of this test program, so that the test reads all
//! it writes.

#[allow(dead_code, reason = "not every test program uses every helper")]
mod common;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::{TempFolder, snapshot};
use e6_code::adding::{Flow, Tools};
use e6_code::dock::{Clock, Dock, MainWindow, REPOSITORIES_EVENT};
use e6_code::folder::Places;
use e6_code::git::{Git, Search, TIME_LIMIT};
use e6_code::repositories::Repositories;
use e6_code::start_dock;
use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri::{Listener, WebviewUrl, WebviewWindowBuilder};

const CHILD_VAR: &str = "E6_CODE_TEST_SECRETS_CHILD";
const DONE: &str = "e6-code-test: the app read every remote";
const WAIT: Duration = Duration::from_secs(30);

/// Every user name in the addresses below starts with the first, and every token with the second. The check reads
/// text without regard to case.
const SECRETS: [&str; 2] = ["e6user", "e6tok"];

/// A repository's remotes as git keeps them: each one's name and address.
type Remotes = &'static [(&'static str, &'static str)];

/// Each repository: its folder's name, its remotes, and what the header shows of its remote.
const REPOSITORIES: [(&str, Remotes, &str); 5] = [
    (
        "one",
        &[
            (
                "upstream",
                "https://e6user-up:e6tok-up@github.com/other/one.git",
            ),
            (
                "origin",
                "https://e6user-one:e6tok-one@github.com/acme/one.git",
            ),
        ],
        "acme/one",
    ),
    (
        "two",
        &[(
            "origin",
            "ssh://e6user-two:e6tok-two@git.example.com:2222/team/two.git",
        )],
        "git.example.com/team/two",
    ),
    (
        "three",
        &[("origin", "e6tok-three@git.example.com:team/three.git")],
        "git.example.com/team/three",
    ),
    (
        "four",
        &[(
            "origin",
            "https://e6user%40corp:e6tok%2Ffour%3A@github.com/acme/four.git",
        )],
        "acme/four",
    ),
    ("five", &[("origin", "gh:acme/five.git")], "acme/five"),
];

/// The rule in the home folder's git settings that turns `gh:` addresses into ones that hold a token.
const INSTEAD_OF: (&str, &str) = (
    "url.https://e6user-five:e6tok-five@github.com/.insteadOf",
    "gh:",
);

/// The child's half: in the test program's second run, the app reads the remotes. It does nothing unless the test
/// below started it.
#[test]
fn the_app_reads_remotes_that_hold_secrets() {
    if std::env::var_os(CHILD_VAR).is_none() {
        return;
    }
    let mac = SmallMac::new();
    let data = TempFolder::new("secrets-data");
    let mut stored = Repositories::load(data.path(), false);
    for (name, remotes, _) in REPOSITORIES {
        let folder = mac.repository(name, remotes);
        stored.add(folder).unwrap();
    }
    stored.open_at(0).unwrap();
    mac.git(
        &mac.home,
        &["config", "--global", INSTEAD_OF.0, INSTEAD_OF.1],
    );
    mac.assert_settings_hold_the_secrets();

    let app = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("the mock app doesn't build");
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let heard = Arc::clone(&events);
    app.listen_any(REPOSITORIES_EVENT, move |event| {
        heard.lock().unwrap().push(event.payload().to_owned());
    });
    let (home, disk) = (mac.home.clone(), mac.disk.clone());
    let tools = move || {
        Tools::new(
            Search::this_mac(),
            Places::new(Some(home.clone()), vec![disk.clone()]),
            TIME_LIMIT,
        )
    };
    let flow = Flow::new(Repositories::load(data.path(), false));
    let dock = Dock::new(flow, MainWindow(app.handle().clone()), tools);
    start_dock(app.handle(), Arc::clone(&dock), Still);
    let _main = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("the mock window doesn't build");

    wait_for(&events, |view| {
        remotes_of(view).iter().all(|remote| !remote.is_empty())
    });
    // Each repository opens in turn, so the header shows each remote.
    for _ in 1..REPOSITORIES.len() {
        dock.menu_item_chosen("next-repository");
    }
    let last = wait_for(&events, |view| view["open"] == REPOSITORIES.len() - 1);

    let events = events.lock().unwrap().clone();
    assert!(!events.is_empty());
    for event in &events {
        assert_no_secret(event, "an event to the page");
    }
    for (file, bytes) in snapshot(data.path()) {
        if let Some(bytes) = bytes {
            assert_no_secret(
                &String::from_utf8_lossy(&bytes),
                &format!("the stored {}", file.display()),
            );
        }
    }
    assert_eq!(
        remotes_of(&last),
        REPOSITORIES.map(|(_, _, shown)| shown.to_owned())
    );
    println!("{DONE}");
}

/// Runs the child's half and reads everything it wrote.
#[test]
fn a_user_name_or_token_in_a_remote_is_never_shown_stored_or_written() {
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "the_app_reads_remotes_that_hold_secrets",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD_VAR, "1")
        .output()
        .expect("cannot start the child test process");
    let written = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "the child failed:\n{written}");
    assert!(
        written.contains(DONE),
        "the child never read the remotes:\n{written}"
    );
    assert_no_secret(&written, "what the app wrote");
}

fn assert_no_secret(text: &str, place: &str) {
    let lower = text.to_lowercase();
    for secret in SECRETS {
        assert!(!lower.contains(secret), "{place} holds {secret:?}: {text}");
    }
}

/// The remote of each repository in a view the page got, or "" for none.
fn remotes_of(view: &serde_json::Value) -> Vec<String> {
    view["repositories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["remote"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// Waits until the page's last event is a view that `wanted` accepts, and returns it.
fn wait_for(
    events: &Mutex<Vec<String>>,
    wanted: impl Fn(&serde_json::Value) -> bool,
) -> serde_json::Value {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(last) = events.lock().unwrap().last() {
            let view: serde_json::Value = serde_json::from_str(last).unwrap();
            if wanted(&view) {
                return view;
            }
        }
        assert!(
            Instant::now() < deadline,
            "the page never got the view; last: {:?}",
            events.lock().unwrap().last()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A clock that stands still: the reads here are the ones at the start and on focus.
struct Still;

impl Clock for Still {
    fn wait(&self, _period: Duration) {
        loop {
            std::thread::park();
        }
    }
}

/// A small Mac in a temporary folder: a home folder, whose git settings the app's git reads, and a disk.
struct SmallMac {
    _folder: TempFolder,
    home: PathBuf,
    disk: PathBuf,
}

impl SmallMac {
    fn new() -> SmallMac {
        let folder = TempFolder::new("secrets-mac");
        for name in ["home", "disk"] {
            std::fs::create_dir(folder.path().join(name)).unwrap();
        }
        let home = std::fs::canonicalize(folder.path().join("home")).unwrap();
        let disk = std::fs::canonicalize(folder.path().join("disk")).unwrap();
        SmallMac {
            _folder: folder,
            home,
            disk,
        }
    }

    /// A repository on the disk with one commit and `remotes`, added in order.
    fn repository(&self, name: &str, remotes: &[(&str, &str)]) -> PathBuf {
        let folder = self.disk.join(name);
        std::fs::create_dir(&folder).unwrap();
        self.git(&folder, &["init", "--quiet", "-b", "main"]);
        self.git(
            &folder,
            &["commit", "--quiet", "--allow-empty", "-m", "First"],
        );
        for (remote, address) in remotes {
            self.git(&folder, &["remote", "add", remote, address]);
        }
        folder
    }

    /// Runs the installed git in `folder` for the setup, with the small Mac's home folder and a fixed author.
    fn git(&self, folder: &Path, args: &[&str]) {
        let git = Git::find(&Search::this_mac(), None).expect("the tests need git on this Mac");
        let output = Command::new(git.program())
            .args(args)
            .current_dir(folder)
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C")
            .env("GIT_CONFIG_NOSYSTEM", "1")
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

    /// The secrets are there to be found: in each repository's settings but five's, and in the home folder's.
    fn assert_settings_hold_the_secrets(&self) {
        let mut settings: Vec<PathBuf> = REPOSITORIES[..4]
            .iter()
            .map(|(name, _, _)| self.disk.join(name).join(".git/config"))
            .collect();
        settings.push(self.home.join(".gitconfig"));
        for file in settings {
            let text = std::fs::read_to_string(&file).unwrap();
            assert!(
                SECRETS.iter().any(|secret| text.contains(secret)),
                "{} holds no secret",
                file.display()
            );
        }
    }
}
