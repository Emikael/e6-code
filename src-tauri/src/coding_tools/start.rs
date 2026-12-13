//! Starts Claude Code or Codex to ask its version or whether it is signed in (BD-009, "Version and signed in" and "A
//! clean start").

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::account::Account;
use super::changeable::Judge;
use super::finder::Blocked;
use super::folders::Searched;

/// The tools that E6 Code starts in this phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runs {
    ClaudeCode,
    Codex,
}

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
    /// The basic variables for `account`.
    pub fn of(account: &Account, tmpdir: PathBuf, lang: OsString) -> Basics {
        let _ = (account, tmpdir, lang);
        todo!()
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
    program: &Path,
    searched: &Searched,
    judge: &Judge,
    start: &Start,
) -> Result<Option<String>, Blocked> {
    let _ = (tool, program, searched, judge, start);
    todo!()
}

/// Whether the tool is signed in, from how its documented check ended. Judges as `version` does.
pub fn signed_in(
    tool: Runs,
    program: &Path,
    searched: &Searched,
    judge: &Judge,
    start: &Start,
) -> Result<SignedIn, Blocked> {
    let _ = (tool, program, searched, judge, start);
    todo!()
}

/// The version number on the first line of a tool's answer: two to four dot-separated numbers, with an optional short
/// suffix, at most 32 characters.
pub fn version_number(answer: &[u8]) -> Option<String> {
    let _ = answer;
    todo!()
}

#[cfg(test)]
mod tests {
    use super::{Basics, Runs, SignedIn, Start, signed_in, version, version_number};
    use crate::coding_tools::account::Account;
    use crate::coding_tools::changeable::{Judge, Why};
    use crate::coding_tools::finder::Blocked;
    use crate::coding_tools::folders::Searched;
    use crate::coding_tools::mac::Users;
    use crate::coding_tools::testing::{Below, Folder};
    use std::collections::BTreeSet;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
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
            let reader = Below::new(self.top.path());
            let users = Users::read();
            // SAFETY: getuid can't fail.
            let user = unsafe { libc::getuid() };
            let judge = Judge {
                user,
                accounts: &users,
                reader: &reader,
            };
            let list = std::env::join_paths(folders).unwrap();
            let searched = Searched::new(&list, &[], &reader);
            let start = Start {
                basics: &self.basics,
                folder: &self.empty,
                limit,
            };
            asking(&searched, &judge, &start)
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

    #[test]
    fn the_basic_variables_come_from_the_account() {
        let account = Account {
            name: "ana".into(),
            home: "/Users/ana".into(),
            shell: "/bin/bash".into(),
        };
        assert_eq!(
            Basics::of(&account, "/var/folders/x/T".into(), "pl_PL.UTF-8".into()),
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
                    if read line; then echo input > \"$R/stdin\"; else echo none > \"$R/stdin\"; fi\n\
                    echo '2.1.89 (Claude Code)'";
        let tool = bench.stand_in(&bench.bin, "claude", body);
        let answer = bench.ask(&[&bench.bin, &extra], LIMIT, |searched, judge, start| {
            // The list is judged again right before the start.
            open_to_all(&extra);
            version(Runs::ClaudeCode, &tool, searched, judge, start)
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

    #[test]
    fn each_tool_is_asked_only_its_version_and_its_documented_check() {
        let bench = Bench::new("questions");
        let body = "echo \"$@\" >> \"$R/$(/usr/bin/basename \"$0\")\"\necho 1.0.0";
        let claude = bench.stand_in(&bench.bin, "claude", body);
        let codex = bench.stand_in(&bench.bin, "codex", body);
        bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            for (tool, program) in [(Runs::ClaudeCode, &claude), (Runs::Codex, &codex)] {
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
                signed_in(Runs::ClaudeCode, &tool, searched, judge, start)
            });
            assert_eq!(answer, Ok(expected), "{body}");
        }
        let missing = bench.bin.join("codex");
        let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
            signed_in(Runs::Codex, &missing, searched, judge, start)
        });
        assert!(answer.is_err());
    }

    #[test]
    fn a_failed_or_silent_version_question_gives_no_version() {
        let bench = Bench::new("no-version");
        for body in ["exit 3", "echo 'not a version'", "echo 1.2.3 >&2"] {
            let tool = bench.stand_in(&bench.bin, "codex", body);
            let answer = bench.ask(&[&bench.bin], LIMIT, |searched, judge, start| {
                version(Runs::Codex, &tool, searched, judge, start)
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
            |searched, judge, start| signed_in(Runs::ClaudeCode, &tool, searched, judge, start),
        );
        assert_eq!(answer, Ok(SignedIn::CantTell));
        assert!(began.elapsed() < Duration::from_secs(5));
        assert!(gone(&bench.recorded("child").unwrap()));

        let tool = bench.stand_in(&bench.bin, "codex", body);
        let answer = bench.ask(
            &[&bench.bin],
            Duration::from_millis(500),
            |searched, judge, start| version(Runs::Codex, &tool, searched, judge, start),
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
            version(Runs::ClaudeCode, &tool, searched, judge, start)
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
            signed_in(Runs::ClaudeCode, &tool, searched, judge, start)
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
