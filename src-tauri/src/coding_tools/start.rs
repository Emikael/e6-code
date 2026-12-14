//! Starts Claude Code or Codex to ask its version or whether it is signed in (BD-009, "Version and signed in" and "A
//! clean start").

use std::ffi::{OsStr, OsString};
use std::io::{self, Read};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use super::Runs;
use super::account::{Account, login_shell};
use super::changeable::Judge;
use super::finder::{Blocked, Change, Judged, Launch, Program, may_start};
use super::folders::{Cleaned, Searched};

/// The basic variables that a started tool gets, besides the cleaned folder list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Basics {
    pub home: PathBuf,
    pub user: OsString,
    pub tmpdir: PathBuf,
    pub lang: OsString,
    pub shell: PathBuf,
}

impl Basics {
    /// The basic variables for `account`. Its shell counts only when `etc_shells` lists it.
    pub fn of(account: &Account, etc_shells: &str, tmpdir: PathBuf, lang: OsString) -> Basics {
        Basics {
            home: account.home.clone(),
            user: account.name.clone(),
            tmpdir,
            lang,
            shell: login_shell(&account.shell, etc_shells),
        }
    }

    fn variables(&self) -> [(&'static str, &OsStr); 6] {
        [
            ("HOME", self.home.as_os_str()),
            ("USER", &self.user),
            ("LOGNAME", &self.user),
            ("TMPDIR", self.tmpdir.as_os_str()),
            ("LANG", &self.lang),
            ("SHELL", self.shell.as_os_str()),
        ]
    }
}

/// How E6 Code starts a tool: with which variables, in which folder, and for how long at most.
pub struct Start<'a> {
    pub basics: &'a Basics,
    /// An empty folder of E6 Code's own, outside every repository.
    pub folder: &'a Path,
    pub limit: Duration,
}

/// What a sign-in check answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignedIn {
    Yes,
    No,
    CantTell,
}

/// The tool's version number, when it answers one. Judges the program and the folder list again first, and starts
/// nothing when either fails.
pub fn version(
    tool: Runs,
    program: &Program,
    searched: &Searched,
    judge: &Judge,
    start: &Start,
) -> Result<Option<String>, Blocked> {
    let (judged, cleaned) = judged_again(program, searched, judge)?;
    let ended = run(
        &judged.start,
        tool.version_question(),
        &cleaned,
        start,
        Keep::Answer(ANSWER_CAP),
    );
    Ok(match ended {
        Ended::Exited(0, answer) => version_number(&answer),
        _ => None,
    })
}

/// Whether the tool is signed in, from how its documented check ended. Judges as `version` does.
pub fn signed_in(
    tool: Runs,
    program: &Program,
    searched: &Searched,
    judge: &Judge,
    start: &Start,
) -> Result<SignedIn, Blocked> {
    let (judged, cleaned) = judged_again(program, searched, judge)?;
    Ok(
        match run(&judged.start, tool.check(), &cleaned, start, Keep::Nothing) {
            Ended::Exited(0, _) => SignedIn::Yes,
            Ended::Exited(1, _) => SignedIn::No,
            _ => SignedIn::CantTell,
        },
    )
}

/// What a tool answered to both questions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub version: Option<String>,
    pub signed_in: SignedIn,
}

/// Asks the tool its version and then whether it is signed in, both within the one limit of `start`.
pub fn ask(
    tool: Runs,
    program: &Program,
    searched: &Searched,
    judge: &Judge,
    start: &Start,
) -> Result<Answer, Blocked> {
    let deadline = Instant::now() + start.limit;
    let version = version(tool, program, searched, judge, start)?;
    let left = deadline.saturating_duration_since(Instant::now());
    let signed_in = if left.is_zero() {
        SignedIn::CantTell
    } else {
        let start = Start {
            limit: left,
            ..*start
        };
        signed_in(tool, program, searched, judge, &start)?
    };
    Ok(Answer { version, signed_in })
}

impl Runs {
    /// The tool's version question. Claude Code's reference documents it; Codex's pages don't, so QA confirms it
    /// (decision 0011).
    fn version_question(self) -> &'static [&'static str] {
        &["--version"]
    }

    /// The tool's documented sign-in check (BD-009, the table of tools).
    fn check(self) -> &'static [&'static str] {
        match self {
            Runs::ClaudeCode => &["auth", "status"],
            Runs::Codex => &["login", "status"],
        }
    }
}

