//! The coding tools of a running app: its looks, the rows they leave, **Get** and **Sign in**. What it needs from this
//! Mac comes from a `Mac`, which the app makes in `run()` and tests replace.

use std::path::Path;
use std::time::Instant;

use super::actions::{SignInFiles, page};
use super::changeable::Judge;
use super::look::{Looks, Reason, Row, Setup};
use super::view::{self, RowView};
use super::{Runs, Tool};

/// What the coding tools need from this Mac. Each call builds what it gives afresh: the accounts, the skipped folders.
pub trait Mac: Send + Sync {
    /// Gives `using` what a look needs now.
    fn look(&self, using: &mut dyn FnMut(&Setup));
    /// Gives `using` the judge, right before a start.
    fn judge(&self, using: &mut dyn FnMut(&Judge));
    /// Opens a web page in the default browser.
    fn open_page(&self, url: &str);
    /// Opens a file of E6 Code's own in Terminal.
    fn open_in_terminal(&self, file: &Path);
}

pub struct CodingTools {
    looks: Looks,
    mac: Box<dyn Mac>,
    files: SignInFiles,
}

impl CodingTools {
    /// The coding tools, which tell `tell` the rows each time one changes. Removes what an earlier **Sign in** left.
    pub fn new(
        mac: Box<dyn Mac>,
        files: SignInFiles,
        tell: impl Fn(Vec<RowView>) + Send + Sync + 'static,
    ) -> CodingTools {
        files.sweep();
        CodingTools {
            looks: Looks::told(move |rows: &[Row; 5]| tell(view::rows(rows))),
            mac,
            files,
        }
    }

    pub fn rows(&self) -> Vec<RowView> {
        view::rows(&self.looks.rows())
    }

    /// Looks for `reason`, unless a look runs or focus came too soon after the last one. First removes what an
    /// earlier **Sign in** left. Gives whether it looked.
    pub fn look(&self, reason: Reason) -> bool {
        self.files.sweep();
        let asked = Instant::now();
        let mut looked = false;
        self.mac
            .look(&mut |setup| looked = self.looks.run(reason, asked, setup));
        looked
    }

    /// **Get**: opens the tool's own page, and does nothing else.
    pub fn get(&self, tool: Tool) {
        self.mac.open_page(page(tool));
    }

    /// **Sign in**: judges the program that the last look settled again, and when it may start, opens a Terminal
    /// window that runs the tool's own sign-in with it. A program that is refused shows the reason in its row.
    pub fn sign_in(&self, tool: Runs) {
        let mut judged = None;
        self.mac
            .judge(&mut |judge| judged = self.looks.before_start(tool, judge, &[]));
        let Some(Ok((program, cleaned))) = judged else {
            return;
        };
        match self
            .files
            .write(tool, program.start.path(), &cleaned.to_path())
        {
            Ok(file) => self.mac.open_in_terminal(&file),
            Err(err) => eprintln!("E6 Code could not make the file that opens Sign in: {err}"),
        }
    }

    /// As the app quits: removes what **Sign in** left.
    pub fn quit(&self) {
        self.files.sweep();
    }
}

#[cfg(test)]
mod tests {
    use super::{CodingTools, Mac};
    use crate::coding_tools::actions::SignInFiles;
    use crate::coding_tools::changeable::Judge;
    use crate::coding_tools::look::{Reason, Setup};
    use crate::coding_tools::mac::Users;
    use crate::coding_tools::start::Basics;
    use crate::coding_tools::testing::{Below, Folder};
    use crate::coding_tools::view::{RowView, Shown};
    use crate::coding_tools::{Runs, Tool};
    use std::ffi::OsString;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    #[derive(Debug, PartialEq, Eq)]
    enum Opened {
        Page(String),
        Terminal(PathBuf),
    }

    /// A stand-in Mac: a login shell that lists one folder, and what it was asked to open.
    struct Bench {
        top: Arc<Folder>,
        bin: PathBuf,
        opened: Arc<Mutex<Vec<Opened>>>,
        looks: Arc<Mutex<usize>>,
    }

    struct Fake {
        top: Arc<Folder>,
        bin: PathBuf,
        opened: Arc<Mutex<Vec<Opened>>>,
        looks: Arc<Mutex<usize>>,
    }

    impl Fake {
        fn with<T>(&self, using: impl FnOnce(&Setup) -> T) -> T {
            let shell = self.top.path().join("shell");
            let users = Users::this_mac();
            let reader = Below::new(self.top.path());
            let basics = Basics {
                home: self.top.folder("home"),
                user: "e6-test".into(),
                tmpdir: self.top.folder("tmp"),
                lang: "en_US.UTF-8".into(),
                shell: "/bin/zsh".into(),
            };
            let empty = self.top.folder("empty");
            let fallback = OsString::from(&self.bin);
            using(&Setup {
                shell: &shell,
                fallback: &fallback,
                skipped: &[],
                // SAFETY: getuid can't fail.
                user: unsafe { libc::getuid() },
                accounts: &users,
                reader: &reader,
                basics: &basics,
                folder: &empty,
                shell_limit: Duration::from_secs(5),
                tool_limit: Duration::from_secs(10),
            })
        }
    }

