//! A look: which tools are on this Mac, and what Claude Code and Codex answer (BD-009, "When the app looks").

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::changeable::{Accounts, Changeable, Judge, Reader};
use super::finder::{Blocked, Judged, Program, find, may_start};
use super::folders::{Cleaned, Searched, Skipped};
use super::login_shell;
use super::start::{self, Answer, Basics, SignedIn, Start};
use super::{Runs, Tool};

/// How long the login shell may take to answer.
pub const SHELL_LIMIT: Duration = Duration::from_secs(5);

/// How long Claude Code or Codex may take to answer both questions.
pub const TOOL_LIMIT: Duration = Duration::from_secs(10);

/// How long after the end of a look the window's focus starts no new one.
pub const FOCUS_PAUSE: Duration = Duration::from_secs(10);

/// What a look settled for one tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    NotFound,
    /// The tool's program, after links are followed, and what E6 Code knows of it.
    Found {
        program: PathBuf,
        state: State,
    },
}

/// What E6 Code knows of a found tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// Gemini, Grok or OpenCode, which E6 Code doesn't start in this phase.
    CantRunYet,
    /// Another user can change the program or a folder above it, so E6 Code never starts it.
    Changeable(Changeable),
    /// What Claude Code or Codex answered.
    Asked(Answer),
}

/// One row of the Coding tools section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// No result yet, or a new one is coming after **Check again**.
    Checking,
    Done(Finding),
}

/// Why a look is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    AppStart,
    Focus,
    SettingsOpened,
    CheckAgain,
}

/// What a look needs from this Mac. Tests give stand-ins and short limits.
pub struct Setup<'a> {
    /// The login shell that macOS lists for the user, else zsh.
    pub shell: &'a Path,
    /// The folders searched when the shell gives no answer.
    pub fallback: &'a OsStr,
    /// Added repositories, worktrees and E6 Code's own folders.
    pub skipped: &'a [PathBuf],
    pub user: u32,
    pub accounts: &'a (dyn Accounts + Sync),
    pub reader: &'a (dyn Reader + Sync),
    pub basics: &'a Basics,
    /// An empty folder of E6 Code's own, where the shell and the tools start.
    pub folder: &'a Path,
    pub shell_limit: Duration,
    pub tool_limit: Duration,
}

/// One look. Reports each tool's finding as it settles, and gives the folders it searched and the program it found
/// for each tool, in the order of `Tool::ALL`.
pub fn look(
    setup: &Setup,
    report: &(dyn Fn(Tool, Finding) + Sync),
) -> (Searched, [Option<Program>; 5]) {
    let judge = setup.judge();
    let shell = Start {
        basics: setup.basics,
        folder: setup.folder,
        limit: setup.shell_limit,
    };
    let skipped = Skipped::new(setup.skipped, setup.reader);
    let list = login_shell::ask(setup.shell, &skipped, &shell, &judge)
        .unwrap_or_else(|| setup.fallback.to_owned());
    let searched = Searched::new(&list, &skipped, setup.reader);
    let cleaned = searched.cleaned(&judge);
    let mut asks = Vec::new();
    let programs = Tool::ALL.map(|tool| find(tool, &searched, setup.reader));
    for (tool, program) in Tool::ALL.into_iter().zip(&programs) {
        let Some(program) = program else {
            report(tool, Finding::NotFound);
            continue;
        };
        let Some(runs) = tool.runs() else {
            report(
                tool,
                Finding::Found {
                    program: program.path.clone(),
                    state: State::CantRunYet,
                },
            );
            continue;
        };
        match may_start(program, &cleaned, searched.skipped(), &judge) {
            Ok(_) => asks.push((tool, runs, program)),
            Err(blocked) => report(tool, blocked_finding(program, blocked)),
        }
    }
    std::thread::scope(|scope| {
        for (tool, runs, program) in asks {
            let searched = &searched;
            scope.spawn(move || {
                let start = Start {
                    basics: setup.basics,
                    folder: setup.folder,
                    limit: setup.tool_limit,
                };
                let finding = match start::ask(runs, program, searched, &setup.judge(), &start) {
                    Ok(answer) => Finding::Found {
                        program: program.path.clone(),
                        state: State::Asked(answer),
                    },
                    Err(blocked) => blocked_finding(program, blocked),
                };
                report(tool, finding);
            });
        }
    });
    (searched, programs)
}

/// A program E6 Code won't start: the reason, or, when its interpreter can't be found safely, an answer of nothing.
fn blocked_finding(program: &Program, blocked: Blocked) -> Finding {
    let state = match blocked {
        Blocked::Changeable(changeable) => State::Changeable(changeable),
        Blocked::NoInterpreter | Blocked::Skipped => State::Asked(Answer {
            version: None,
            signed_in: SignedIn::CantTell,
        }),
    };
    Finding::Found {
        program: program.path.clone(),
        state,
    }
}

impl Setup<'_> {
    fn judge(&self) -> Judge<'_> {
        Judge {
            user: self.user,
            accounts: self.accounts,
            reader: self.reader,
        }
    }
}

/// A look that may run: no other starts until this is dropped, whether it ran or not.
pub struct Started<'a> {
    looks: &'a Looks,
    reason: Reason,
}

impl Started<'_> {
    /// Runs the look with `setup`, telling each row as it settles. For Check again, every row first reads "Checking…".
    pub fn run(self, setup: &Setup) {
        let looks = self.looks;
        if self.reason == Reason::CheckAgain {
            let mut inner = looks.lock();
            inner.rows = std::array::from_fn(|_| Row::Checking);
            looks.told_of(&inner);
        }
        let (searched, programs) = look(setup, &|tool, finding| {
            let mut inner = looks.lock();
            inner.rows[tool.index()] = Row::Done(finding);
            inner.answered[tool.index()] = true;
            looks.told_of(&inner);
        });
        let mut inner = looks.lock();
        // Every row has its answer from this look, so none is waiting to be given back.
        inner.before_again = None;
        inner.programs = programs;
        inner.settled = Some(searched);
        inner.ended = Some(Instant::now());
        // Released before the drop below takes the rows again.
        drop(inner);
    }
}

impl Drop for Started<'_> {
    /// Ends the look. One that never ran gives each row that a Check again during it set to "Checking…" its result back.
    fn drop(&mut self) {
        let mut inner = self.looks.lock();
        inner.running = false;
        if let Some(before) = inner.before_again.take() {
            for (row, before) in inner.rows.iter_mut().zip(before) {
                if *row == Row::Checking {
                    *row = before;
                }
            }
            self.looks.told_of(&inner);
        }
        drop(inner);
        self.looks.idle.notify_all();
    }
}

