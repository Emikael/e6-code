//! One copy of the app at a time for each data folder.
//!
//! The copy that runs holds a write lock on a file in its data folder. A later copy asks the system which process
//! holds that lock, sends it SIGUSR1 to ask for its window, and quits. Nothing is written outside the data folder, and
//! the system drops the lock when its process ends, however it ends, so a crash leaves nothing that blocks the next
//! start.
//!
//! Each copy ignores SIGUSR1, so the signal never ends it, and a kernel queue records each one sent. An ignored signal
//! stays ignored in programs the app starts, so the core starts them all with `program::command`, which sets SIGUSR1
//! back to its default action in them.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::Path;
use std::ptr;

/// The file in the app's data folder whose lock marks the running copy. It stays empty.
pub const LOCK_FILE: &str = "instance.lock";

/// How many times a copy looks again when the lock changes hands while it looks.
const ATTEMPTS: usize = 5;

/// What a copy finds when it starts.
#[derive(Debug)]
pub enum Claim {
    /// No other copy runs. This copy keeps the claim until it drops this or ends.
    First(FirstCopy),
    /// Another copy runs. `asked` says whether that copy was asked to bring its window to the front.
    Running { asked: io::Result<()> },
}

/// The claim of the copy that runs.
#[derive(Debug)]
pub struct FirstCopy {
    /// Holds the lock while it is open.
    _lock: File,
    /// The queue that records each SIGUSR1 sent to this process, until the copy starts answering.
    requests: Option<OwnedFd>,
}

/// Claims `folder`, the app's data folder, for this copy, or asks the copy that has it to show its window. A copy
/// that finds another one running writes nothing.
///
/// Call it once in a process. A process never blocks itself, and closing any of its descriptors for the lock file
/// drops its lock, so nothing else in the app may open that file.
pub fn claim(folder: &Path) -> io::Result<Claim> {
    std::fs::create_dir_all(folder)?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join(LOCK_FILE))?;
    // Before the lock is taken: a later copy can send its request as soon as it is.
    let requests = watch_requests()?;
    for _ in 0..ATTEMPTS {
        if try_lock(&lock)? {
            return Ok(Claim::First(FirstCopy {
                _lock: lock,
                requests: Some(requests),
            }));
        }
        match holder(&lock)? {
            // The lock was dropped between the two looks.
            Holder::Nobody => {}
            Holder::Process(pid) => match pid.ask_for_window() {
                // The process ended between the two looks.
                Err(err) if err.raw_os_error() == Some(libc::ESRCH) => {}
                asked => return Ok(Claim::Running { asked }),
            },
            Holder::Unnamed => {
                return Ok(Claim::Running {
                    asked: Err(io::Error::other(
                        "the lock on the data folder names no process",
                    )),
                });
            }
        }
    }
    Ok(Claim::Running {
        asked: Err(io::Error::other(
            "the lock on the data folder kept changing hands",
        )),
    })
}

impl FirstCopy {
    /// Calls `show` on a thread of its own each time a later copy asks for the window, until this process ends.
    /// Requests sent since the claim are answered at once. A second call is an error.
    pub fn answer(&mut self, show: impl Fn() + Send + 'static) -> io::Result<()> {
        let requests = self
            .requests
            .take()
            .ok_or_else(|| io::Error::other("this copy already answers later copies"))?;
        std::thread::Builder::new()
            .name("one-copy".into())
            .spawn(move || wait_for_requests(&requests, show))?;
        Ok(())
    }
}

