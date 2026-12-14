//! The coding tools of a running app: its looks, the rows they leave, **Get** and **Sign in**. What it needs from this
//! Mac comes from a `Mac`, which the app makes in `run()` and tests replace.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::actions::{SignInFiles, page};
use super::changeable::Judge;
use super::finder::Judged;
use super::folders::Cleaned;
use super::look::{Looks, Reason, Row, Setup};
use super::view::{self, RowView};
use super::{Runs, Tool};

/// What the coding tools need from this Mac. Each call builds what it gives afresh: the accounts, the skipped folders.
pub trait Mac: Send + Sync {
    /// Gives `using` what a look needs now.
    fn look(&self, using: &mut dyn FnMut(&Setup));
    /// Gives `using` the judge and the skipped folders as they are now, right before a start.
    fn judge(&self, using: &mut dyn FnMut(&Judge, &[PathBuf]));
    /// Opens a web page in the default browser.
    fn open_page(&self, url: &str);
    /// Opens a file of E6 Code's own in Terminal.
    fn open_in_terminal(&self, file: &Path);
}

pub struct CodingTools {
    looks: Looks,
    mac: Box<dyn Mac>,
    files: SignInFiles,
    /// Each tool's **Sign in**, in the order of `Runs`.
    pressed: Mutex<[Press; 2]>,
}

/// One tool's **Sign in**.
#[derive(Default)]
struct Press {
    /// A press waits for a look, or judges, right now.
    busy: bool,
    /// When the last press that opened a window was taken, counting the time it waited for a look.
    opened: Option<Instant>,
}

/// How long a second **Sign in** for the same tool is ignored, so that two quick clicks open one Terminal window.
const SIGN_IN_PAUSE: Duration = Duration::from_secs(2);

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
            pressed: Mutex::default(),
        }
    }

    pub fn rows(&self) -> Vec<RowView> {
        view::rows(&self.looks.rows())
    }

    /// Looks for `reason`, unless a look runs or focus came too soon after the last one; such a look asks the Mac
    /// nothing. A look that runs first removes what an earlier **Sign in** left; one that gets no setup removes nothing.
    /// Gives whether it started.
    pub fn look(&self, reason: Reason) -> bool {
        let Some(started) = self.looks.start(reason, Instant::now()) else {
            return false;
        };
        let mut started = Some(started);
        self.mac.look(&mut |setup| {
            if let Some(started) = started.take() {
                // Only a look that runs removes what Sign in left, before the tools answer.
                self.files.sweep();
                started.run(setup);
            }
        });
        true
    }

    /// **Get**: opens the tool's own page, and does nothing else.
    pub fn get(&self, tool: Tool) {
        self.mac.open_page(page(tool));
    }

    /// **Sign in**: waits for a look that runs to end, then judges the program that the last look settled again, and
    /// when it may start, opens a Terminal window that runs the tool's own sign-in with it. A program that is refused
    /// shows the reason in its row.
    pub fn sign_in(&self, tool: Runs) {
        self.sign_in_at(tool, Instant::now());
    }

    /// **Sign in**, pressed at `now`. A press for the same tool while another waits or judges does nothing, and so does
    /// one within two seconds of a window opening.
    fn sign_in_at(&self, tool: Runs, now: Instant) {
        let began = Instant::now();
        {
            let mut pressed = self.pressed();
            let press = &mut pressed[tool as usize];
            if press.busy
                || press
                    .opened
                    .is_some_and(|opened| now.saturating_duration_since(opened) < SIGN_IN_PAUSE)
            {
                return;
            }
            press.busy = true;
        }
        let _busy = Busy { tools: self, tool };
        let Some((judged, cleaned)) = self.judged(tool) else {
            return;
        };
        match self.files.write(tool, &judged.start, &cleaned.to_path()) {
            Ok(file) => {
                self.mac.open_in_terminal(&file);
                // The time of the opening, on the clock of `now`: after any wait for a look and the judgement.
                self.pressed()[tool as usize].opened = Some(now + began.elapsed());
            }
            Err(err) => eprintln!("E6 Code could not make the file that opens Sign in: {err}"),
        }
    }

    /// The program that the last look settled for `tool`, judged after any look that runs. A look that starts while
    /// the program is judged is waited for in turn. A look ends within its limits for the login shell and the tools, so
    /// the wait is bounded.
    fn judged(&self, tool: Runs) -> Option<(Judged, Cleaned)> {
        loop {
            // Waited for outside the Mac's judgement, so that the skipped folders are read after the look.
            let idle = self.looks.when_idle();
            let mut judged = None;
            self.mac.judge(&mut |judge, skipped| {
                judged = self.looks.before_start(tool, judge, skipped)
            });
            match judged {
                Some(judged) => return judged.ok(),
                None if self.looks.ran_since(&idle) => continue,
                None => return None,
            }
        }
    }

    fn pressed(&self) -> std::sync::MutexGuard<'_, [Press; 2]> {
        self.pressed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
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