impl Runs {
    fn tool(self) -> Tool {
        match self {
            Runs::ClaudeCode => Tool::ClaudeCode,
            Runs::Codex => Tool::Codex,
        }
    }
}

/// The looks of a running app: one at a time, and the rows that they leave.
pub struct Looks {
    inner: Mutex<Inner>,
    /// Told each time a look ends.
    idle: Condvar,
    tell: Option<Box<Tell>>,
}

type Tell = dyn Fn(&[Row; 5]) + Send + Sync;

struct Inner {
    rows: [Row; 5],
    running: bool,
    /// How many looks have started, so that a look that starts and ends while a start is judged is seen.
    started: u64,
    /// The rows that the running look has answered.
    answered: [bool; 5],
    /// The rows as they were before a Check again during the running look, given back if that look never runs.
    before_again: Option<[Row; 5]>,
    ended: Option<Instant>,
    /// The folders that the last look searched.
    settled: Option<Searched>,
    /// The program that the last look found for each tool.
    programs: [Option<Program>; 5],
}

impl Default for Looks {
    fn default() -> Looks {
        Looks {
            inner: Mutex::new(Inner {
                rows: std::array::from_fn(|_| Row::Checking),
                running: false,
                started: 0,
                answered: [false; 5],
                before_again: None,
                ended: None,
                settled: None,
                programs: Default::default(),
            }),
            idle: Condvar::new(),
            tell: None,
        }
    }
}

impl Looks {
    /// Looks that tell `tell` the five rows each time one changes, in the order of the changes. `tell` runs while the
    /// rows are held, so it must not ask the looks anything.
    pub fn told(tell: impl Fn(&[Row; 5]) + Send + Sync + 'static) -> Looks {
        Looks {
            tell: Some(Box::new(tell)),
            ..Looks::default()
        }
    }

    fn told_of(&self, inner: &Inner) {
        if let Some(tell) = &self.tell {
            tell(&inner.rows);
        }
    }

    /// The five rows, in the order of `Tool::ALL`.
    pub fn rows(&self) -> [Row; 5] {
        self.lock().rows.clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts a look for `reason`, asked for at `now`, unless one is running or the window got focus too soon after the
    /// last one. The look runs when the start is given its setup; until the start is dropped, no other look starts. A
    /// start that gets no setup leaves the rows as they are. Check again while a look runs starts none, but at once
    /// each row that the running look hasn't answered yet reads "Checking…" until it does.
    pub fn start(&self, reason: Reason, now: Instant) -> Option<Started<'_>> {
        let mut inner = self.lock();
        if inner.running {
            if reason == Reason::CheckAgain {
                self.check_again_while_running(&mut inner);
            }
            return None;
        }
        let too_soon = reason == Reason::Focus
            && inner
                .ended
                .is_some_and(|ended| now.saturating_duration_since(ended) < FOCUS_PAUSE);
        if too_soon {
            return None;
        }
        inner.running = true;
        inner.started += 1;
        inner.answered = [false; 5];
        inner.before_again = None;
        Some(Started {
            looks: self,
            reason,
        })
    }

    fn check_again_while_running(&self, inner: &mut Inner) {
        let rows = inner.rows.clone();
        let mut changed = false;
        for (row, answered) in inner.rows.iter_mut().zip(inner.answered) {
            if !answered && *row != Row::Checking {
                *row = Row::Checking;
                changed = true;
            }
        }
        if changed {
            inner.before_again.get_or_insert(rows);
            self.told_of(inner);
        }
    }

    /// Starts and runs a look at once. Gives whether it ran.
    #[cfg(test)]
    pub fn run(&self, reason: Reason, now: Instant, setup: &Setup) -> bool {
        self.start(reason, now)
            .map(|started| started.run(setup))
            .is_some()
    }

    /// Lets the next focus look at once, as if the last look ended long ago.
    #[cfg(test)]
    pub fn forget_end(&self) {
        self.lock().ended = None;
    }

    /// Waits until no look runs. Gives what a later `ran_since` compares with.
    pub fn when_idle(&self) -> Idle {
        let inner = self
            .idle
            .wait_while(self.lock(), |inner| inner.running)
            .unwrap_or_else(PoisonError::into_inner);
        Idle {
            started: inner.started,
        }
    }

    /// Whether a look has started since `idle` was given.
    pub fn ran_since(&self, idle: &Idle) -> bool {
        self.lock().started != idle.started
    }

    /// Right before a later start of `tool` (**Sign in**, a run): the program that the last look settled, judged again,
    /// with the folders of that look judged again into a cleaned list. `skipped` is the list of skipped folders as it is
    /// now, and replaces the list that the look skipped. What starts is the judged `start`. A refusal is shown in the
    /// tool's row. None when no program is settled, or when a look runs or starts before the judgement ends, as it may
    /// settle another program: the rows are then left to that look.
    pub fn before_start(
        &self,
        tool: Runs,
        judge: &Judge,
        skipped: &[PathBuf],
    ) -> Option<Result<(Judged, Cleaned), Blocked>> {
        let (program, settled, started) = {
            let inner = self.lock();
            if inner.running {
                return None;
            }
            (
                inner.programs[tool.tool().index()].clone()?,
                inner.settled.clone()?,
                inner.started,
            )
        };
        let searched = settled.without(Skipped::new(skipped, judge.reader));
        let cleaned = searched.cleaned(judge);
        let judged = may_start(&program, &cleaned, searched.skipped(), judge);
        // A look that started while the program was judged runs, or has ended and settled what it found.
        let mut inner = self.lock();
        if inner.started != started {
            return None;
        }
        if let Err(blocked) = &judged {
            inner.rows[tool.tool().index()] = Row::Done(blocked_finding(&program, blocked.clone()));
            self.told_of(&inner);
        }
        Some(judged.map(|judged| (judged, cleaned)))
    }
}

/// When the looks were last idle, as `Looks::when_idle` gives it.
pub struct Idle {
    started: u64,
}

#[cfg(test)]
mod tests {
    use super::{Finding, Looks, Reason, Row, Setup, State, look};
    use crate::coding_tools::changeable::{Accounts, Acl, Changeable, Facts, Judge, Reader, Why};
    use crate::coding_tools::finder::Blocked;
    use crate::coding_tools::mac::{Directory, Users};
    use crate::coding_tools::start::{Answer, Basics, SignedIn};
    use crate::coding_tools::start::{Ended, Keep, Start, run};
    use crate::coding_tools::testing::{Below, Folder, Racing, name_printer, shell_runner};
    use crate::coding_tools::{Runs, Tool};
    use std::ffi::OsString;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    /// A stand-in Mac: a login shell, stand-in tools that record their runs, and E6 Code's empty folder.
    struct Bench {
        top: Folder,
        bin: PathBuf,
        record: PathBuf,
        empty: PathBuf,
        basics: Basics,
        users: Box<dyn Accounts + Sync>,
        reader: Below,
        shell: PathBuf,
        fallback: OsString,
        skipped: Vec<PathBuf>,
        shell_limit: Duration,
        tool_limit: Duration,
    }