/// Ignores SIGUSR1 in this process and returns a queue that records each one sent to it.
fn watch_requests() -> io::Result<OwnedFd> {
    // SAFETY: SIG_IGN is a valid action for SIGUSR1, and ignoring a signal runs no code in this process.
    if unsafe { libc::signal(libc::SIGUSR1, libc::SIG_IGN) } == libc::SIG_ERR {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: kqueue takes no arguments.
    let raw = unsafe { libc::kqueue() };
    if raw == -1 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `raw` is a new open descriptor that nothing else owns.
    let queue = unsafe { OwnedFd::from_raw_fd(raw) };
    let change = libc::kevent {
        ident: libc::SIGUSR1 as libc::uintptr_t,
        filter: libc::EVFILT_SIGNAL,
        flags: libc::EV_ADD,
        fflags: 0,
        data: 0,
        udata: ptr::null_mut(),
    };
    let no_wait = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: the call reads one change and the timeout, which live until it returns, and writes no events.
    if unsafe { libc::kevent(queue.as_raw_fd(), &change, 1, ptr::null_mut(), 0, &no_wait) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(queue)
}

/// Calls `show` once for each wake-up of `requests`. Requests that arrive together make one wake-up.
fn wait_for_requests(requests: &OwnedFd, show: impl Fn()) {
    loop {
        let mut event = libc::kevent {
            ident: 0,
            filter: 0,
            flags: 0,
            fflags: 0,
            data: 0,
            udata: ptr::null_mut(),
        };
        // SAFETY: the call reads no changes and writes at most one event into `event`, which lives until it returns.
        // A null timeout waits until an event comes.
        let found = unsafe {
            libc::kevent(
                requests.as_raw_fd(),
                ptr::null(),
                0,
                &mut event,
                1,
                ptr::null(),
            )
        };
        if found > 0 {
            show();
        } else if found == -1 {
            let err = io::Error::last_os_error();
            if err.raw_os_error() != Some(libc::EINTR) {
                eprintln!("E6 Code stopped answering other copies of itself: {err}");
                return;
            }
        }
    }
}

/// A lock of `kind` on the whole file.
fn whole_file(kind: libc::c_short) -> libc::flock {
    libc::flock {
        l_start: 0,
        l_len: 0,
        l_pid: 0,
        l_type: kind,
        l_whence: libc::SEEK_SET as libc::c_short,
    }
}

/// Takes a write lock on the whole of `file`, without waiting. Returns false when another lock blocks it.
fn try_lock(file: &File) -> io::Result<bool> {
    let wanted = whole_file(libc::F_WRLCK);
    // SAFETY: the call reads one flock, which lives until it returns, and `file` keeps its descriptor open.
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETLK, &wanted) } == 0 {
        return Ok(true);
    }
    let err = io::Error::last_os_error();
    if err.raw_os_error() == Some(libc::EAGAIN) {
        Ok(false)
    } else {
        Err(err)
    }
}

/// Who holds a lock that blocks a write lock on the whole file.
enum Holder {
    Nobody,
    Process(Pid),
    /// A lock that names no process, such as one taken with flock(2).
    Unnamed,
}

fn holder(file: &File) -> io::Result<Holder> {
    let mut found = whole_file(libc::F_WRLCK);
    // SAFETY: the call reads and writes one flock, which lives until it returns, and `file` keeps its descriptor open.
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETLK, &mut found) } == -1 {
        return Err(io::Error::last_os_error());
    }
    if found.l_type == libc::F_UNLCK {
        return Ok(Holder::Nobody);
    }
    Ok(Pid::new(found.l_pid).map_or(Holder::Unnamed, Holder::Process))
}

/// The id of one process, the only kind of id the app may signal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pid(libc::pid_t);

impl Pid {
    /// Only a positive id names one process. kill(2) takes 0 as this process's group, and a negative id as a group or
    /// as every process of the user.
    pub(crate) fn new(id: libc::pid_t) -> Option<Pid> {
        (id > 0).then_some(Pid(id))
    }

    /// Whether the process has ended: the system has no process with this id. A process that exists but that this
    /// one may not signal still runs.
    pub(crate) fn has_ended(self) -> bool {
        // SAFETY: kill takes plain numbers, and `self.0` is positive, so it names one process. Signal 0 sends
        // nothing; the call only checks that the process exists.
        if unsafe { libc::kill(self.0, 0) } == 0 {
            return false;
        }
        io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
    }

    /// Asks the process to bring its window to the front.
    fn ask_for_window(self) -> io::Result<()> {
        // SAFETY: kill takes plain numbers, and `self.0` is positive, so it names one process.
        if unsafe { libc::kill(self.0, libc::SIGUSR1) } == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Pid;

    #[test]
    fn only_a_positive_id_names_one_process() {
        // kill(2) takes 0 as this process's group and a negative id as a group or as every process of the user.
        assert_eq!(Pid::new(0), None);
        assert_eq!(Pid::new(-1), None);
        assert_eq!(Pid::new(i32::MIN), None);
        assert_eq!(Pid::new(1), Some(Pid(1)));
        assert_eq!(Pid::new(4242), Some(Pid(4242)));
    }
}
