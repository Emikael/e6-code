//! Finds git on this Mac and runs it so that nothing a repository or the git settings name runs (BD-003, "Nothing from
//! the folder runs"): no hook, no file system monitor, no pager, no prompt, and no trace file. The app asks git where a
//! repository is, sets one up when the user chooses "Initialize git", and reads its branch and remote (BD-007).
//!
//! A git that gives no answer in its time limit, on a disk that hangs for example, is stopped, so adding a folder
//! always ends (decision 0004).

use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use crate::{group, program};

/// The only `PATH` git gets: the system's own folders.
pub(crate) const SYSTEM_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

/// How long one git command may take before the app stops it.
pub const TIME_LIMIT: Duration = Duration::from_secs(30);

/// Where git is looked for, in this order.
#[derive(Clone, Debug)]
pub struct Search {
    /// The folders on this `PATH`. `/usr/bin` is skipped: its git only asks macOS to install the developer tools when
    /// they are missing, and they come last anyway.
    pub path: Option<OsString>,
    /// Then these folders.
    pub usual_places: Vec<PathBuf>,
    /// Then the `usr/bin` folder in the developer tools that `xcode-select` has selected.
    pub developer_dir: Option<PathBuf>,
}

impl Search {
    /// The places on this Mac: the app's `PATH`, Homebrew's two folders, and the selected developer tools.
    pub fn this_mac() -> Search {
        Search {
            path: std::env::var_os("PATH"),
            usual_places: vec![
                PathBuf::from("/opt/homebrew/bin"),
                PathBuf::from("/usr/local/bin"),
            ],
            developer_dir: developer_dir(),
        }
    }
}

/// The developer tools that `xcode-select` has selected, if any.
fn developer_dir() -> Option<PathBuf> {
    let mut command = program::command("/usr/bin/xcode-select");
    command.arg("--print-path").env_clear();
    let output = output_within(&mut command, TIME_LIMIT, None).ok()?;
    if !output.status.success() {
        return None;
    }
    let path = PathBuf::from(String::from_utf8(output.stdout).ok()?.trim_end());
    path.is_absolute().then_some(path)
}

/// The git program the app runs, the home folder whose git settings it reads, and how long one command may take.
#[derive(Clone, Debug)]
pub struct Git {
    program: PathBuf,
    home: Option<PathBuf>,
    time_limit: Duration,
}

impl Git {
    /// The first runnable `git` in the places `search` gives, which reads the git settings in `home` and is stopped
    /// after `TIME_LIMIT`.
    pub fn find(search: &Search, home: Option<PathBuf>) -> Option<Git> {
        let on_path = search
            .path
            .iter()
            .flat_map(std::env::split_paths)
            .filter(|dir| dir.is_absolute() && dir != Path::new("/usr/bin"));
        let developer = search
            .developer_dir
            .iter()
            .map(|dir| dir.join("usr").join("bin"));
        on_path
            .chain(search.usual_places.iter().cloned())
            .chain(developer)
            .map(|dir| dir.join("git"))
            .find(|program| runnable(program))
            .map(|program| Git {
                program,
                home,
                time_limit: TIME_LIMIT,
            })
    }

    /// The same git, stopped when one command takes longer than `limit`.
    pub fn with_time_limit(self, limit: Duration) -> Git {
        Git {
            time_limit: limit,
            ..self
        }
    }

    /// The program it runs.
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// The home folder that git and the programs it runs get, when there is one.
    pub(crate) fn home(&self) -> Option<&Path> {
        self.home.as_deref()
    }

    /// How long one command may take.
    pub(crate) fn time_limit(&self) -> Duration {
        self.time_limit
    }

    /// Runs git with `args` in `folder`. A search for a repository stops before it goes up into any of `ceilings`.
    /// Git gets no environment from the app but the home folder, so a repository's settings can't name a program for
    /// it to run, and it never waits for input. A git still running after the time limit is stopped, and gives an
    /// error of kind `TimedOut`.
    pub(crate) fn run(
        &self,
        folder: &Path,
        ceilings: &[PathBuf],
        args: &[impl AsRef<OsStr>],
    ) -> io::Result<Output> {
        self.run_with_input(folder, ceilings, args, None)
    }

