//! Asks the user's login shell for its folder list, the way a new Terminal window would set it up (BD-009, "Finding a
//! tool").

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::changeable::Judge;
use super::finder::{Launch, Program, may_start};
use super::folders::{Cleaned, Searched, Skipped};
use super::start::{Ended, Keep, Start, run};

/// The folders that the install pages name, or that the installers they name use, searched when the shell gives no
/// answer (decision 0011). `~/.local/bin` is under the user's home folder.
pub const FALLBACK: [&str; 4] = [
    ".local/bin",
    "/opt/homebrew/bin",
    "/usr/local/bin",
    "/opt/local/bin",
];

/// The folder list that `shell` sets up when it starts as a login shell, or none when it gives no answer within the
/// limit, or when the shell lies inside one of `skipped`. Only the list is taken from what the shell prints. tcsh and
/// csh take `-l` only as their sole word, so they start as login shells by a name that begins with `-`, as `login` starts
/// them; the other shells take `-i -l -c`.
pub fn ask(shell: &Path, skipped: &Skipped, start: &Start, judge: &Judge) -> Option<OsString> {
    let launch = may_start(&Program::at(shell), &Cleaned::default(), skipped, judge)
        .ok()?
        .start;
    let (launch, words): (_, &[&str]) = match login_name(shell, &launch) {
        Some(name) => (launch.named(name), &["-i", "-c"]),
        None => (launch, &["-i", "-l", "-c"]),
    };
    let mark = mark();
    let script = format!("printf '%s%s%s' '{mark}' \"$PATH\" '{mark}'");
    let answer = match run(
        &launch,
        &[words, &[script.as_str()]].concat(),
        &Searched::new(OsStr::new(BASE_PATH), &Skipped::default(), judge.reader).cleaned(judge),
        start,
        Keep::Answer(ANSWER_CAP),
    ) {
        Ended::Exited(_, answer) => answer,
        Ended::Other | Ended::NotStarted => return None,
    };
    let mark = mark.as_bytes();
    let from = find(&answer, mark)? + mark.len();
    let length = find(&answer[from..], mark)?;
    let list = &answer[from..from + length];
    (!list.is_empty() && !list.contains(&b'\n') && !list.contains(&0))
        .then(|| OsStr::from_bytes(list).to_owned())
}

/// The name that starts `shell` as a login shell when it is tcsh or csh, by the name as written or the name of the real
/// file that starts: `-` and the name as written. None for any other shell, and for a shell that is a script.
fn login_name(shell: &Path, launch: &Launch) -> Option<OsString> {
    let csh = |path: &Path| {
        path.file_name()
            .is_some_and(|name| name == "tcsh" || name == "csh")
    };
    if !launch.words().is_empty() || !(csh(shell) || csh(launch.path())) {
        return None;
    }
    let mut name = OsString::from("-");
    name.push(shell.file_name()?);
    Some(name)
}

/// The folder list that the shell starts with, before its start-up files set up the user's own.
const BASE_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

/// The most of the shell's answer that E6 Code reads.
const ANSWER_CAP: u64 = 256 * 1024;

/// A mark that start-up files can't guess: 16 random bytes as hex.
fn mark() -> String {
    let mut bytes = [0_u8; 16];
    // SAFETY: arc4random_buf writes exactly `bytes.len()` bytes into `bytes`.
    unsafe { libc::arc4random_buf(bytes.as_mut_ptr().cast(), bytes.len()) };
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("E6MARK{hex}")
}

/// Where `needle` first starts in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// The folders searched when the shell gives no answer.
pub fn fallback(home: &Path) -> OsString {
    let folders = FALLBACK.map(|folder| home.join(folder));
    std::env::join_paths(folders).unwrap_or_default()
}

/// The folder list that a look searches: the shell's, else the fallback.
pub fn search_list(shell: &Path, skipped: &Skipped, start: &Start, judge: &Judge) -> OsString {
    ask(shell, skipped, start, judge).unwrap_or_else(|| fallback(&start.basics.home))
}

#[cfg(test)]
mod tests {
    use super::{ask, fallback, search_list};
    use crate::coding_tools::changeable::Judge;
    use crate::coding_tools::folders::Skipped;
    use crate::coding_tools::mac::Users;
    use crate::coding_tools::start::{Basics, Start};
    use crate::coding_tools::testing::{Below, Folder, PipeOnInput, word_recorder};
    use std::collections::BTreeSet;
    use std::ffi::OsString;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    struct Bench {
        top: Folder,
        record: PathBuf,
        empty: PathBuf,
        basics: Basics,
    }

    impl Bench {
        fn new(label: &str) -> Bench {
            let top = Folder::new(label);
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
                record,
                empty,
                basics,
            }
        }

