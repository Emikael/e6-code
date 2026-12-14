//! The coding tools of a running app: its looks, the rows they leave, **Get** and **Sign in**. What it needs from this
//! Mac comes from a `Mac`, which the app makes in `run()` and tests replace.

use std::ffi::OsString;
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
        self.sign_in_at(tool, Instant::now());
    }

    /// **Sign in**, pressed at `_now`.
    fn sign_in_at(&self, tool: Runs, _now: Instant) {
        let mut judged = None;
        self.mac
            .judge(&mut |judge| judged = self.looks.before_start(tool, judge, &[]));
        let Some(Ok((judged, cleaned))) = judged else {
            return;
        };
        let start: Vec<OsString> = std::iter::once(judged.start.path().as_os_str().to_owned())
            .chain(judged.start.words().iter().cloned())
            .collect();
        match self.files.write(tool, &start, &cleaned.to_path()) {
            Ok(file) => self.mac.open_in_terminal(&file),
            Err(err) => eprintln!("E6 Code could not make the file that opens Sign in: {err}"),
        }
    }

    /// Lets the next focus look at once, as if the last look ended long ago.
    #[cfg(test)]
    pub fn forget_last_look(&self) {
        self.looks.forget_end();
    }

    /// As the app quits: removes what **Sign in** left.
    pub fn quit(&self) {
        self.files.sweep();
    }
}

#[cfg(test)]
mod tests {
    use super::CodingTools;
    use crate::coding_tools::finder::Launch;
    use crate::coding_tools::look::Reason;
    use crate::coding_tools::testing::{Bench, Opened};
    use crate::coding_tools::view::{RowView, Shown};
    use crate::coding_tools::{Runs, Tool};
    use std::ffi::OsString;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    fn tools(bench: &Bench, told: &Arc<Mutex<Vec<Vec<RowView>>>>) -> CodingTools {
        let told = Arc::clone(told);
        CodingTools::new(bench.mac(), bench.files(), move |rows| {
            told.lock().unwrap().push(rows)
        })
    }

    fn state(tools: &CodingTools, tool: Tool) -> Shown {
        tools.rows()[tool.index()].state
    }

    #[test]
    fn get_opens_the_tools_page_and_does_nothing_else() {
        let bench = Bench::new("service-get");
        let told = Arc::default();
        let tools = tools(&bench, &told);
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
        let tools = tools(&bench, &told);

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
            text.contains(&format!(
                "exec -a '/bin/sh' '/bin/sh' '{}' login",
                codex.display()
            )),
            "{text}"
        );

        // The next look removes it.
        assert!(tools.look(Reason::CheckAgain));
        assert!(!file.exists());

        // A program that others can change by now isn't started, and its row says why.
        std::fs::set_permissions(bench.bin(), std::fs::Permissions::from_mode(0o777)).unwrap();
        tools.sign_in(Runs::Codex);
        assert_eq!(bench.opened(), []);
        assert_eq!(state(&tools, Tool::Codex), Shown::Changeable);
        assert_eq!(told.lock().unwrap().last().unwrap(), &tools.rows());
    }

    /// A focus too soon after a look starts none: it asks the Mac for nothing and leaves a Sign in file that Terminal
    /// may not have run yet.
    #[test]
    fn a_look_that_doesnt_start_asks_the_mac_nothing_and_removes_no_sign_in_file() {
        let bench = Bench::new("service-refused");
        bench.tool("codex", 1);
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        assert_eq!(*bench.looks.lock().unwrap(), 1);
        tools.sign_in(Runs::Codex);
        let opened = bench.opened();
        let [Opened::Terminal(file)] = &opened[..] else {
            panic!("{opened:?}");
        };
        assert!(!tools.look(Reason::Focus));
        assert_eq!(*bench.looks.lock().unwrap(), 1);
        assert!(file.exists(), "a refused focus removed the Sign in file");
    }

    #[test]
    fn a_second_sign_in_for_the_same_tool_within_two_seconds_opens_nothing() {
        let bench = Bench::new("service-twice");
        bench.tool("codex", 1);
        bench.tool("claude", 1);
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        let pressed = Instant::now();
        tools.sign_in_at(Runs::Codex, pressed);
        tools.sign_in_at(Runs::Codex, pressed + Duration::from_millis(1900));
        assert_eq!(bench.opened().len(), 1);
        // Another tool isn't held up.
        tools.sign_in_at(Runs::ClaudeCode, pressed + Duration::from_millis(1900));
        assert_eq!(bench.opened().len(), 1);
        tools.sign_in_at(Runs::Codex, pressed + Duration::from_secs(2));
        assert_eq!(bench.opened().len(), 1);
    }

    #[test]
    fn what_sign_in_left_is_removed_when_the_app_starts_and_quits() {
        let bench = Bench::new("service-sweep");
        let files = bench.files();
        let path = OsString::from("/bin");
        let echo = Launch::made("/bin/echo".into(), "echo".into(), Vec::new(), Vec::new());
        let left = files.write(Runs::Codex, &echo, &path).unwrap();
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(!left.exists());

        let left = files.write(Runs::Codex, &echo, &path).unwrap();
        tools.quit();
        assert!(!left.exists());
    }
}