    /// Runs git as `run` does, with `input` as all that it reads, when there is any.
    pub(crate) fn run_with_input(
        &self,
        folder: &Path,
        ceilings: &[PathBuf],
        args: &[impl AsRef<OsStr>],
        input: Option<Vec<u8>>,
    ) -> io::Result<Output> {
        let mut command = program::command(&self.program);
        self.set_up(&mut command, folder, ceilings);
        command.args(args);
        output_within(&mut command, self.time_limit, input)
    }

    /// A command that runs git in `folder` as `run` does, in a process group of its own (`group::run`), with the
    /// settings in `pinned` over every other one. The caller adds git's arguments.
    pub(crate) fn in_group(
        &self,
        folder: &Path,
        ceilings: &[PathBuf],
        pinned: &[(String, String)],
    ) -> Command {
        let mut command = group::command(&self.program);
        self.set_up(&mut command, folder, ceilings);
        // Not by `-c`: git splits that at the first `=`, and a filter's name may hold one.
        command.env("GIT_CONFIG_COUNT", pinned.len().to_string());
        for (number, (key, value)) in pinned.iter().enumerate() {
            command
                .env(format!("GIT_CONFIG_KEY_{number}"), key)
                .env(format!("GIT_CONFIG_VALUE_{number}"), value);
        }
        command
    }

    /// Gives `command` git's first arguments and its whole environment.
    fn set_up(&self, command: &mut Command, folder: &Path, ceilings: &[PathBuf]) {
        command
            .args([
                "--no-pager",
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .current_dir(folder)
            .env_clear()
            .env("PATH", SYSTEM_PATH)
            .env("LC_ALL", "C")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            // The git settings can name a trace file, which git writes to on every run; these turn tracing off.
            .env("GIT_TRACE2", "0")
            .env("GIT_TRACE2_EVENT", "0")
            .env("GIT_TRACE2_PERF", "0")
            // A partial clone would otherwise fetch an object it lacks from its remote, over the network.
            .env("GIT_NO_LAZY_FETCH", "1");
        if let Some(home) = &self.home {
            command.env("HOME", home);
        }
        let ceilings: Vec<&str> = ceilings
            .iter()
            .filter_map(|ceiling| ceiling.to_str())
            .filter(|ceiling| !ceiling.contains(':'))
            .collect();
        if !ceilings.is_empty() {
            command.env("GIT_CEILING_DIRECTORIES", ceilings.join(":"));
        }
    }
}

/// Runs `command` with `input`, or none, and takes all it writes, as `Command::output` does, but stops it when it is
/// still running after `limit`. A program it started that keeps its output open is left to end on its own.
fn output_within(
    command: &mut Command,
    limit: Duration,
    input: Option<Vec<u8>>,
) -> io::Result<Output> {
    let deadline = Instant::now() + limit;
    let mut child = {
        let _starting = program::starting();
        command
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?
    };
    let program = Path::new(command.get_program())
        .file_name()
        .map_or_else(|| "git".into(), |name| name.to_string_lossy());
    let stopped = || io::Error::new(io::ErrorKind::TimedOut, no_answer(&program, limit));
    let output = write_away(child.stdin.take(), input.unwrap_or_default())
        .and_then(|()| collect(&mut child, deadline, stopped));
    if output.is_err() {
        // It may have ended already; either way nothing more can be done about it.
        let _ = child.kill();
        let _ = child.wait();
    }
    output
}

/// Why `program` was stopped after `limit`, for the user.
pub(crate) fn no_answer(program: &str, limit: Duration) -> String {
    format!(
        "{program} gave no answer in {} seconds, so E6 Code stopped it",
        limit.as_secs_f64()
    )
}

fn collect(
    child: &mut Child,
    deadline: Instant,
    stopped: impl Fn() -> io::Error,
) -> io::Result<Output> {
    let stdout = read_away(child.stdout.take())?;
    let stderr = read_away(child.stderr.take())?;
    let status = wait_until(child, deadline)?.ok_or_else(&stopped)?;
    let read = |bytes: Receiver<Vec<u8>>| {
        bytes
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|_| stopped())
    };
    Ok(Output {
        status,
        stdout: read(stdout)?,
        stderr: read(stderr)?,
    })
}

/// Reads `pipe` to its end on another thread, so that a full pipe can't hold the program up.
pub(crate) fn read_away(pipe: Option<impl Read + Send + 'static>) -> io::Result<Receiver<Vec<u8>>> {
    let (sender, bytes) = mpsc::channel();
    let Some(mut pipe) = pipe else {
        let _ = sender.send(Vec::new());
        return Ok(bytes);
    };
    std::thread::Builder::new()
        .name("reading git's output".to_owned())
        .spawn(move || {
            let mut read = Vec::new();
            // A read that fails keeps what came before it; the exit status still says how the program ended.
            let _ = pipe.read_to_end(&mut read);
            // No one waits any more once the program was stopped.
            let _ = sender.send(read);
        })?;
    Ok(bytes)
}

/// Writes `input` to `pipe` on another thread, and then closes it, so that the program can write while it reads.
fn write_away(pipe: Option<ChildStdin>, input: Vec<u8>) -> io::Result<()> {
    let Some(mut pipe) = pipe else {
        return Ok(());
    };
    std::thread::Builder::new()
        .name("writing git's input".to_owned())
        .spawn(move || {
            // A program that ends before it reads everything closes the pipe; its exit status says how it ended.
            let _ = pipe.write_all(&input);
        })?;
    Ok(())
}

/// Waits for `child` to end, until `deadline`. `None` when it is still running then.
fn wait_until(child: &mut Child, deadline: Instant) -> io::Result<Option<ExitStatus>> {
    let mut pause = Duration::from_millis(1);
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        let now = Instant::now();
        if now >= deadline {
            return Ok(None);
        }
        std::thread::sleep(pause.min(deadline - now));
        pause = (pause * 2).min(Duration::from_millis(50));
    }
}