    impl Mac for Fake {
        fn look(&self, using: &mut dyn FnMut(&Setup)) {
            *self.looks.lock().unwrap() += 1;
            self.with(|setup| using(setup));
        }

        fn judge(&self, using: &mut dyn FnMut(&Judge)) {
            self.with(|setup| {
                using(&Judge {
                    user: setup.user,
                    accounts: setup.accounts,
                    reader: setup.reader,
                })
            });
        }

        fn open_page(&self, url: &str) {
            self.opened
                .lock()
                .unwrap()
                .push(Opened::Page(url.to_owned()));
        }

        fn open_in_terminal(&self, file: &Path) {
            self.opened
                .lock()
                .unwrap()
                .push(Opened::Terminal(file.to_owned()));
        }
    }

    impl Bench {
        fn new(label: &str) -> Bench {
            let top = Arc::new(Folder::new(label));
            let bin = top.folder("bin");
            write(
                &top.path().join("shell"),
                &format!("PATH='{}'; export PATH\n/bin/sh -c \"$4\"", bin.display()),
            );
            Bench {
                top,
                bin,
                opened: Arc::default(),
                looks: Arc::default(),
            }
        }

        /// A stand-in for Claude Code or Codex whose check ends with `check`.
        fn tool(&self, name: &str, check: i32) -> PathBuf {
            let path = self.bin.join(name);
            write(
                &path,
                &format!("case \"$1\" in --version) echo '1.2.3';; *) exit {check};; esac"),
            );
            path
        }

        fn sign_in_folder(&self) -> PathBuf {
            self.top.path().join("sign-in")
        }

        fn tools(&self, told: &Arc<Mutex<Vec<Vec<RowView>>>>) -> CodingTools {
            let told = Arc::clone(told);
            CodingTools::new(
                Box::new(Fake {
                    top: Arc::clone(&self.top),
                    bin: self.bin.clone(),
                    opened: Arc::clone(&self.opened),
                    looks: Arc::clone(&self.looks),
                }),
                SignInFiles::new(self.sign_in_folder()),
                move |rows| told.lock().unwrap().push(rows),
            )
        }

        fn opened(&self) -> Vec<Opened> {
            std::mem::take(&mut *self.opened.lock().unwrap())
        }
    }

    fn write(path: &Path, body: &str) {
        std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn state(tools: &CodingTools, tool: Tool) -> Shown {
        tools.rows()[tool.index()].state
    }

    #[test]
    fn get_opens_the_tools_page_and_does_nothing_else() {
        let bench = Bench::new("service-get");
        let told = Arc::default();
        let tools = bench.tools(&told);
        tools.get(Tool::Gemini);
        assert_eq!(
            bench.opened(),
            [Opened::Page(
                "https://antigravity.google/docs/getting-started/?tab=cli".into()
            )]
        );
        assert_eq!(*bench.looks.lock().unwrap(), 0);
        assert!(told.lock().unwrap().is_empty());
        assert!(!bench.sign_in_folder().exists());
    }

    #[test]
    fn sign_in_opens_terminal_with_a_file_for_the_settled_program_that_the_next_look_removes() {
        let bench = Bench::new("service-sign-in");
        let codex = bench.tool("codex", 1);
        let told = Arc::default();
        let tools = bench.tools(&told);

        // Before a look settles a program, Sign in opens nothing.
        tools.sign_in(Runs::Codex);
        assert_eq!(bench.opened(), []);

        assert!(tools.look(Reason::AppStart));
        assert_eq!(state(&tools, Tool::Codex), Shown::SignedOut);
        assert_eq!(told.lock().unwrap().last().unwrap(), &tools.rows());
        tools.sign_in(Runs::Codex);
        let opened = bench.opened();
        let [Opened::Terminal(file)] = &opened[..] else {
            panic!("{opened:?}");
        };
        assert!(file.starts_with(bench.sign_in_folder()));
        let text = std::fs::read_to_string(file).unwrap();
        assert!(
            text.contains(&format!("exec '{}' login", codex.display())),
            "{text}"
        );

        // The next look removes it.
        assert!(tools.look(Reason::CheckAgain));
        assert!(!file.exists());

        // A program that others can change by now isn't started, and its row says why.
        std::fs::set_permissions(&bench.bin, std::fs::Permissions::from_mode(0o777)).unwrap();
        tools.sign_in(Runs::Codex);
        assert_eq!(bench.opened(), []);
        assert_eq!(state(&tools, Tool::Codex), Shown::Changeable);
        assert_eq!(told.lock().unwrap().last().unwrap(), &tools.rows());
    }

    #[test]
    fn what_sign_in_left_is_removed_when_the_app_starts_and_quits() {
        let bench = Bench::new("service-sweep");
        let files = SignInFiles::new(bench.sign_in_folder());
        let path = OsString::from("/bin");
        let left = files
            .write(Runs::Codex, Path::new("/bin/echo"), &path)
            .unwrap();
        let told = Arc::default();
        let tools = bench.tools(&told);
        assert!(!left.exists());

        let left = files
            .write(Runs::Codex, Path::new("/bin/echo"), &path)
            .unwrap();
        tools.quit();
        assert!(!left.exists());
    }
}