    impl Bench {
        fn new(label: &str) -> Bench {
            let top = Folder::new(label);
            let bin = top.folder("bin");
            let record = top.folder("record");
            let empty = top.folder("empty");
            let basics = Basics {
                home: top.folder("home"),
                user: "e6-test".into(),
                tmpdir: top.folder("tmp"),
                lang: "en_US.UTF-8".into(),
                shell: "/bin/zsh".into(),
            };
            let reader = Below::new(top.path());
            let fallback = top.folder("fallback").into_os_string();
            let mut bench = Bench {
                shell: top.path().join("shell"),
                top,
                bin,
                record,
                empty,
                basics,
                users: Box::new(Users::this_mac()),
                reader,
                fallback,
                skipped: Vec::new(),
                shell_limit: Duration::from_secs(5),
                tool_limit: Duration::from_secs(10),
            };
            let bin = bench.bin.clone();
            bench.shell_lists(&[&bin]);
            bench
        }

        /// The login shell answers `folders`.
        fn shell_lists(&mut self, folders: &[&Path]) {
            let list = std::env::join_paths(folders).unwrap();
            let body = format!(
                "PATH='{}'; export PATH\n/bin/sh -c \"$4\"",
                list.to_string_lossy()
            );
            self.shell_runs(&body);
        }

        fn shell_runs(&mut self, body: &str) {
            let shell = self.top.path().join("shell");
            self.write(&shell, body);
            self.shell = shell;
        }

        fn write(&self, path: &Path, body: &str) {
            self.write_from(path, "#!/bin/sh", body);
        }

        /// A script at `path` whose first line is `line`, where `$R` is the record folder.
        fn write_from(&self, path: &Path, line: &str, body: &str) {
            let text = format!("{line}\nR='{}'\n{body}\n", self.record.display());
            std::fs::write(path, text).unwrap();
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        /// A stand-in for Claude Code or Codex that records its runs, answers `version`, and ends its check with
        /// `check`.
        fn tool(&self, folder: &Path, name: &str, version: &str, check: i32) -> PathBuf {
            self.tool_from(folder, name, "#!/bin/sh", version, check)
        }

        /// As `tool`, with `line` as the script's first line.
        fn tool_from(
            &self,
            folder: &Path,
            name: &str,
            line: &str,
            version: &str,
            check: i32,
        ) -> PathBuf {
            let path = folder.join(name);
            let body = format!(
                "echo \"$(/usr/bin/basename \"$0\") $*\" >> \"$R/runs\"\n\
                 case \"$1\" in --version) echo '{version}';; *) exit {check};; esac"
            );
            self.write_from(&path, line, &body);
            path
        }

        /// A stand-in that only records that it ran.
        fn other(&self, folder: &Path, name: &str) -> PathBuf {
            let path = folder.join(name);
            self.write(
                &path,
                "echo \"$(/usr/bin/basename \"$0\") $*\" >> \"$R/runs\"",
            );
            path
        }

        fn setup<T>(&self, using: impl FnOnce(&Setup) -> T) -> T {
            let setup = Setup {
                shell: &self.shell,
                fallback: &self.fallback,
                skipped: &self.skipped,
                // SAFETY: getuid can't fail.
                user: unsafe { libc::getuid() },
                accounts: &*self.users,
                reader: &self.reader,
                basics: &self.basics,
                folder: &self.empty,
                shell_limit: self.shell_limit,
                tool_limit: self.tool_limit,
            };
            using(&setup)
        }

        /// One look, with each finding and when it came.
        fn look(&self) -> Vec<(Tool, Finding, Duration)> {
            let began = Instant::now();
            let found = Mutex::new(Vec::new());
            self.setup(|setup| {
                look(setup, &|tool, finding| {
                    found.lock().unwrap().push((tool, finding, began.elapsed()));
                });
            });
            found.into_inner().unwrap()
        }

        /// The findings of one look, in the order of `Tool::ALL`.
        fn rows(&self) -> Vec<Finding> {
            let mut found = self.look();
            found.sort_by_key(|(tool, _, _)| tool.index());
            assert_eq!(
                found.iter().map(|(tool, _, _)| *tool).collect::<Vec<_>>(),
                Tool::ALL
            );
            found.into_iter().map(|(_, finding, _)| finding).collect()
        }

        fn runs(&self) -> Vec<String> {
            let mut runs: Vec<String> = std::fs::read_to_string(self.record.join("runs"))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect();
            runs.sort();
            runs
        }

        fn judge<T>(&self, using: impl FnOnce(&Judge) -> T) -> T {
            using(&Judge {
                // SAFETY: getuid can't fail.
                user: unsafe { libc::getuid() },
                accounts: &*self.users,
                reader: &self.reader,
            })
        }

        /// As `judge`, with a reader that runs `first` the first time the judgement reads a file.
        fn judge_racing<'a, T>(
            &'a self,
            first: impl FnOnce() + 'a,
            using: impl FnOnce(&Judge) -> T,
        ) -> T {
            let racing = Racing::new(&self.reader, Some(Box::new(first)));
            using(&Judge {
                // SAFETY: getuid can't fail.
                user: unsafe { libc::getuid() },
                accounts: &*self.users,
                reader: &racing,
            })
        }
    }

    fn asked(program: PathBuf, version: Option<&str>, signed_in: SignedIn) -> Finding {
        Finding::Found {
            program,
            state: State::Asked(Answer {
                version: version.map(str::to_owned),
                signed_in,
            }),
        }
    }

    fn cant_run_yet(program: PathBuf) -> Finding {
        Finding::Found {
            program,
            state: State::CantRunYet,
        }
    }