/// Git's message on standard error, without its "fatal: " and on one line, for the user.
pub(crate) fn message(output: &Output) -> String {
    let text = String::from_utf8_lossy(&output.stderr);
    let first = text.lines().map(str::trim).find(|line| !line.is_empty());
    match first {
        Some(line) => line
            .strip_prefix("fatal: ")
            .or_else(|| line.strip_prefix("error: "))
            .unwrap_or(line)
            .to_owned(),
        None => format!("git stopped with {}", output.status),
    }
}

/// Whether `program` is a file that can run.
pub(crate) fn runnable(program: &Path) -> bool {
    std::fs::metadata(program)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
mod tests {
    use super::{Git, Search};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::ExitStatusExt;

    #[test]
    fn git_ends_by_sigusr1_while_the_app_ignores_it() {
        let folder =
            std::env::temp_dir().join(format!("e6-code-test-git-signals-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let program = folder.join("git");
        std::fs::write(&program, "#!/bin/sh\nkill -USR1 $$\nexit 0\n").unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let search = Search {
            path: None,
            usual_places: vec![folder.clone()],
            developer_dir: None,
        };
        let git = Git::find(&search, None).unwrap();
        // As the copy of the app that runs does (`one_copy`). It stays ignored in this test process, so tests running
        // at the same time can't put it back in the middle of this one.
        // SAFETY: SIG_IGN is a valid action for SIGUSR1, and ignoring a signal runs no code in this process.
        assert_ne!(
            unsafe { libc::signal(libc::SIGUSR1, libc::SIG_IGN) },
            libc::SIG_ERR
        );
        let output = git.run(&folder, &[], &["status"]);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(output.unwrap().status.signal(), Some(libc::SIGUSR1));
    }
}