/// Judges the program and the folders of the list again, right before a start, and gives what to start and the
/// cleaned list.
fn judged_again(
    program: &Program,
    searched: &Searched,
    judge: &Judge,
) -> Result<(Judged, Cleaned), Blocked> {
    let cleaned = searched.cleaned(judge);
    let judged = may_start(program, &cleaned, searched.skipped(), judge)?;
    Ok((judged, cleaned))
}

/// The most of a version answer that E6 Code reads.
const ANSWER_CAP: u64 = 4096;

/// How long E6 Code waits, after a tool ends, for the rest of what it printed.
const DRAIN: Duration = Duration::from_millis(200);

/// How often E6 Code looks whether a started tool has ended.
const POLL: Duration = Duration::from_millis(20);

/// Whether a start keeps what the program prints, and how much of it at most.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Keep {
    Answer(u64),
    Nothing,
}

/// How a started program ended, with the start of what it printed when that was kept.
pub(super) enum Ended {
    Exited(i32, Vec<u8>),
    Other,
    NotStarted,
}

/// Starts `what`, a judged program and its own words, with `arguments` and the cleaned folder list, cleanly, and ends
/// its whole process group once it ends or the limit passes.
pub(super) fn run(
    what: &Launch,
    arguments: &[&str],
    cleaned: &Cleaned,
    start: &Start,
    keep: Keep,
) -> Ended {
    let mut command = crate::program::command(what.path());
    command
        .arg0(what.name())
        .args(what.words())
        .args(arguments)
        .env_clear()
        .envs(start.basics.variables())
        .env("PATH", cleaned.to_path());
    for change in what.changes() {
        match change {
            Change::Clear => command.env_clear(),
            Change::Remove(name) => command.env_remove(name),
        };
    }
    command
        .current_dir(start.folder)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(match keep {
            Keep::Answer(_) => Stdio::piped(),
            Keep::Nothing => Stdio::null(),
        });
    // SAFETY: `new_session` runs between fork and exec and makes one async-signal-safe call (setsid is on Apple's list
    // in sigaction(2)); it allocates nothing.
    unsafe { command.pre_exec(new_session) };
    let Ok(mut child) = command.spawn() else {
        return Ended::NotStarted;
    };
    let cap = match keep {
        Keep::Answer(cap) => cap,
        Keep::Nothing => 0,
    };
    // What has arrived so far, read as it comes: a process outside the group can keep the output open after the tool
    // ends.
    let answer = Arc::new(Mutex::new(Vec::new()));
    // Set once the answer is taken: what comes after it is no longer read, and the output is closed.
    let taken = Arc::new(AtomicBool::new(false));
    let read_all = child.stdout.take().map(|out| {
        let (sender, receiver) = mpsc::channel();
        let answer = Arc::clone(&answer);
        let taken = Arc::clone(&taken);
        std::thread::spawn(move || {
            // Read to the end, so that a long answer never fills the pipe and holds the tool up, and keep only the
            // first `cap` bytes. Stop at the first read after the answer is taken: closing the output ends a process
            // outside the group that still writes to it (a write to a closed pipe ends the writer).
            let mut out = out;
            let mut chunk = [0_u8; 1024];
            while let Ok(count @ 1..) = out.read(&mut chunk) {
                if taken.load(Ordering::Acquire) {
                    break;
                }
                let mut answer = answer.lock().unwrap_or_else(PoisonError::into_inner);
                let room = usize::try_from(cap)
                    .unwrap_or(usize::MAX)
                    .saturating_sub(answer.len());
                answer.extend_from_slice(&chunk[..count.min(room)]);
            }
            let _ = sender.send(());
        });
        receiver
    });
    let Ok(pid) = libc::pid_t::try_from(child.id()) else {
        let _ = child.kill();
        let _ = child.wait();
        return Ended::NotStarted;
    };
    let deadline = Instant::now() + start.limit;
    let in_time = loop {
        if ended_unreaped(pid) {
            break true;
        }
        if Instant::now() >= deadline {
            break false;
        }
        std::thread::sleep(POLL);
    };
    // The tool is the leader of its own group, and isn't reaped yet, so the group can't be another one's.
    // SAFETY: killpg only sends a signal.
    unsafe { libc::killpg(pid, libc::SIGKILL) };
    let status = child.wait();
    if let Some(receiver) = read_all {
        let _ = receiver.recv_timeout(DRAIN);
    }
    let answer = std::mem::take(&mut *answer.lock().unwrap_or_else(PoisonError::into_inner));
    taken.store(true, Ordering::Release);
    match status.ok().and_then(|status| status.code()) {
        Some(code) if in_time => Ended::Exited(code, answer),
        _ => Ended::Other,
    }
}