        /// A stand-in shell that runs `body` in /bin/sh, where `$R` is the record folder and `$4` is what E6 Code
        /// asked it to run.
        fn shell(&self, body: &str) -> PathBuf {
            let path = self.top.path().join("stand-in-shell");
            let text = format!("#!/bin/sh\nR='{}'\n{body}\n", self.record.display());
            std::fs::write(&path, text).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        }

        fn judged<T>(&self, limit: Duration, asking: impl FnOnce(&Start, &Judge) -> T) -> T {
            let reader = Below::new(self.top.path());
            let users = Users::this_mac();
            // SAFETY: getuid can't fail.
            let user = unsafe { libc::getuid() };
            let judge = Judge {
                user,
                accounts: &users,
                reader: &reader,
            };
            let start = Start {
                basics: &self.basics,
                folder: &self.empty,
                limit,
            };
            asking(&start, &judge)
        }

        fn ask(&self, shell: &Path, limit: Duration) -> Option<OsString> {
            self.ask_skipping(shell, &[], limit)
        }

        fn ask_skipping(
            &self,
            shell: &Path,
            skipped: &[PathBuf],
            limit: Duration,
        ) -> Option<OsString> {
            self.judged(limit, |start, judge| {
                ask(shell, &Skipped::new(skipped, judge.reader), start, judge)
            })
        }

        fn search_list(&self, shell: &Path, limit: Duration) -> OsString {
            self.judged(limit, |start, judge| {
                search_list(shell, &Skipped::default(), start, judge)
            })
        }