/// A press that waits or judges: the next press for the tool may come once it is dropped.
struct Busy<'a> {
    tools: &'a CodingTools,
    tool: Runs,
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.tools.pressed()[self.tool as usize].busy = false;
    }
}

#[cfg(test)]
mod tests {
    use super::CodingTools;
    use crate::coding_tools::finder::Launch;
    use crate::coding_tools::look::{Reason, SHELL_LIMIT, Started, TOOL_LIMIT};
    use crate::coding_tools::testing::{Bench, Opened, fifo, free_fifo};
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

    /// Security's M2 on `4675bed`: a tool whose interpreter is a FIFO holds up neither a look, which ends within its
    /// limits, nor Sign in, which judges the program again after it and opens nothing.
    #[test]
    fn a_fifo_interpreter_holds_up_neither_a_look_nor_sign_in() {
        let bench = Bench::new("service-fifo");
        let pipe = bench.bin().join("pipe");
        fifo(&pipe);
        let codex = bench.bin().join("codex");
        std::fs::write(&codex, format!("#!{}\n", pipe.display())).unwrap();
        std::fs::set_permissions(&codex, std::fs::Permissions::from_mode(0o755)).unwrap();
        let told = Arc::default();
        let tools = tools(&bench, &told);
        let (sent, got) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let looked = tools.look(Reason::AppStart);
            tools.sign_in_at(Runs::Codex, Instant::now());
            drop(sent.send((looked, state(&tools, Tool::Codex))));
        });
        let ended = got.recv_timeout(SHELL_LIMIT + TOOL_LIMIT);
        if ended.is_err() {
            free_fifo(&pipe);
        }
        assert_eq!(ended, Ok((true, Shown::Changeable)));
        assert_eq!(bench.opened(), []);
    }

    #[test]
    fn sign_in_opens_terminal_with_a_file_for_the_settled_program_that_the_next_look_removes() {
        let bench = Bench::new("service-sign-in");
        let codex = bench.tool("codex", 1);
        let told = Arc::default();
        let tools = tools(&bench, &told);

        // Before a look settles a program, Sign in opens nothing. Presses come seconds apart, as two quick ones open
        // one window.
        let pressed = Instant::now();
        tools.sign_in_at(Runs::Codex, pressed);
        assert_eq!(bench.opened(), []);

        assert!(tools.look(Reason::AppStart));
        assert_eq!(state(&tools, Tool::Codex), Shown::SignedOut);
        assert_eq!(told.lock().unwrap().last().unwrap(), &tools.rows());
        tools.sign_in_at(Runs::Codex, pressed + Duration::from_secs(3));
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
        tools.sign_in_at(Runs::Codex, pressed + Duration::from_secs(6));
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

    /// The real Mac gives no setup when it can't make its empty folder: Check again then leaves the rows as they were,
    /// and the next look still starts.
    #[test]
    fn a_look_that_gets_no_setup_leaves_the_rows_and_lets_the_next_look_start() {
        let bench = Bench::new("service-no-setup");
        bench.tool("codex", 1);
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        let settled = tools.rows();
        assert_eq!(state(&tools, Tool::Codex), Shown::SignedOut);
        let times_told = told.lock().unwrap().len();

        *bench.gives_no_setup.lock().unwrap() = true;
        tools.look(Reason::CheckAgain);
        assert_eq!(tools.rows(), settled);
        assert_eq!(told.lock().unwrap().len(), times_told);

        *bench.gives_no_setup.lock().unwrap() = false;
        assert!(tools.look(Reason::CheckAgain));
        assert_eq!(*bench.looks.lock().unwrap(), 3);
        assert_eq!(state(&tools, Tool::Codex), Shown::SignedOut);
    }

    /// A look that gets no setup runs nothing, so it removes no Sign in file either.
    #[test]
    fn a_look_that_gets_no_setup_removes_no_sign_in_file() {
        let bench = Bench::new("service-no-setup-sweep");
        bench.tool("codex", 1);
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        let echo = Launch::made("/bin/echo".into(), "echo".into(), Vec::new(), Vec::new());
        let left = bench
            .files()
            .write(Runs::Codex, &echo, &OsString::from("/bin"))
            .unwrap();
        *bench.gives_no_setup.lock().unwrap() = true;
        tools.look(Reason::CheckAgain);
        assert_eq!(*bench.looks.lock().unwrap(), 2);
        assert!(
            left.exists(),
            "a look with no setup removed the Sign in file"
        );
    }

    /// The sweep comes before the look runs: a file that Sign in writes while the tools answer is kept for Terminal.
    #[test]
    fn a_sign_in_file_written_while_a_look_runs_is_kept() {
        let bench = Bench::new("service-during");
        let during = bench.sign_in_folder().join("during.command");
        let codex = bench.bin().join("codex");
        std::fs::write(
            &codex,
            format!(
                "#!/bin/sh\ncase \"$1\" in --version) : > '{}'; echo '1.2.3';; *) exit 1;; esac\n",
                during.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&codex, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::create_dir(bench.sign_in_folder()).unwrap();
        std::fs::set_permissions(
            bench.sign_in_folder(),
            std::fs::Permissions::from_mode(0o700),
        )
        .unwrap();
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        assert_eq!(state(&tools, Tool::Codex), Shown::SignedOut);
        assert!(
            during.exists(),
            "the look removed a file written while it ran"
        );
    }

    /// A repository added after the look counts at Sign in: a program inside it isn't started.
    #[test]
    fn sign_in_refuses_a_program_inside_a_repository_added_after_the_look() {
        let bench = Bench::new("service-added");
        bench.tool("codex", 1);
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        assert_eq!(state(&tools, Tool::Codex), Shown::SignedOut);
        bench.skipped.lock().unwrap().push(bench.bin().to_owned());
        tools.sign_in(Runs::Codex);
        assert_eq!(bench.opened(), []);
        assert_ne!(state(&tools, Tool::Codex), Shown::SignedOut);
    }

    /// Runs a look that a test started and held, with the stand-in Mac's setup.
    fn run_held(tools: &CodingTools, started: Started) {
        let mut started = Some(started);
        tools.mac.look(&mut |setup| {
            if let Some(started) = started.take() {
                started.run(setup);
            }
        });
    }

    /// How long a test lets a press that should wait run before it looks.
    const SETTLE: Duration = Duration::from_millis(300);

    /// A press while a look runs waits for that look to end, then opens the program that the look settled.
    #[test]
    fn sign_in_while_a_look_runs_waits_for_it_and_opens_the_program_it_settled() {
        let bench = Bench::new("service-running-start");
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        assert_eq!(state(&tools, Tool::Codex), Shown::NotFound);
        let running = tools
            .looks
            .start(Reason::CheckAgain, Instant::now())
            .unwrap();
        let codex = bench.tool("codex", 1);
        std::thread::scope(|scope| {
            let press = scope.spawn(|| tools.sign_in(Runs::Codex));
            std::thread::sleep(SETTLE);
            assert!(!press.is_finished(), "Sign in didn't wait for the look");
            assert_eq!(bench.opened(), []);
            run_held(&tools, running);
            press.join().unwrap();
        });
        let opened = bench.opened();
        let [Opened::Terminal(file)] = &opened[..] else {
            panic!("{opened:?}");
        };
        let text = std::fs::read_to_string(file).unwrap();
        assert!(text.contains(&codex.display().to_string()), "{text}");
    }

    /// A press while a look runs leaves the row to that look, then shows why the program that look settled is refused.
    #[test]
    fn sign_in_while_a_look_runs_leaves_the_row_to_it_then_shows_the_refusal() {
        let bench = Bench::new("service-running-row");
        bench.tool("codex", 1);
        let told: Arc<Mutex<Vec<Vec<RowView>>>> = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        let running = tools
            .looks
            .start(Reason::CheckAgain, Instant::now())
            .unwrap();
        let rows = tools.rows();
        let times_told = told.lock().unwrap().len();
        std::fs::set_permissions(bench.bin(), std::fs::Permissions::from_mode(0o777)).unwrap();
        std::thread::scope(|scope| {
            let press = scope.spawn(|| tools.sign_in(Runs::Codex));
            std::thread::sleep(SETTLE);
            assert!(!press.is_finished(), "Sign in didn't wait for the look");
            assert_eq!(tools.rows(), rows);
            assert_eq!(told.lock().unwrap().len(), times_told);
            run_held(&tools, running);
            press.join().unwrap();
        });
        assert_eq!(bench.opened(), []);
        assert_eq!(state(&tools, Tool::Codex), Shown::Changeable);
        assert_eq!(told.lock().unwrap().last().unwrap(), &tools.rows());
    }

    /// A whole look that starts and ends while Sign in judges the program may settle another one: Sign in judges again,
    /// and opens the program that look settled.
    #[test]
    fn a_look_that_runs_inside_sign_ins_judgement_is_judged_again_and_its_program_opens() {
        let bench = Bench::new("service-look-in-judgement");
        let first = bench.tool("codex", 1);
        let told = Arc::default();
        let tools = Arc::new(tools(&bench, &told));
        assert!(tools.look(Reason::AppStart));
        assert_eq!(state(&tools, Tool::Codex), Shown::SignedOut);

        // From the next look on, the shell finds another Codex first. That look runs inside the judgement.
        let other = bench.first_on_path("other");
        let second = bench.tool_in(&other, "codex", 1);
        let racing = Arc::clone(&tools);
        *bench.during_judge.lock().unwrap() = Some(Box::new(move |setup| {
            assert!(racing.looks.run(Reason::CheckAgain, Instant::now(), setup));
        }));
        tools.sign_in(Runs::Codex);
        assert!(
            bench.during_judge.lock().unwrap().is_none(),
            "nothing was judged"
        );

        let opened = bench.opened();
        let [Opened::Terminal(file)] = &opened[..] else {
            panic!("{opened:?}");
        };
        let text = std::fs::read_to_string(file).unwrap();
        assert!(
            text.contains(&format!("'{}' login", second.display())),
            "{text}"
        );
        assert!(!text.contains(&first.display().to_string()), "{text}");
    }

    /// A press that opens no window doesn't hold up the next one: a retry right after a look, or after the refusal is
    /// mended, opens the window.
    #[test]
    fn a_sign_in_that_opens_nothing_lets_a_retry_right_after_it_open_the_window() {
        let bench = Bench::new("service-retry");
        bench.tool("codex", 1);
        let told = Arc::default();
        let tools = tools(&bench, &told);
        let pressed = Instant::now();
        tools.sign_in_at(Runs::Codex, pressed);
        assert_eq!(bench.opened(), []);
        assert!(tools.look(Reason::AppStart));
        tools.sign_in_at(Runs::Codex, pressed + Duration::from_millis(500));
        assert_eq!(bench.opened().len(), 1);

        let later = pressed + Duration::from_secs(5);
        std::fs::set_permissions(bench.bin(), std::fs::Permissions::from_mode(0o777)).unwrap();
        tools.sign_in_at(Runs::Codex, later);
        assert_eq!(bench.opened(), []);
        std::fs::set_permissions(bench.bin(), std::fs::Permissions::from_mode(0o755)).unwrap();
        tools.sign_in_at(Runs::Codex, later + Duration::from_millis(500));
        assert_eq!(bench.opened().len(), 1);
    }

    /// A second press while the first still waits for a look opens no second window, however much later it comes.
    #[test]
    fn a_second_sign_in_while_the_first_waits_opens_no_second_window() {
        let bench = Bench::new("service-busy");
        bench.tool("codex", 1);
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        let running = tools
            .looks
            .start(Reason::CheckAgain, Instant::now())
            .unwrap();
        std::thread::scope(|scope| {
            let first = scope.spawn(|| tools.sign_in(Runs::Codex));
            std::thread::sleep(SETTLE);
            let second = scope.spawn(|| {
                tools.sign_in_at(Runs::Codex, Instant::now() + Duration::from_secs(3));
            });
            std::thread::sleep(SETTLE);
            assert!(second.is_finished(), "the second press waited too");
            run_held(&tools, running);
            first.join().unwrap();
            second.join().unwrap();
        });
        assert_eq!(bench.opened().len(), 1);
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
        // The two seconds count from the window opening, which comes after the press.
        let opened = pressed + pressed.elapsed();
        tools.sign_in_at(Runs::Codex, pressed + Duration::from_millis(1900));
        assert_eq!(bench.opened().len(), 1);
        // Another tool isn't held up.
        tools.sign_in_at(Runs::ClaudeCode, pressed + Duration::from_millis(1900));
        assert_eq!(bench.opened().len(), 1);
        tools.sign_in_at(Runs::Codex, opened + Duration::from_secs(2));
        assert_eq!(bench.opened().len(), 1);
    }

    /// A judgement that takes a while doesn't shorten the pause: it counts from the window opening.
    #[test]
    fn the_two_seconds_after_a_sign_in_count_from_the_window_opening() {
        let bench = Bench::new("service-pause-from-opening");
        bench.tool("codex", 1);
        let told = Arc::default();
        let tools = tools(&bench, &told);
        assert!(tools.look(Reason::AppStart));
        *bench.during_judge.lock().unwrap() = Some(Box::new(|_| {
            std::thread::sleep(Duration::from_millis(1500));
        }));
        let pressed = Instant::now();
        tools.sign_in_at(Runs::Codex, pressed);
        let opened = pressed + pressed.elapsed();
        assert_eq!(bench.opened().len(), 1);
        tools.sign_in_at(Runs::Codex, opened + Duration::from_millis(1500));
        assert_eq!(bench.opened(), []);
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