/// In a new process, before it runs its program: a session of its own, so that it has no terminal and its group can be
/// ended as one.
fn new_session() -> io::Result<()> {
    // SAFETY: setsid has no arguments and changes only this process.
    if unsafe { libc::setsid() } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Whether the process `pid` has ended, without reaping it. An error counts as ended.
fn ended_unreaped(pid: libc::pid_t) -> bool {
    // SAFETY: an all-zero siginfo_t is a valid value to be written over.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let Ok(id) = libc::id_t::try_from(pid) else {
        return true;
    };
    // SAFETY: waitid writes only to `info`, which lives until it returns. WNOWAIT leaves the process to be reaped.
    let status = unsafe {
        libc::waitid(
            libc::P_PID,
            id,
            &mut info,
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        )
    };
    status == -1 || info.si_pid == pid
}

/// The version number on the first line of a tool's answer: two to four dot-separated numbers, with an optional short
/// suffix, at most 32 characters.
pub fn version_number(answer: &[u8]) -> Option<String> {
    let line = answer.split(|byte| *byte == b'\n').next()?;
    String::from_utf8_lossy(line)
        .split_whitespace()
        .find_map(|word| {
            let word = word.strip_prefix('v').unwrap_or(word);
            shaped(word).then(|| word.to_owned())
        })
}

/// Whether `word` is two to four dot-separated numbers, with an optional suffix after `-`, at most 32 characters.
fn shaped(word: &str) -> bool {
    let (numbers, suffix) = word
        .split_once('-')
        .map_or((word, None), |(n, s)| (n, Some(s)));
    let parts: Vec<&str> = numbers.split('.').collect();
    word.len() <= 32
        && (2..=4).contains(&parts.len())
        && parts.iter().all(|part| {
            (1..=9).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
        })
        && suffix.is_none_or(|suffix| {
            (1..=16).contains(&suffix.len())
                && suffix
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.')
        })
}

#[cfg(test)]
mod tests {
    use super::{
        ANSWER_CAP, Answer, Basics, Ended, Keep, SignedIn, Start, ask, judged_again, run,
        signed_in, version, version_number,
    };
    use crate::coding_tools::Runs;
    use crate::coding_tools::account::Account;
    use crate::coding_tools::changeable::{Facts, Judge, Reader, Why};
    use crate::coding_tools::finder::{Blocked, Program, may_start};
    use crate::coding_tools::folders::{Searched, Skipped};
    use crate::coding_tools::mac::Users;
    use crate::coding_tools::testing::{Below, Folder, PipeOnInput, name_printer};
    use std::collections::BTreeSet;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    /// Stand-in tools in a safe folder, a folder they record into, and E6 Code's empty start folder.
    struct Bench {
        top: Folder,
        bin: PathBuf,
        record: PathBuf,
        empty: PathBuf,
        basics: Basics,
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
            Bench {
                top,
                bin,
                record,
                empty,
                basics,
            }
        }

        /// A stand-in named `name` in `folder` that runs `body` in /bin/sh, where `$R` is the record folder.
        fn stand_in(&self, folder: &Path, name: &str, body: &str) -> PathBuf {
            let path = folder.join(name);
            let text = format!("#!/bin/sh\nR='{}'\n{body}\n", self.record.display());
            std::fs::write(&path, text).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        }

        fn ask<T>(
            &self,
            folders: &[&Path],
            limit: Duration,
            asking: impl FnOnce(&Searched, &Judge, &Start) -> T,
        ) -> T {
            self.ask_reading(&Below::new(self.top.path()), folders, limit, asking)
        }

        /// As `ask`, with the files read through `reader`.
        fn ask_reading<T>(
            &self,
            reader: &dyn Reader,
            folders: &[&Path],
            limit: Duration,
            asking: impl FnOnce(&Searched, &Judge, &Start) -> T,
        ) -> T {
            let users = Users::this_mac();
            // SAFETY: getuid can't fail.
            let user = unsafe { libc::getuid() };
            let judge = Judge {
                user,
                accounts: &users,
                reader,
            };
            let list = std::env::join_paths(folders).unwrap();
            let searched = Searched::new(&list, &Skipped::default(), reader);
            let start = Start {
                basics: &self.basics,
                folder: &self.empty,
                limit,
            };
            asking(&searched, &judge, &start)
        }