        fn recorded(&self, name: &str) -> Option<String> {
            std::fs::read_to_string(self.record.join(name)).ok()
        }
    }

    const LIMIT: Duration = Duration::from_secs(5);

    #[test]
    fn only_the_folder_list_is_taken_from_what_the_shell_prints() {
        let bench = Bench::new("shell-answer");
        let shell = bench.shell(
            "echo 'Welcome! Your token is abc'\nprintf 'no newline'\n\
             SECRET=abc; export SECRET\nPATH=/x/a:/x/b; export PATH\n\
             /bin/sh -c \"$4\"\necho 'Bye from start-up files'",
        );
        assert_eq!(bench.ask(&shell, LIMIT), Some("/x/a:/x/b".into()));
    }

    #[test]
    fn the_shell_starts_as_an_interactive_login_shell_cleanly_in_e6s_folder_with_no_input() {
        let bench = Bench::new("shell-start");
        let shell = bench.shell(
            "echo \"$1 $2 $3\" > \"$R/args\"\n/usr/bin/env > \"$R/env\"\n/bin/pwd -P > \"$R/pwd\"\n\
             if read line; then echo input > \"$R/stdin\"; else echo none > \"$R/stdin\"; fi\n\
             /bin/sh -c \"$4\"",
        );
        // E6 Code's own input is a pipe here, whatever the test runner gives, so that a shell that kept it would wait
        // for a line until its limit.
        let answer = {
            let _input = PipeOnInput::new();
            bench.ask(&shell, LIMIT)
        };
        assert!(answer.is_some());
        assert_eq!(bench.recorded("args").unwrap(), "-i -l -c\n");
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
                .any(|line| line == "PATH=/usr/bin:/bin:/usr/sbin:/sbin")
        );
        assert_eq!(
            bench.recorded("pwd").unwrap().trim_end(),
            bench.empty.display().to_string()
        );
        assert_eq!(bench.recorded("stdin").unwrap().trim_end(), "none");
    }

    #[test]
    fn start_up_files_cant_guess_the_marks_around_the_answer() {
        let bench = Bench::new("shell-marks");
        let shell = bench.shell("echo \"$4\" >> \"$R/asked\"\n/bin/sh -c \"$4\"");
        bench.ask(&shell, LIMIT).unwrap();
        bench.ask(&shell, LIMIT).unwrap();
        let asked = bench.recorded("asked").unwrap();
        let lines: Vec<&str> = asked.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_ne!(lines[0], lines[1]);
    }

    #[test]
    fn a_shell_that_ends_with_an_error_after_answering_still_counts() {
        let bench = Bench::new("shell-error");
        let shell = bench.shell("PATH=/x/c; export PATH\n/bin/sh -c \"$4\"\nexit 7");
        assert_eq!(bench.ask(&shell, LIMIT), Some("/x/c".into()));
    }

    #[test]
    fn a_shell_that_gives_no_answer_gives_the_fallback_list() {
        let bench = Bench::new("shell-silent");
        for body in ["echo /x/a:/x/b", "exit 1", ""] {
            let shell = bench.shell(body);
            assert_eq!(bench.ask(&shell, LIMIT), None, "{body}");
        }
        let missing = bench.top.path().join("no-shell");
        assert_eq!(bench.ask(&missing, LIMIT), None);
        assert_eq!(
            bench.search_list(&missing, LIMIT),
            fallback(&bench.basics.home)
        );
    }

    #[test]
    fn after_5_seconds_the_shell_and_what_it_started_are_ended() {
        let bench = Bench::new("shell-slow");
        let shell = bench
            .shell("/bin/sleep 30 &\necho $! > \"$R/child\"\n/bin/sleep 30\n/bin/sh -c \"$4\"");
        let began = Instant::now();
        assert_eq!(bench.ask(&shell, Duration::from_millis(500)), None);
        assert!(began.elapsed() < Duration::from_secs(4));
        let pid: libc::pid_t = bench.recorded("child").unwrap().trim().parse().unwrap();
        let until = Instant::now() + Duration::from_secs(3);
        // SAFETY: signal 0 sends nothing; it only asks whether the process exists.
        while unsafe { libc::kill(pid, 0) } == 0 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        // SAFETY: as above.
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
    }

    #[test]
    fn a_shell_that_another_user_can_change_isnt_started() {
        let bench = Bench::new("shell-changeable");
        let shell = bench.shell("echo ran > \"$R/ran\"\n/bin/sh -c \"$4\"");
        std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o757)).unwrap();
        assert_eq!(bench.ask(&shell, LIMIT), None);
        assert_eq!(bench.recorded("ran"), None);
    }

    #[test]
    fn a_shell_reached_through_a_link_is_started_at_the_real_path_that_was_judged() {
        let bench = Bench::new("shell-link");
        let shell = bench.shell("echo \"$0\" > \"$R/zero\"\n/bin/sh -c \"$4\"");
        let links = bench.top.folder("links");
        let link = links.join("zsh");
        std::os::unix::fs::symlink(&shell, &link).unwrap();
        assert!(bench.ask(&link, LIMIT).is_some());
        assert_eq!(
            bench.recorded("zero"),
            Some(format!("{}\n", shell.display()))
        );
    }

    /// tcsh and csh take `-l` only as their sole word, so they start as login shells by a name that begins with `-`.
    /// The other shells take `-i -l -c`.
    #[test]
    fn each_shell_starts_as_a_login_shell_in_the_way_it_takes() {
        let bench = Bench::new("shell-words");
        let shells = bench.top.folder("shells");
        let record = bench.record.join("words");
        let recorder = word_recorder(&shells.join("recorder"), &record);
        let mut expected = Vec::new();
        for name in ["zsh", "bash", "sh", "ksh", "dash", "fish", "tcsh", "csh"] {
            let shell = shells.join(name);
            std::fs::hard_link(&recorder, &shell).unwrap();
            assert_eq!(bench.ask(&shell, LIMIT), None);
            expected.push(match name {
                "tcsh" | "csh" => format!("-{name} -i -c"),
                _ => format!("{} -i -l -c", shell.display()),
            });
        }
        // A link with another name counts by the shell it leads to.
        let linked = shells.join("myshell");
        std::os::unix::fs::symlink(shells.join("tcsh"), &linked).unwrap();
        assert_eq!(bench.ask(&linked, LIMIT), None);
        expected.push("-myshell -i -c".to_owned());
        let recorded = std::fs::read_to_string(&record).unwrap();
        assert_eq!(recorded.lines().collect::<Vec<_>>(), expected);
    }

    /// The real tcsh and csh, with a home folder of the test's own, read their login files and answer.
    #[test]
    fn tcsh_and_csh_read_their_login_files() {
        let bench = Bench::new("shell-csh");
        std::fs::write(
            bench.basics.home.join(".login"),
            "setenv PATH /e6-test/login:${PATH}\n",
        )
        .unwrap();
        for shell in ["/bin/tcsh", "/bin/csh"] {
            let list = bench.ask(Path::new(shell), LIMIT);
            let list = list.as_deref().map(|list| list.to_string_lossy());
            assert!(
                list.as_deref()
                    .is_some_and(|list| list.starts_with("/e6-test/login:")),
                "{shell}: {list:?}"
            );
        }
    }

    #[test]
    fn a_shell_inside_a_skipped_folder_isnt_started() {
        let bench = Bench::new("shell-skipped");
        let shell = bench.shell("echo ran > \"$R/ran\"\n/bin/sh -c \"$4\"");
        assert!(bench.ask(&shell, LIMIT).is_some());
        std::fs::remove_file(bench.record.join("ran")).unwrap();
        let skipped = [bench.top.path().to_owned()];
        assert_eq!(bench.ask_skipping(&shell, &skipped, LIMIT), None);
        assert_eq!(bench.recorded("ran"), None);
    }

    #[test]
    fn the_fallback_list_is_the_folders_the_install_pages_name() {
        assert_eq!(
            fallback(Path::new("/Users/ana")),
            "/Users/ana/.local/bin:/opt/homebrew/bin:/usr/local/bin:/opt/local/bin"
        );
    }
}
