//! Runs a program in a process group of its own, so that Stop, quitting and a forced quit end it and everything it
//! started (BD-012, "Nothing left running"). A program that leaves the group, by `setsid` for example, isn't in it, and
//! outlives it.
//!
//! The group's first process is a shell, the watchdog. Its input is a pipe whose other end only the app holds. It
//! runs the program, and in the background it waits for that pipe to close and then ends the whole group. The pipe
//! closes when the app ends in any way, a forced quit too, so the group never outlives the app. While the app runs, it
//! ends the group itself: when the program has ended, when Stop is asked for, and when the time limit is up. In each
//! case it returns only once no process of the group is left.

use std::ffi::OsStr;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use crate::git::read_away;
use crate::program;

/// Asks running work to stop. Clones share the request.
#[derive(Clone, Debug, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn new() -> Stop {
        Stop::default()
    }

    /// Asks the work to stop. It stops its program and everything that program started, and then returns.
    pub fn stop(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    /// Whether Stop was asked for.
    pub fn stopped(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// The watchdog. It keeps the pipe as file 3, which the program doesn't get, and gives the program no input. Its exit
/// status is the program's.
const WATCHDOG: &str =
    "exec 3<&0; { read line <&3; kill -KILL 0; } >/dev/null 2>&1 & \"$@\" </dev/null 3<&-; exit $?";

/// How long the app waits for the processes of a group it ended to be gone, and then for their output to close.
const ENDING_LIMIT: Duration = Duration::from_secs(10);

/// A command that runs `program`, with the arguments the caller adds, under the watchdog, in a new process group.
pub(crate) fn command(program: impl AsRef<OsStr>) -> Command {
    let mut command = program::command("/bin/sh");
    command
        .args([OsStr::new("-c"), OsStr::new(WATCHDOG), OsStr::new("sh")])
        .arg(program)
        .process_group(0);
    command
}

/// How a run ended.
#[derive(Debug)]
pub(crate) enum Ran {
    /// The program ended on its own, with this status and output.
    Exited(Output),
    /// Stop was asked for.
    Stopped,
    /// The program was still running when the time limit was up.
    TimedOut,
}

/// What waiting for the program found.
enum Waited {
    Exited,
    Stopped,
    TimedOut,
}

/// Runs `command`, made by `command`, and takes all it writes. Stops it when `stop` is asked for, or when it is still
/// running after `limit`. `started` gets the process group's number once it runs. Returns once every process of the
/// group has ended.
pub(crate) fn run(
    mut command: Command,
    stop: &Stop,
    limit: Option<Duration>,
    started: &mut dyn FnMut(i32),
) -> io::Result<Ran> {
    if stop.stopped() {
        return Ok(Ran::Stopped);
    }
    let deadline = limit.map(|limit| Instant::now() + limit);
    let (mut child, watchdog) = {
        let _starting = program::starting();
        let (input, watchdog) = io::pipe()?;
        let child = command
            .stdin(input)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        (child, watchdog)
    };
    // Closes the app's copy of the pipe's reading end.
    drop(command);
    let group = i32::try_from(child.id()).map_err(io::Error::other)?;
    started(group);
    let watched = watch(&mut child, group, stop, deadline);
    let ended = end(&mut child, group);
    // Only once the group is gone: a closed pipe makes the watchdog end it.
    drop(watchdog);
    let Watched {
        stdout,
        stderr,
        waited,
    } = watched?;
    let status = ended?;
    match waited {
        Waited::Stopped => Ok(Ran::Stopped),
        Waited::TimedOut => Ok(Ran::TimedOut),
        Waited::Exited => Ok(Ran::Exited(Output {
            status,
            stdout: output(&stdout)?,
            stderr: output(&stderr)?,
        })),
    }
}

/// What `watch` found: the program's output, as it is read away, and how the wait ended.
struct Watched {
    stdout: Receiver<Vec<u8>>,
    stderr: Receiver<Vec<u8>>,
    waited: Waited,
}

/// Reads the program's output away and waits for the first process of the group to end, for Stop or for `deadline`.
fn watch(
    child: &mut Child,
    group: i32,
    stop: &Stop,
    deadline: Option<Instant>,
) -> io::Result<Watched> {
    let stdout = read_away(child.stdout.take())?;
    let stderr = read_away(child.stderr.take())?;
    let mut pause = Duration::from_millis(1);
    let waited = loop {
        if exited(group)? {
            break Waited::Exited;
        }
        if stop.stopped() {
            break Waited::Stopped;
        }
        let now = Instant::now();
        if deadline.is_some_and(|deadline| now >= deadline) {
            break Waited::TimedOut;
        }
        let left = deadline.map_or(pause, |deadline| deadline - now);
        std::thread::sleep(pause.min(left));
        pause = (pause * 2).min(Duration::from_millis(50));
    };
    Ok(Watched {
        stdout,
        stderr,
        waited,
    })
}

/// Whether the process `pid`, a child of the app, has ended. It stays unreaped, so its number, which is the group's,
/// can't go to another process before the group is ended.
fn exited(pid: i32) -> io::Result<bool> {
    let id = libc::id_t::try_from(pid).map_err(io::Error::other)?;
    // SAFETY: an all-zero siginfo_t is a valid value.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let options = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
    // SAFETY: waitid writes only to `info`, which lives until it returns.
    if unsafe { libc::waitid(libc::P_PID, id, &mut info, options) } == -1 {
        let error = io::Error::last_os_error();
        return if error.kind() == io::ErrorKind::Interrupted {
            Ok(false)
        } else {
            Err(error)
        };
    }
    Ok(info.si_pid != 0)
}

/// Ends every process of the group, reaps its first one, and waits until none is left. The first one's status.
fn end(child: &mut Child, group: i32) -> io::Result<ExitStatus> {
    kill(group);
    let status = child.wait()?;
    let deadline = Instant::now() + ENDING_LIMIT;
    // Again each time: a process forked while the group was ended may have missed the signal. The group's number
    // can't go to a new group while one of its processes is left.
    while kill(group) {
        if Instant::now() >= deadline {
            return Err(io::Error::other(
                "a program that git started is still running",
            ));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    Ok(status)
}

/// Sends SIGKILL to the group. Whether any process of it is left; one that ended and isn't reaped yet, which macOS
/// doesn't let the signal reach, counts.
fn kill(group: i32) -> bool {
    // SAFETY: killpg only sends a signal; it reads and writes no memory of this process.
    let sent = unsafe { libc::killpg(group, libc::SIGKILL) };
    sent == 0 || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

/// All the program wrote to one of its outputs. A program that left the group and keeps the output open gets
/// `ENDING_LIMIT` to close it.
fn output(bytes: &Receiver<Vec<u8>>) -> io::Result<Vec<u8>> {
    bytes.recv_timeout(ENDING_LIMIT).map_err(|_| {
        io::Error::other(
            "a program that git started left its process group and keeps git's output open",
        )
    })
}