        fn name_printer(&self, path: &Path) -> PathBuf {
            name_printer(path)
        }

        /// A script named `name` in the tools' folder whose first line is `line`.
        fn script(&self, name: &str, line: &str) -> PathBuf {
            let path = self.bin.join(name);
            std::fs::write(&path, format!("{line}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        }

        fn recorded(&self, name: &str) -> Option<String> {
            std::fs::read_to_string(self.record.join(name)).ok()
        }
    }

    const LIMIT: Duration = Duration::from_secs(10);

    fn open_to_all(path: &Path) {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o777)).unwrap();
    }

    /// Waits up to 3 seconds for the process `pid` to be gone.
    fn gone(pid: &str) -> bool {
        let pid: libc::pid_t = pid.trim().parse().unwrap();
        let until = Instant::now() + Duration::from_secs(3);
        while Instant::now() < until {
            // SAFETY: signal 0 sends nothing; it only asks whether the process exists.
            if unsafe { libc::kill(pid, 0) } == -1 {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    /// Version-manager shims pick their program by the name they were started by, so a program gets the name as it is
    /// written while the real path that was judged is what starts. E6 Code applies `env`'s words itself and doesn't
    /// start `env`.
    #[test]
    fn a_program_gets_the_name_as_written_while_the_judged_real_path_starts() {
        let bench = Bench::new("start-name");
        let safe = bench.top.folder("safe");
        let printer = bench.name_printer(&safe.join("printer"));
        let node = safe.join("node");
        std::os::unix::fs::symlink(&printer, &node).unwrap();
        let printed = |tool: &Path| -> Vec<String> {
            bench.ask(&[&safe, &bench.bin], LIMIT, |searched, judge, start| {
                let cleaned = searched.cleaned(judge);
                let judged =
                    may_start(&Program::at(tool), &cleaned, searched.skipped(), judge).unwrap();
                match run(&judged.start, &[], &cleaned, start, Keep::Answer(4096)) {
                    Ended::Exited(0, answer) => String::from_utf8(answer)
                        .unwrap()
                        .lines()
                        .map(str::to_owned)
                        .collect(),
                    _ => panic!("{tool:?} didn't end well"),
                }
            })
        };
        let through_env = bench.script("codex", "#!/usr/bin/env -i node");
        assert_eq!(printed(&through_env), ["node"]);
        let plain_env = bench.script("grok", "#!/usr/bin/env node");
        assert_eq!(printed(&plain_env)[0], "node");
        let direct = bench.script("claude", &format!("#!{}", node.display()));
        assert_eq!(printed(&direct)[0], node.display().to_string());
        let linked_tool = bench.bin.join("opencode");
        std::os::unix::fs::symlink(&node, &linked_tool).unwrap();
        assert_eq!(printed(&linked_tool)[0], linked_tool.display().to_string());
    }

    #[test]
    fn a_tool_reached_through_a_link_is_started_at_the_real_path_that_was_judged() {
        let bench = Bench::new("start-link");
        let tool = bench.stand_in(
            &bench.bin,
            "codex",
            "echo \"$0\" >> \"$R/zero\"\necho 0.98.0",
        );
        let links = bench.top.folder("links");
        let link = links.join("codex");
        std::os::unix::fs::symlink(&tool, &link).unwrap();
        let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            ask(Runs::Codex, &Program::at(&link), searched, judge, start)
        });
        assert!(answer.is_ok());
        let line = format!("{}\n", tool.display());
        assert_eq!(bench.recorded("zero"), Some(line.repeat(2)));
    }

    /// Reads as `Below` does, but once it has told where `link` leads, points the link at `then`: another user who can
    /// change a link would do this between the judgement and the start.
    struct Swapping {
        below: Below,
        link: PathBuf,
        then: PathBuf,
        swapped: AtomicBool,
    }

    impl Reader for Swapping {
        fn facts(&self, path: &Path) -> std::io::Result<Facts> {
            self.below.facts(path)
        }

        fn real(&self, path: &Path) -> std::io::Result<PathBuf> {
            let real = self.below.real(path);
            if path == self.link && !self.swapped.swap(true, Ordering::SeqCst) {
                std::fs::remove_file(&self.link).unwrap();
                std::os::unix::fs::symlink(&self.then, &self.link).unwrap();
            }
            real
        }
    }

    #[test]
    fn a_scripts_interpreter_is_started_at_the_real_path_that_was_judged_not_by_the_name_in_the_script()
     {
        let bench = Bench::new("start-interpreter-link");
        let links = bench.top.folder("links");
        let sh = links.join("sh");
        std::os::unix::fs::symlink("/bin/sh", &sh).unwrap();
        let tool = bench.bin.join("codex");
        let text = format!(
            "#!{}\necho ran > '{}/ran'\n",
            sh.display(),
            bench.record.display()
        );
        std::fs::write(&tool, text).unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        let reader = Swapping {
            below: Below::new(bench.top.path()),
            link: sh.clone(),
            then: PathBuf::from("/usr/bin/false"),
            swapped: AtomicBool::new(false),
        };
        let answer = bench.ask_reading(&reader, &[&bench.bin], LIMIT, |searched, judge, start| {
            signed_in(Runs::Codex, &Program::at(&tool), searched, judge, start)
        });
        assert!(reader.swapped.load(Ordering::SeqCst), "the link was judged");
        assert_eq!(
            std::fs::read_link(&sh).unwrap(),
            Path::new("/usr/bin/false")
        );
        assert_eq!(answer, Ok(SignedIn::Yes));
        assert_eq!(bench.recorded("ran"), Some("ran\n".to_owned()));
    }

    #[test]
    fn the_basic_variables_come_from_the_account() {
        let account = Account {
            name: "ana".into(),
            home: "/Users/ana".into(),
            shell: "/bin/bash".into(),
        };
        assert_eq!(
            Basics::of(
                &account,
                "/bin/zsh\n/bin/bash\n",
                "/var/folders/x/T".into(),
                "pl_PL.UTF-8".into()
            ),
            Basics {
                home: "/Users/ana".into(),
                user: "ana".into(),
                tmpdir: "/var/folders/x/T".into(),
                lang: "pl_PL.UTF-8".into(),
                shell: "/bin/bash".into(),
            }
        );
    }

    #[test]
    fn a_shell_that_etc_shells_doesnt_list_gives_way_to_zsh() {
        let account = Account {
            name: "ana".into(),
            home: "/Users/ana".into(),
            shell: "/Users/ana/bin/myshell".into(),
        };
        let basics = Basics::of(&account, "/bin/zsh\n/bin/bash\n", "/tmp".into(), "C".into());
        assert_eq!(basics.shell, Path::new("/bin/zsh"));
    }

    #[test]
    fn both_questions_share_one_limit() {
        let bench = Bench::new("one-limit");
        let tool = bench.stand_in(
            &bench.bin,
            "claude",
            "echo \"$@\" >> \"$R/runs\"\n/bin/sleep 30",
        );
        let began = Instant::now();
        let answer = bench.ask(
            &[&bench.bin],
            Duration::from_millis(2000),
            |searched, judge, start| {
                ask(
                    Runs::ClaudeCode,
                    &Program::at(&tool),
                    searched,
                    judge,
                    start,
                )
            },
        );
        assert_eq!(
            answer,
            Ok(Answer {
                version: None,
                signed_in: SignedIn::CantTell
            })
        );
        assert!(
            began.elapsed() < Duration::from_millis(3500),
            "{:?}",
            began.elapsed()
        );

        let tool = bench.stand_in(
            &bench.bin,
            "codex",
            "case \"$1\" in --version) echo 'codex-cli 0.98.0';; *) exit 1;; esac",
        );
        let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            ask(Runs::Codex, &Program::at(&tool), searched, judge, start)
        });
        assert_eq!(
            answer,
            Ok(Answer {
                version: Some("0.98.0".to_owned()),
                signed_in: SignedIn::No
            })
        );
    }

    /// The check gets only what the version question left of the one limit.
    #[test]
    fn the_check_is_cut_at_what_the_version_question_left_of_the_limit() {
        let bench = Bench::new("limit-left");
        let tool = bench.stand_in(
            &bench.bin,
            "claude",
            "case \"$1\" in --version) /bin/sleep 2; echo 1.2.3;; *) /bin/sleep 30;; esac",
        );
        let began = Instant::now();
        let answer = bench.ask(
            &[&bench.bin],
            Duration::from_millis(3000),
            |searched, judge, start| {
                ask(
                    Runs::ClaudeCode,
                    &Program::at(&tool),
                    searched,
                    judge,
                    start,
                )
            },
        );
        assert_eq!(
            answer,
            Ok(Answer {
                version: Some("1.2.3".to_owned()),
                signed_in: SignedIn::CantTell
            })
        );
        // The check alone would take the whole 3 seconds if it got the full limit again.
        assert!(
            began.elapsed() < Duration::from_millis(4500),
            "{:?}",
            began.elapsed()
        );
    }

    /// A tool that prints far more than E6 Code keeps still gets to write it all and end well, so its version counts.
    #[test]
    fn a_long_answer_is_read_to_its_end_and_its_version_still_counts() {
        let bench = Bench::new("long-answer");
        let tool = bench.stand_in(
            &bench.bin,
            "codex",
            "echo 'codex-cli 0.98.0'\nexec /usr/bin/perl -e 'print \"x\" x 300000'",
        );
        let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            version(Runs::Codex, &Program::at(&tool), searched, judge, start)
        });
        assert_eq!(answer, Ok(Some("0.98.0".to_owned())));
    }

    #[test]
    fn an_answer_counts_even_when_something_outside_the_group_keeps_the_output_open() {
        let bench = Bench::new("detached");
        // The helper leaves the group before the stand-in answers, so ending the group can't end it.
        let body = "/usr/bin/perl -MPOSIX -e 'setsid(); open(my $f, \">\", $ARGV[0]); close($f); sleep 30' \
                    \"$R/detached\" &\n\
                    echo $! > \"$R/helper\"\n\
                    while [ ! -f \"$R/detached\" ]; do /bin/sleep 0.05; done\n\
                    echo 1.2.3";
        let tool = bench.stand_in(&bench.bin, "claude", body);
        let began = Instant::now();
        let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            version(
                Runs::ClaudeCode,
                &Program::at(&tool),
                searched,
                judge,
                start,
            )
        });
        let helper: libc::pid_t = bench.recorded("helper").unwrap().trim().parse().unwrap();
        // SAFETY: the helper is this test's own; SIGKILL only ends it.
        unsafe { libc::kill(helper, libc::SIGKILL) };
        assert_eq!(answer, Ok(Some("1.2.3".to_owned())));
        assert!(
            began.elapsed() < Duration::from_secs(2),
            "{:?}",
            began.elapsed()
        );
    }

    /// Review r2 of part A, nit 1: once the tool has ended and the 200 ms for its answer have passed, the output is no
    /// longer read, so a process outside the group that keeps writing to it is cut off, and the reader ends.
    #[test]
    fn the_output_is_no_longer_read_after_the_tool_ends_and_its_answer_is_taken() {
        let bench = Bench::new("detached-writer");
        // The helper leaves the group before the stand-in answers, waits until the test has the answer, then writes until
        // its output is closed.
        let body = "/usr/bin/perl -MPOSIX -e 'setsid(); $| = 1; open(my $f, \">\", $ARGV[0]); close($f); \
                    until (-e $ARGV[1]) { select(undef, undef, undef, 0.05) } while (1) { print \"x\" x 4096; select(undef, undef, undef, 0.02) }' \"$R/detached\" \"$R/taken\" &\n\
                    echo $! > \"$R/helper\"\n\
                    while [ ! -f \"$R/detached\" ]; do /bin/sleep 0.05; done\n\
                    echo 1.2.3";
        let tool = bench.stand_in(&bench.bin, "claude", body);
        let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            version(
                Runs::ClaudeCode,
                &Program::at(&tool),
                searched,
                judge,
                start,
            )
        });
        let helper = bench.recorded("helper").unwrap();
        std::fs::write(bench.record.join("taken"), "").unwrap();
        let cut_off = gone(&helper);
        let pid: libc::pid_t = helper.trim().parse().unwrap();
        // SAFETY: the helper is this test's own; SIGKILL only ends it.
        unsafe { libc::kill(pid, libc::SIGKILL) };
        assert_eq!(answer, Ok(Some("1.2.3".to_owned())));
        assert!(cut_off, "the helper still writes to an output that is read");
    }

    #[test]
    fn only_a_version_number_of_a_short_fixed_shape_is_kept() {
        assert_eq!(
            version_number(b"2.1.89 (Claude Code)\n").as_deref(),
            Some("2.1.89")
        );
        assert_eq!(
            version_number(b"codex-cli 0.98.0\n").as_deref(),
            Some("0.98.0")
        );
        assert_eq!(
            version_number(b"v1.2.3-beta.1\n").as_deref(),
            Some("1.2.3-beta.1")
        );
        assert_eq!(version_number(b"1.2.3.4").as_deref(), Some("1.2.3.4"));
        assert_eq!(version_number(b""), None);
        assert_eq!(version_number(b"42\n"), None);
        assert_eq!(version_number(b"1.2.3.4.5\n"), None);
        assert_eq!(version_number(b"signed in as ana@example.com\n"), None);
        assert_eq!(version_number(b"Welcome!\n2.1.89\n"), None);
        assert_eq!(version_number(b"1.2.3-averyveryverylongsuffixtext\n"), None);
        assert_eq!(version_number(b"1.2.3-<b>\n"), None);
        assert_eq!(
            version_number(b"\xff\xfe 1.2.3\n").as_deref(),
            Some("1.2.3")
        );
    }

    #[test]
    fn a_tool_starts_with_only_the_basic_variables_and_the_cleaned_list_in_e6s_folder_with_no_input()
     {
        let bench = Bench::new("clean-start");
        let extra = bench.top.folder("extra");
        let body = "/usr/bin/env > \"$R/env\"\n/bin/pwd -P > \"$R/pwd\"\n\
                    if [ /dev/stdin -ef /dev/null ]; then echo none > \"$R/stdin\"; else echo other > \"$R/stdin\"; fi\n\
                    echo '2.1.89 (Claude Code)'";
        let tool = bench.stand_in(&bench.bin, "claude", body);
        // E6 Code's own input is a pipe here, so that a tool that kept it would be seen.
        let _input = PipeOnInput::new();
        let answer = bench.ask(&[&bench.bin, &extra], LIMIT, |searched, judge, start| {
            // The list is judged again right before the start.
            open_to_all(&extra);
            version(
                Runs::ClaudeCode,
                &Program::at(&tool),
                searched,
                judge,
                start,
            )
        });
        assert_eq!(answer, Ok(Some("2.1.89".to_owned())));

        let env = bench.recorded("env").unwrap();
        let names: BTreeSet<&str> = env
            .lines()
            .filter_map(|line| line.split('=').next())
            .collect();
        // sh itself sets PWD, SHLVL, OLDPWD and _.
        let allowed = [
            "HOME", "USER", "LOGNAME", "TMPDIR", "LANG", "SHELL", "PATH", "PWD", "SHLVL", "OLDPWD",
            "_",
        ];
        assert!(names.iter().all(|name| allowed.contains(name)), "{names:?}");
        assert!(
            env.lines()
                .any(|l| l == format!("PATH={}", bench.bin.display()))
        );
        assert!(
            env.lines()
                .any(|l| l == format!("HOME={}", bench.basics.home.display()))
        );
        assert!(env.lines().any(|l| l == "USER=e6-test"));
        assert!(env.lines().any(|l| l == "LOGNAME=e6-test"));
        assert!(
            env.lines()
                .any(|l| l == format!("TMPDIR={}", bench.basics.tmpdir.display()))
        );
        assert!(env.lines().any(|l| l == "LANG=en_US.UTF-8"));
        assert!(env.lines().any(|l| l == "SHELL=/bin/zsh"));
        assert_eq!(
            bench.recorded("pwd").unwrap().trim_end(),
            bench.empty.display().to_string()
        );
        assert_eq!(bench.recorded("stdin").unwrap().trim_end(), "none");
    }

    /// E6 Code reads a long answer to its end, so that the tool isn't held up by a full pipe, and keeps only its start.
    #[test]
    fn a_long_answer_is_read_to_its_end_and_only_its_start_is_kept() {
        let bench = Bench::new("kept-start");
        let tool = bench.stand_in(
            &bench.bin,
            "claude",
            &format!(
                "echo '2.1.89 (Claude Code)'\n/usr/bin/head -c {} /dev/zero",
                ANSWER_CAP + 1024 * 1024 + 1
            ),
        );
        let ended = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            let (judged, cleaned) = judged_again(&Program::at(&tool), searched, judge).unwrap();
            run(
                &judged.start,
                &[],
                &cleaned,
                start,
                Keep::Answer(ANSWER_CAP),
            )
        });
        let Ended::Exited(0, answer) = ended else {
            panic!("the tool didn't end in time");
        };
        assert_eq!(answer.len(), usize::try_from(ANSWER_CAP).unwrap());
        assert_eq!(version_number(&answer).as_deref(), Some("2.1.89"));
    }

    #[test]
    fn each_tool_is_asked_only_its_version_and_its_documented_check() {
        let bench = Bench::new("questions");
        let body = "echo \"$@\" >> \"$R/$(/usr/bin/basename \"$0\")\"\necho 1.0.0";
        let claude = bench.stand_in(&bench.bin, "claude", body);
        let codex = bench.stand_in(&bench.bin, "codex", body);
        bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            for (tool, program) in [(Runs::ClaudeCode, &claude), (Runs::Codex, &codex)] {
                let program = &Program::at(program);
                version(tool, program, searched, judge, start).unwrap();
                signed_in(tool, program, searched, judge, start).unwrap();
            }
        });
        assert_eq!(
            bench.recorded("claude").unwrap(),
            "--version\nauth status\n"
        );
        assert_eq!(
            bench.recorded("codex").unwrap(),
            "--version\nlogin status\n"
        );
    }

    #[test]
    fn signed_in_is_read_only_from_how_the_check_ended() {
        let bench = Bench::new("signed-in");
        let cases = [
            (
                "echo '{\"email\":\"ana@example.com\"}'; exit 0",
                SignedIn::Yes,
            ),
            ("exit 1", SignedIn::No),
            ("exit 2", SignedIn::CantTell),
            ("kill -TERM $$", SignedIn::CantTell),
        ];
        for (body, expected) in cases {
            let tool = bench.stand_in(&bench.bin, "claude", body);
            let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
                signed_in(
                    Runs::ClaudeCode,
                    &Program::at(&tool),
                    searched,
                    judge,
                    start,
                )
            });
            assert_eq!(answer, Ok(expected), "{body}");
        }
        let missing = bench.bin.join("codex");
        let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            signed_in(Runs::Codex, &Program::at(&missing), searched, judge, start)
        });
        assert!(answer.is_err());
    }

    #[test]
    fn a_failed_or_silent_version_question_gives_no_version() {
        let bench = Bench::new("no-version");
        for body in ["exit 3", "echo 'not a version'", "echo 1.2.3 >&2"] {
            let tool = bench.stand_in(&bench.bin, "codex", body);
            let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
                version(Runs::Codex, &Program::at(&tool), searched, judge, start)
            });
            assert_eq!(answer, Ok(None), "{body}");
        }
    }

    #[test]
    fn after_the_limit_e6_gives_up_and_ends_everything_the_tool_started() {
        let bench = Bench::new("limit");
        let body = "/bin/sleep 30 &\necho $! > \"$R/child\"\n/bin/sleep 30";
        let tool = bench.stand_in(&bench.bin, "claude", body);
        let began = Instant::now();
        let answer = bench.ask(
            &[&bench.bin],
            Duration::from_millis(500),
            |searched, judge, start| {
                signed_in(
                    Runs::ClaudeCode,
                    &Program::at(&tool),
                    searched,
                    judge,
                    start,
                )
            },
        );
        assert_eq!(answer, Ok(SignedIn::CantTell));
        assert!(began.elapsed() < Duration::from_secs(5));
        assert!(gone(&bench.recorded("child").unwrap()));

        let tool = bench.stand_in(&bench.bin, "codex", body);
        let answer = bench.ask(
            &[&bench.bin],
            Duration::from_millis(500),
            |searched, judge, start| {
                version(Runs::Codex, &Program::at(&tool), searched, judge, start)
            },
        );
        assert_eq!(answer, Ok(None));
        assert!(gone(&bench.recorded("child").unwrap()));
    }

    #[test]
    fn what_a_tool_leaves_running_after_it_answers_is_ended_too() {
        let bench = Bench::new("left-running");
        let body = "/bin/sleep 30 &\necho $! > \"$R/child\"\necho 1.2.3";
        let tool = bench.stand_in(&bench.bin, "claude", body);
        let began = Instant::now();
        let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            version(
                Runs::ClaudeCode,
                &Program::at(&tool),
                searched,
                judge,
                start,
            )
        });
        assert_eq!(answer, Ok(Some("1.2.3".to_owned())));
        assert!(began.elapsed() < Duration::from_secs(5));
        assert!(gone(&bench.recorded("child").unwrap()));
    }

    #[test]
    fn a_program_judged_changeable_right_before_the_start_is_not_started() {
        let bench = Bench::new("judged-again");
        let shared = bench.top.folder("shared");
        let tool = bench.stand_in(&shared, "claude", "echo ran > \"$R/ran\"\nexit 0");
        let answer = bench.ask(&[&shared], LIMIT, |searched, judge, start| {
            open_to_all(&shared);
            signed_in(
                Runs::ClaudeCode,
                &Program::at(&tool),
                searched,
                judge,
                start,
            )
        });
        match answer {
            Err(Blocked::Changeable(changeable)) => {
                assert_eq!(changeable.path, shared);
                assert_eq!(changeable.why, Why::Everyone);
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(bench.recorded("ran"), None);
    }
}