    fn open_to_all(path: &Path) {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o777)).unwrap();
    }

    #[test]
    fn with_none_some_or_all_tools_installed_each_tool_has_one_finding() {
        let bench = Bench::new("look-none");
        assert_eq!(bench.rows(), vec![Finding::NotFound; 5]);

        let bench = Bench::new("look-some");
        let claude = bench.tool(&bench.bin, "claude", "2.1.89 (Claude Code)", 0);
        let gemini = bench.other(&bench.bin, "gemini");
        assert_eq!(
            bench.rows(),
            [
                asked(claude, Some("2.1.89"), SignedIn::Yes),
                Finding::NotFound,
                cant_run_yet(gemini),
                Finding::NotFound,
                Finding::NotFound,
            ]
        );

        let bench = Bench::new("look-all");
        let claude = bench.tool(&bench.bin, "claude", "2.1.89 (Claude Code)", 0);
        let codex = bench.tool(&bench.bin, "codex", "codex-cli 0.98.0", 1);
        let agy = bench.other(&bench.bin, "agy");
        bench.other(&bench.bin, "gemini");
        let grok = bench.other(&bench.bin, "grok");
        let opencode = bench.other(&bench.bin, "opencode");
        assert_eq!(
            bench.rows(),
            [
                asked(claude, Some("2.1.89"), SignedIn::Yes),
                asked(codex, Some("0.98.0"), SignedIn::No),
                cant_run_yet(agy),
                cant_run_yet(grok),
                cant_run_yet(opencode),
            ]
        );
        // Only the version question and the documented check, and the other three never run.
        assert_eq!(
            bench.runs(),
            [
                "claude --version",
                "claude auth status",
                "codex --version",
                "codex login status"
            ]
        );
    }

    #[test]
    fn a_failing_or_silent_tool_is_still_found_and_a_check_that_cant_start_cant_tell() {
        let mut bench = Bench::new("look-failing");
        bench.tool_limit = Duration::from_millis(600);
        let claude = bench.bin.join("claude");
        bench.write(&claude, "/bin/sleep 30");
        let codex = bench.bin.join("codex");
        // Its interpreter isn't in the cleaned list.
        std::fs::write(&codex, "#!/usr/bin/env e6-no-such-interpreter\n").unwrap();
        std::fs::set_permissions(&codex, std::fs::Permissions::from_mode(0o755)).unwrap();
        let rows = bench.rows();
        assert_eq!(rows[0], asked(claude, None, SignedIn::CantTell));
        assert_eq!(rows[1], asked(codex, None, SignedIn::CantTell));
    }

    #[test]
    fn unreadable_credential_and_settings_files_change_no_row_and_are_left_alone() {
        let bench = Bench::new("look-credentials");
        bench.tool(&bench.bin, "claude", "2.1.89", 0);
        bench.tool(&bench.bin, "codex", "0.98.0", 1);
        let home = &bench.basics.home;
        let files = [
            ".claude/.credentials.json",
            ".claude/settings.json",
            ".codex/auth.json",
        ]
        .map(|name| {
            let path = home.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "{\"stand-in\": true}").unwrap();
            path
        });
        let readable = bench.rows();
        for file in &files {
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o000)).unwrap();
        }
        let before: Vec<_> = files
            .iter()
            .map(|file| std::fs::metadata(file).unwrap())
            .collect();
        assert_eq!(bench.rows(), readable);
        for (file, before) in files.iter().zip(before) {
            let after = std::fs::metadata(file).unwrap();
            assert_eq!(after.mode(), before.mode());
            assert_eq!(after.mtime(), before.mtime());
            assert_eq!(after.atime(), before.atime());
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600)).unwrap();
            assert_eq!(
                std::fs::read_to_string(file).unwrap(),
                "{\"stand-in\": true}"
            );
        }
    }

    #[test]
    fn a_tool_inside_a_skipped_folder_is_neither_counted_nor_run() {
        let mut bench = Bench::new("look-repository");
        let repository = bench.top.folder("repository");
        bench.tool(&repository, "claude", "9.9.9", 0);
        bench.skipped = vec![repository.clone()];
        let bin = bench.bin.clone();
        bench.shell_lists(&[&repository, &bin]);
        assert_eq!(bench.rows()[0], Finding::NotFound);
        let claude = bench.tool(&bin, "claude", "2.1.89", 0);
        assert_eq!(
            bench.rows()[0],
            asked(claude, Some("2.1.89"), SignedIn::Yes)
        );
        assert!(bench.runs().iter().all(|run| !run.contains("9.9.9")));
        assert_eq!(bench.runs(), ["claude --version", "claude auth status"]);
    }

    /// A tool found through a link whose real file lies inside a skipped folder is passed over, as a copy there would
    /// be: it isn't counted and never runs.
    #[test]
    fn a_tool_whose_link_leads_into_a_skipped_folder_is_neither_counted_nor_run() {
        let mut bench = Bench::new("look-repository-link");
        let repository = bench.top.folder("repository");
        let inside = bench.tool(&repository, "claude", "9.9.9", 0);
        std::os::unix::fs::symlink(&inside, bench.bin.join("claude")).unwrap();
        bench.skipped = vec![repository];
        assert_eq!(bench.rows()[0], Finding::NotFound);
        assert_eq!(bench.runs(), Vec::<String>::new());
    }

    /// A script whose first line names an interpreter inside a skipped folder is found, but neither it nor the
    /// interpreter runs.
    #[test]
    fn a_tool_whose_interpreter_lies_inside_a_skipped_folder_is_found_but_never_run() {
        let mut bench = Bench::new("look-repository-interpreter");
        let repository = bench.top.folder("repository");
        let interpreter = shell_runner(&repository.join("interp"));
        let line = format!("#!{}", interpreter.display());
        let claude = bench.tool_from(&bench.bin, "claude", &line, "9.9.9", 0);
        bench.skipped = vec![repository];
        assert_eq!(bench.rows()[0], asked(claude, None, SignedIn::CantTell));
        assert_eq!(bench.runs(), Vec::<String>::new());
    }

    /// The program that `env` finds in the cleaned list is judged at its real path, which a link there can lead into a
    /// skipped folder.
    #[test]
    fn a_tool_whose_env_program_leads_into_a_skipped_folder_is_found_but_never_run() {
        let mut bench = Bench::new("look-repository-env");
        let repository = bench.top.folder("repository");
        let interpreter = shell_runner(&repository.join("e6interp"));
        std::os::unix::fs::symlink(&interpreter, bench.bin.join("e6interp")).unwrap();
        let claude = bench.tool_from(&bench.bin, "claude", "#!/usr/bin/env e6interp", "9.9.9", 0);
        bench.skipped = vec![repository];
        assert_eq!(bench.rows()[0], asked(claude, None, SignedIn::CantTell));
        assert_eq!(bench.runs(), Vec::<String>::new());
    }

    #[test]
    fn an_email_or_a_key_in_an_answer_is_kept_nowhere() {
        let bench = Bench::new("look-secrets");
        for name in ["claude", "codex"] {
            let path = bench.bin.join(name);
            bench.write(
                &path,
                "for out in 1 2; do echo '2.0.1 ana@example.com key-e6-test-0123456789' >&$out; done\nexit 0",
            );
        }
        let found = bench.look();
        let kept = format!("{found:?}");
        assert!(kept.contains("2.0.1"));
        assert!(!kept.contains("ana@example.com"));
        assert!(!kept.contains("key-e6-test"));
    }

    #[test]
    fn a_slow_tool_holds_back_no_other_row_and_is_given_up_on_with_all_it_started() {
        let mut bench = Bench::new("look-slow");
        bench.tool_limit = Duration::from_millis(2000);
        let claude = bench.bin.join("claude");
        bench.write(
            &claude,
            "/bin/sleep 30 &\necho $! > \"$R/child\"\n/bin/sleep 30",
        );
        bench.tool(&bench.bin, "codex", "0.98.0", 0);
        bench.other(&bench.bin, "grok");
        let found = bench.look();
        let when = |tool: Tool| found.iter().find(|(t, _, _)| *t == tool).unwrap().2;
        assert!(when(Tool::Grok) < Duration::from_millis(1000), "{found:?}");
        assert!(when(Tool::Codex) < when(Tool::ClaudeCode), "{found:?}");
        assert!(when(Tool::Codex) < Duration::from_millis(1800), "{found:?}");
        assert!(
            when(Tool::ClaudeCode) < Duration::from_millis(3500),
            "{found:?}"
        );
        let child: libc::pid_t = std::fs::read_to_string(bench.record.join("child"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(3);
        // SAFETY: signal 0 sends nothing; it only asks whether the process exists.
        while unsafe { libc::kill(child, 0) } == 0 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        // SAFETY: as above.
        assert_eq!(unsafe { libc::kill(child, 0) }, -1);
    }

    #[test]
    fn a_slow_noisy_or_silent_shell_still_lets_the_look_finish_from_the_fallback_folders() {
        let mut bench = Bench::new("look-shell");
        bench.shell_limit = Duration::from_millis(500);
        let fallback = PathBuf::from(&bench.fallback);
        let claude = bench.tool(&fallback, "claude", "2.1.89", 0);
        for body in [
            "echo 'Hello from .zshrc'\n/bin/sleep 30",
            "echo 'Hello from .zprofile'\nexit 0",
        ] {
            bench.shell_runs(body);
            let began = Instant::now();
            assert_eq!(
                bench.rows()[0],
                asked(claude.clone(), Some("2.1.89"), SignedIn::Yes)
            );
            assert!(began.elapsed() < Duration::from_secs(3));
        }
    }

    #[test]
    fn a_program_others_can_change_is_found_with_the_reason_and_never_run() {
        let mut bench = Bench::new("look-changeable");
        let shared = bench.top.folder("shared");
        let claude = bench.tool(&shared, "claude", "2.1.89", 0);
        let bin = bench.bin.clone();
        // A planted interpreter early in the list, and the real one later.
        bench.other(&shared, "e6-test-node");
        let safe = bench.top.folder("safe");
        let node = safe.join("e6-test-node");
        bench.write(&node, "echo \"node $PATH\" >> \"$R/runs\"\necho 0.1.0");
        let codex = bin.join("codex");
        std::fs::write(&codex, "#!/usr/bin/env e6-test-node\n").unwrap();
        std::fs::set_permissions(&codex, std::fs::Permissions::from_mode(0o755)).unwrap();
        open_to_all(&shared);
        bench.shell_lists(&[&shared, &safe, &bin]);
        let rows = bench.rows();
        assert_eq!(
            rows[0],
            Finding::Found {
                program: claude,
                state: State::Changeable(crate::coding_tools::changeable::Changeable {
                    path: shared.clone(),
                    why: Why::Everyone
                })
            }
        );
        assert_eq!(rows[1], asked(codex, Some("0.1.0"), SignedIn::Yes));
        let cleaned = std::env::join_paths([&safe, &bin]).unwrap();
        let line = format!("node {}", cleaned.to_string_lossy());
        assert_eq!(bench.runs(), [line.clone(), line]);
    }

    /// One other account, 502, belonging to the groups that `answers` names with the answer given there.
    struct Club {
        answers: Vec<(u32, Option<bool>)>,
    }

    const OTHER: u32 = 502;

    impl Directory for Club {
        fn accounts(&self) -> Option<Vec<u32>> {
            // SAFETY: getuid can't fail.
            Some(vec![unsafe { libc::getuid() }, OTHER])
        }

        fn is_member(&self, account: u32, group: u32) -> Option<bool> {
            assert_eq!(account, OTHER);
            self.answers
                .iter()
                .find(|(of, _)| *of == group)
                .map_or(Some(false), |(_, answer)| *answer)
        }
    }

    /// Facts of a file or folder that the user owns, with `group` and `mode`.
    fn mine(group: u32, mode: u32) -> Facts {
        Facts {
            // SAFETY: getuid can't fail.
            owner: unsafe { libc::getuid() },
            group,
            mode,
            acl: Acl::None,
        }
    }

    fn changeable(program: PathBuf, path: &Path, why: Why) -> Finding {
        Finding::Found {
            program,
            state: State::Changeable(Changeable {
                path: path.to_owned(),
                why,
            }),
        }
    }

    /// The account whose main group the main-group test uses.
    const MAIN_GROUP_ACCOUNT: &str = "_ard";

    /// The main group of another account whose group has an empty member list, so that only main-group counting finds
    /// that account in it. Uses the reentrant calls, as other tests list accounts at the same time.
    fn main_group_with_no_listed_members() -> u32 {
        let name = std::ffi::CString::new(MAIN_GROUP_ACCOUNT).unwrap();
        let mut buffer = vec![0 as libc::c_char; 16384];
        // SAFETY: the records and the buffer outlive the calls, and each found pointer points into the buffer.
        unsafe {
            let mut account: libc::passwd = std::mem::zeroed();
            let mut found = std::ptr::null_mut();
            libc::getpwnam_r(
                name.as_ptr(),
                &mut account,
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut found,
            );
            assert!(
                !found.is_null(),
                "this Mac has no {MAIN_GROUP_ACCOUNT} account"
            );
            let gid = account.pw_gid;
            let mut group: libc::group = std::mem::zeroed();
            let mut found = std::ptr::null_mut();
            libc::getgrgid_r(
                gid,
                &mut group,
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut found,
            );
            assert!(
                !found.is_null(),
                "{MAIN_GROUP_ACCOUNT}'s main group doesn't exist"
            );
            // macOS packs the member list into the buffer without aligning it.
            let first = group.gr_mem.read_unaligned();
            assert!(
                first.is_null(),
                "{MAIN_GROUP_ACCOUNT}'s main group lists {:?}",
                std::ffi::CStr::from_ptr(first)
            );
            gid
        }
    }

    #[test]
    fn a_folder_writable_by_a_group_that_another_account_has_only_as_its_main_group_is_found_with_the_reason()
     {
        let mut bench = Bench::new("look-main-group");
        let claude = bench.tool(&bench.bin, "claude", "2.1.89", 0);
        let bin = bench.bin.clone();
        bench
            .reader
            .pretend(&bin, mine(main_group_with_no_listed_members(), 0o775));
        let rows = bench.rows();
        assert_eq!(rows[0], changeable(claude, &bin, Why::Group));
        assert_eq!(bench.runs(), Vec::<String>::new());
    }

    #[test]
    fn an_access_list_entry_for_another_account_on_an_otherwise_safe_folder_is_found_with_the_reason()
     {
        let bench = Bench::new("look-access-list");
        let claude = bench.tool(&bench.bin, "claude", "2.1.89", 0);
        let added = std::process::Command::new("/bin/chmod")
            .args(["+a", "_www allow add_file"])
            .arg(&bench.bin)
            .status()
            .unwrap();
        assert!(added.success());
        let rows = bench.rows();
        assert_eq!(rows[0], changeable(claude, &bench.bin, Why::AccessList));
        assert_eq!(bench.runs(), Vec::<String>::new());
    }

    #[test]
    fn an_interpreter_in_a_safe_folder_that_a_group_with_another_member_can_change_is_found_with_the_reason()
     {
        const SHARED: u32 = 4242;
        let mut bench = Bench::new("look-interpreter-group");
        bench.users = Box::new(Users::of(Club {
            answers: vec![(SHARED, Some(true))],
        }));
        let safe = bench.top.folder("safe");
        let node = safe.join("e6-test-node");
        bench.write(&node, "echo \"node $*\" >> \"$R/runs\"\necho 0.1.0");
        let codex = bench.bin.join("codex");
        std::fs::write(&codex, "#!/usr/bin/env e6-test-node\n").unwrap();
        std::fs::set_permissions(&codex, std::fs::Permissions::from_mode(0o755)).unwrap();
        let bin = bench.bin.clone();
        bench.shell_lists(&[&safe, &bin]);
        bench.reader.pretend(&node, mine(SHARED, 0o775));
        let rows = bench.rows();
        assert_eq!(rows[1], changeable(codex, &node, Why::Group));
        assert_eq!(bench.runs(), Vec::<String>::new());
    }

    #[test]
    fn a_group_whose_members_macos_cant_tell_is_found_with_the_reason() {
        const UNANSWERED: u32 = 4343;
        let mut bench = Bench::new("look-cant-tell");
        bench.users = Box::new(Users::of(Club {
            answers: vec![(UNANSWERED, None)],
        }));
        let claude = bench.tool(&bench.bin, "claude", "2.1.89", 0);
        let bin = bench.bin.clone();
        bench.reader.pretend(&bin, mine(UNANSWERED, 0o775));
        let rows = bench.rows();
        assert_eq!(rows[0], changeable(claude, &bin, Why::CantTell));
        assert_eq!(bench.runs(), Vec::<String>::new());
    }

    #[test]
    fn a_program_another_account_owns_is_found_with_the_reason() {
        let mut bench = Bench::new("look-owner");
        bench.users = Box::new(Users::of(Club { answers: vec![] }));
        let claude = bench.tool(&bench.bin, "claude", "2.1.89", 0);
        let mut facts = mine(0, 0o755);
        facts.owner = OTHER;
        bench.reader.pretend(&claude, facts);
        let rows = bench.rows();
        assert_eq!(rows[0], changeable(claude.clone(), &claude, Why::Owner));
        assert_eq!(bench.runs(), Vec::<String>::new());
    }

    #[test]
    fn looks_run_one_at_a_time_and_keep_or_clear_rows_by_reason() {
        let mut bench = Bench::new("looks");
        bench.tool_limit = Duration::from_millis(800);
        let claude = bench.tool(&bench.bin, "claude", "2.1.89", 0);
        let told: std::sync::Arc<Mutex<Vec<[Row; 5]>>> = Default::default();
        let looks = Looks::told({
            let told = std::sync::Arc::clone(&told);
            move |rows| told.lock().unwrap().push(rows.clone())
        });
        assert_eq!(looks.rows(), std::array::from_fn(|_| Row::Checking));
        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        let ready = Row::Done(asked(claude.clone(), Some("2.1.89"), SignedIn::Yes));
        assert_eq!(looks.rows()[0], ready);

        // Focus within 10 seconds of the end of the last look starts none; later it does.
        assert!(!bench.setup(|setup| looks.run(Reason::Focus, Instant::now(), setup)));
        let later = Instant::now() + Duration::from_secs(11);
        assert!(bench.setup(|setup| looks.run(Reason::Focus, later, setup)));

        // A slow tool now: while a look runs, no second one starts.
        bench.write(&claude, "/bin/sleep 30");
        std::thread::scope(|scope| {
            let running = scope.spawn(|| {
                bench.setup(|setup| looks.run(Reason::SettingsOpened, Instant::now(), setup))
            });
            std::thread::sleep(Duration::from_millis(300));
            // An app-started look keeps the row's result.
            assert_eq!(looks.rows()[0], ready);
            let not_found = Row::Done(Finding::NotFound);
            assert_eq!(looks.rows()[1], not_found);
            // Check again during the look starts no second one. At once, the row that has no answer from the running
            // look yet reads Checking until that answer arrives; the rows it has answered keep their new answers. The
            // page is told those rows at once.
            let before = told.lock().unwrap().len();
            assert!(!bench.setup(|setup| looks.run(Reason::CheckAgain, Instant::now(), setup)));
            let rows = looks.rows();
            assert_eq!(rows[0], Row::Checking);
            assert_eq!(
                rows[1..],
                std::array::from_fn::<_, 4, _>(|_| not_found.clone())
            );
            let told_then = told.lock().unwrap().get(before).cloned();
            assert_eq!(told_then, Some(rows));
            assert!(running.join().unwrap());
        });
        assert_eq!(
            looks.rows()[0],
            Row::Done(asked(claude.clone(), None, SignedIn::CantTell))
        );

        // Check again: each row reads Checking until its answer arrives.
        std::thread::scope(|scope| {
            let running = scope.spawn(|| {
                bench.setup(|setup| looks.run(Reason::CheckAgain, Instant::now(), setup))
            });
            std::thread::sleep(Duration::from_millis(300));
            assert_eq!(looks.rows()[0], Row::Checking);
            assert!(running.join().unwrap());
        });
        assert_ne!(looks.rows()[0], Row::Checking);
    }

    /// Check again while a look has started but gets no setup: the rows read Checking, and as that look never runs, they
    /// get their results back when it is dropped, and are told so.
    #[test]
    fn check_again_during_a_look_that_never_runs_gives_the_rows_back() {
        let bench = Bench::new("looks-again-no-setup");
        bench.tool(&bench.bin, "claude", "2.1.89", 0);
        let told = std::sync::Arc::new(Mutex::new(Vec::new()));
        let looks = {
            let told = told.clone();
            Looks::told(move |rows: &[Row; 5]| told.lock().unwrap().push(rows.clone()))
        };
        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        let settled = looks.rows();
        assert!(settled.iter().all(|row| *row != Row::Checking));

        let started = looks.start(Reason::Focus, Instant::now() + Duration::from_secs(11));
        assert!(started.is_some());
        assert!(looks.start(Reason::CheckAgain, Instant::now()).is_none());
        assert_eq!(looks.rows(), std::array::from_fn(|_| Row::Checking));
        drop(started);
        assert_eq!(looks.rows(), settled);
        assert_eq!(told.lock().unwrap().last(), Some(&settled));
    }

    #[test]
    fn a_program_that_becomes_changeable_after_a_look_is_refused_at_the_next_start() {
        let bench = Bench::new("looks-gate");
        let codex = bench.tool(&bench.bin, "codex", "0.98.0", 1);
        let looks = Looks::default();
        assert!(
            bench
                .judge(|judge| looks.before_start(Runs::Codex, judge, &[]))
                .is_none()
        );
        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        let (judged, cleaned) = bench
            .judge(|judge| looks.before_start(Runs::Codex, judge, &[]))
            .unwrap()
            .unwrap();
        assert_eq!(judged.start.path(), Path::new("/bin/sh"));
        assert_eq!(judged.start.words(), [codex.into_os_string()]);
        assert_eq!(cleaned.folders(), std::slice::from_ref(&bench.bin));
        assert!(
            bench
                .judge(|judge| looks.before_start(Runs::ClaudeCode, judge, &[]))
                .is_none()
        );

        open_to_all(&bench.bin);
        match bench.judge(|judge| looks.before_start(Runs::Codex, judge, &[])) {
            Some(Err(Blocked::Changeable(changeable))) => assert_eq!(changeable.path, bench.bin),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_next_start_gets_the_real_path_that_was_judged_right_before_it() {
        let bench = Bench::new("looks-real");
        let codex = bench.tool(&bench.bin, "codex", "0.98.0", 1);
        let looks = Looks::default();
        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        // The settled program is now a link to another safe copy.
        let moved = bench.top.folder("moved");
        let other = bench.tool(&moved, "codex", "0.99.0", 1);
        std::fs::remove_file(&codex).unwrap();
        std::os::unix::fs::symlink(&other, &codex).unwrap();
        let (judged, _) = bench
            .judge(|judge| looks.before_start(Runs::Codex, judge, &[]))
            .unwrap()
            .unwrap();
        assert_eq!(judged.start.path(), Path::new("/bin/sh"));
        assert_eq!(judged.start.words(), [other.into_os_string()]);
    }

    /// A repository added after the look counts at the next start: a settled program inside it is refused, and a
    /// searched folder inside it is left out of the cleaned list.
    #[test]
    fn a_repository_added_after_a_look_counts_at_the_next_start() {
        let mut bench = Bench::new("looks-added");
        let later = bench.top.folder("later");
        let extra = bench.top.folder("extra");
        let inside = bench.tool(&later, "codex", "0.98.0", 1);
        std::os::unix::fs::symlink(&inside, bench.bin.join("codex")).unwrap();
        let bin = bench.bin.clone();
        bench.shell_lists(&[&bin, &extra]);
        let looks = Looks::default();
        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        let (_, cleaned) = bench
            .judge(|judge| looks.before_start(Runs::Codex, judge, &[]))
            .unwrap()
            .unwrap();
        assert_eq!(cleaned.folders(), [bin.clone(), extra.clone()]);

        let refused = bench.judge(|judge| looks.before_start(Runs::Codex, judge, &[later]));
        assert!(matches!(refused, Some(Err(_))), "{refused:?}");

        let (_, cleaned) = bench
            .judge(|judge| looks.before_start(Runs::Codex, judge, &[extra]))
            .unwrap()
            .unwrap();
        assert_eq!(cleaned.folders(), [bin]);
    }

    /// A panic inside a look leaves no look running, so the next one starts.
    #[test]
    fn a_look_that_panics_lets_the_next_one_start() {
        struct Panicking;
        impl Reader for Panicking {
            fn facts(&self, _: &Path) -> std::io::Result<Facts> {
                panic!("a stand-in reader that fails");
            }
            fn real(&self, _: &Path) -> std::io::Result<PathBuf> {
                panic!("a stand-in reader that fails");
            }
        }
        let bench = Bench::new("looks-panic");
        let claude = bench.tool(&bench.bin, "claude", "2.1.89", 0);
        let looks = Looks::default();
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            bench.setup(|setup| {
                let setup = Setup {
                    reader: &Panicking,
                    ..*setup
                };
                looks.run(Reason::AppStart, Instant::now(), &setup)
            })
        }));
        assert!(panicked.is_err());
        assert!(bench.setup(|setup| looks.run(Reason::CheckAgain, Instant::now(), setup)));
        assert_eq!(
            looks.rows()[0],
            Row::Done(asked(claude, Some("2.1.89"), SignedIn::Yes))
        );
    }

    /// A tool reached through a link in a searched folder settles at its real path, which is judged and starts, and
    /// gets the link's path in that folder as its first argument, from the look to the start.
    #[test]
    fn a_tool_reached_through_a_link_gets_the_name_as_written_from_the_look_to_the_start() {
        let bench = Bench::new("looks-name");
        let safe = bench.top.folder("safe");
        let printer = name_printer(&safe.join("printer"));
        let codex = bench.bin.join("codex");
        std::os::unix::fs::symlink(&printer, &codex).unwrap();
        let looks = Looks::default();
        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        match &looks.rows()[Tool::Codex.index()] {
            Row::Done(Finding::Found { program, .. }) => assert_eq!(program, &printer),
            other => panic!("{other:?}"),
        }
        let (judged, cleaned) = bench
            .judge(|judge| looks.before_start(Runs::Codex, judge, &[]))
            .unwrap()
            .unwrap();
        let start = Start {
            basics: &bench.basics,
            folder: &bench.empty,
            limit: bench.tool_limit,
        };
        match run(&judged.start, &[], &cleaned, &start, Keep::Answer(4096)) {
            Ended::Exited(0, answer) => assert_eq!(
                String::from_utf8(answer).unwrap().lines().next(),
                Some(codex.to_str().unwrap())
            ),
            _ => panic!("the stand-in didn't end well"),
        }
    }

    #[test]
    fn each_change_to_the_rows_is_told_and_a_refused_start_shows_the_reason() {
        let bench = Bench::new("looks-told");
        let codex = bench.tool(&bench.bin, "codex", "0.98.0", 1);
        let told: std::sync::Arc<Mutex<Vec<[Row; 5]>>> = Default::default();
        let looks = Looks::told({
            let told = std::sync::Arc::clone(&told);
            move |rows| told.lock().unwrap().push(rows.clone())
        });
        let last = || told.lock().unwrap().last().cloned();

        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        assert_eq!(told.lock().unwrap().len(), 5);
        assert_eq!(last(), Some(looks.rows()));

        // Check again: first every row reads Checking, then each answer is told.
        told.lock().unwrap().clear();
        assert!(bench.setup(|setup| looks.run(Reason::CheckAgain, Instant::now(), setup)));
        assert_eq!(
            told.lock().unwrap().first(),
            Some(&std::array::from_fn(|_| Row::Checking))
        );
        assert_eq!(told.lock().unwrap().len(), 6);
        assert_eq!(last(), Some(looks.rows()));

        // A start that is refused shows the reason in the row, and is told.
        open_to_all(&bench.bin);
        told.lock().unwrap().clear();
        assert!(matches!(
            bench.judge(|judge| looks.before_start(Runs::Codex, judge, &[])),
            Some(Err(Blocked::Changeable(_)))
        ));
        assert_eq!(
            looks.rows()[Tool::Codex.index()],
            Row::Done(changeable(codex, &bench.bin, Why::Everyone))
        );
        assert_eq!(told.lock().unwrap().len(), 1);
        assert_eq!(last(), Some(looks.rows()));
    }

    /// A Mac where the last look settled Codex in `bin`, and whose login shell now lists only a folder `other` with
    /// another Codex, which is given.
    fn moved_on(label: &str) -> (Bench, Looks, PathBuf) {
        let mut bench = Bench::new(label);
        bench.tool(&bench.bin, "codex", "0.98.0", 1);
        let looks = Looks::default();
        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        let other = bench.top.folder("other");
        let moved = bench.tool(&other, "codex", "0.99.0", 1);
        bench.shell_lists(&[&other]);
        (bench, looks, moved)
    }

    fn codex_row(looks: &Looks) -> (PathBuf, State) {
        match &looks.rows()[Tool::Codex.index()] {
            Row::Done(Finding::Found { program, state }) => (program.clone(), state.clone()),
            other => panic!("{other:?}"),
        }
    }

    /// A look that starts and ends while a start is judged settles another program: the start judged against the
    /// look before starts nothing, and the next one gets the program that the row shows.
    #[test]
    fn a_look_that_starts_and_ends_while_a_start_is_judged_leaves_that_start_nothing() {
        let (bench, looks, moved) = moved_on("looks-race");
        let raced = bench.judge_racing(
            || assert!(bench.setup(|setup| looks.run(Reason::CheckAgain, Instant::now(), setup))),
            |judge| looks.before_start(Runs::Codex, judge, &[]),
        );
        assert!(raced.is_none(), "{raced:?}");
        assert_eq!(codex_row(&looks).0, moved);
        let (judged, _) = bench
            .judge(|judge| looks.before_start(Runs::Codex, judge, &[]))
            .unwrap()
            .unwrap();
        assert_eq!(judged.start.words(), [moved.into_os_string()]);
    }

    /// A refusal judged against the look before doesn't overwrite the row of a look that ran meanwhile.
    #[test]
    fn a_refusal_judged_while_a_look_starts_and_ends_leaves_that_looks_row() {
        let (bench, looks, moved) = moved_on("looks-race-row");
        open_to_all(&bench.bin);
        let raced = bench.judge_racing(
            || assert!(bench.setup(|setup| looks.run(Reason::CheckAgain, Instant::now(), setup))),
            |judge| looks.before_start(Runs::Codex, judge, &[]),
        );
        assert!(raced.is_none(), "{raced:?}");
        let (program, state) = codex_row(&looks);
        assert_eq!(program, moved);
        assert!(matches!(state, State::Asked(_)), "{state:?}");
    }

    /// A login shell inside a skipped folder isn't started: the look searches the fallback folders instead.
    #[test]
    fn a_login_shell_inside_a_skipped_folder_isnt_started_and_the_fallback_is_searched() {
        let mut bench = Bench::new("looks-shell-skipped");
        let repository = bench.top.folder("repository");
        let shell = repository.join("shell");
        let body = format!(
            ": > \"$R/shell-ran\"\nPATH='{}'; export PATH\n/bin/sh -c \"$4\"",
            bench.bin.display()
        );
        bench.write(&shell, &body);
        bench.shell = shell;
        bench.skipped = vec![repository];
        let fallback = PathBuf::from(&bench.fallback);
        let codex = bench.tool(&fallback, "codex", "0.98.0", 1);
        let looks = Looks::default();
        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        assert!(!bench.record.join("shell-ran").exists(), "the shell ran");
        assert_eq!(codex_row(&looks).0, codex);
    }

    /// A tool found through a link in a folder that is skipped by the time it starts is refused for that reason: the
    /// link's path is the name that it starts under.
    #[test]
    fn a_tool_found_through_a_link_in_a_folder_skipped_by_the_start_is_refused_as_skipped() {
        let bench = Bench::new("looks-link-skipped");
        let safe = bench.top.folder("safe");
        let real = bench.tool(&safe, "codex", "0.98.0", 1);
        std::os::unix::fs::symlink(&real, bench.bin.join("codex")).unwrap();
        let looks = Looks::default();
        assert!(bench.setup(|setup| looks.run(Reason::AppStart, Instant::now(), setup)));
        let refused = bench.judge(|judge| {
            looks.before_start(Runs::Codex, judge, std::slice::from_ref(&bench.bin))
        });
        assert!(
            matches!(refused, Some(Err(Blocked::Skipped))),
            "{refused:?}"
        );
    }

    /// A start asked for while a look runs is left to that look, even when the look ends before the judgement would.
    #[test]
    fn a_start_asked_for_while_a_look_runs_is_left_to_that_look() {
        let (bench, looks, _) = moved_on("looks-race-running");
        let running = looks.start(Reason::CheckAgain, Instant::now()).unwrap();
        let raced = bench.judge_racing(
            || bench.setup(|setup| running.run(setup)),
            |judge| looks.before_start(Runs::Codex, judge, &[]),
        );
        assert!(raced.is_none(), "{raced:?}");
    }
}
