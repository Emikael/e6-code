//! The one way the core starts a program.
//!
//! A program keeps the signals that the process starting it ignores, and the signals that the starting thread blocks
//! (exec(2)). The app ignores SIGUSR1 (`one_copy`), so every program the core starts is made by `command`, which gives
//! it SIGUSR1 at its default action and no blocked signal. Each start holds `starting`.

use std::ffi::OsStr;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::ptr;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Held while the core starts a program, and while it makes a pipe that only one program may get. macOS makes a pipe
/// in two steps: the pipe, then the flag that keeps it out of programs started later. A program started in between
/// would keep the pipe open.
pub(crate) fn starting() -> MutexGuard<'static, ()> {
    static STARTING: Mutex<()> = Mutex::new(());
    STARTING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A command that runs `program` with SIGUSR1 at its default action and no signal blocked.
pub(crate) fn command(program: impl AsRef<OsStr>) -> Command {
    #[expect(
        clippy::disallowed_methods,
        reason = "the one place that makes a `Command`"
    )]
    let mut command = Command::new(program);
    // SAFETY: `reset_signals` runs in the new process between fork and exec, where only async-signal-safe calls may
    // be made. It makes three, all on Apple's list of them in sigaction(2), and allocates nothing.
    unsafe { command.pre_exec(reset_signals) };
    command
}

/// In a new process, before it runs its program: SIGUSR1 back to its default action, and no signal blocked.
fn reset_signals() -> io::Result<()> {
    // SAFETY: SIG_DFL is a valid action for SIGUSR1.
    if unsafe { libc::signal(libc::SIGUSR1, libc::SIG_DFL) } == libc::SIG_ERR {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: an all-zero sigset_t is a valid value. sigemptyset writes only to `none`, and sigprocmask reads it; it
    // lives until both return. After fork the process has one thread, so its mask is that thread's.
    let mut none: libc::sigset_t = unsafe { std::mem::zeroed() };
    if unsafe { libc::sigemptyset(&mut none) } == -1
        || unsafe { libc::sigprocmask(libc::SIG_SETMASK, &none, ptr::null_mut()) } == -1
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::command;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::ptr;

    /// Runs a shell that sends itself SIGUSR1 and then exits with 0.
    fn shell_sending_itself_sigusr1() -> ExitStatus {
        command("/bin/sh")
            .args(["-c", "kill -USR1 $$; exit 0"])
            .status()
            .unwrap()
    }

    #[test]
    fn a_program_ends_by_sigusr1_while_the_app_ignores_it() {
        // As the copy of the app that runs does (`one_copy`). It stays ignored in this test process, so tests running
        // at the same time can't put it back in the middle of this one.
        // SAFETY: SIG_IGN is a valid action for SIGUSR1, and ignoring a signal runs no code in this process.
        assert_ne!(
            unsafe { libc::signal(libc::SIGUSR1, libc::SIG_IGN) },
            libc::SIG_ERR
        );
        assert_eq!(shell_sending_itself_sigusr1().signal(), Some(libc::SIGUSR1));
    }

    #[test]
    fn a_program_ends_by_sigusr1_while_the_thread_starting_it_blocks_it() {
        // SAFETY: an all-zero sigset_t is a valid value, and the calls only write to the sets, which live until they
        // return.
        let (mut blocked, mut before) = unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
        unsafe {
            libc::sigemptyset(&mut blocked);
            libc::sigaddset(&mut blocked, libc::SIGUSR1);
        }
        // SAFETY: the call reads one set and writes another, which live until it returns. It changes only this
        // thread's mask, which the test puts back below.
        assert_eq!(
            unsafe { libc::pthread_sigmask(libc::SIG_BLOCK, &blocked, &mut before) },
            0
        );
        let status = shell_sending_itself_sigusr1();
        // SAFETY: as above; this thread's mask goes back to what it was.
        assert_eq!(
            unsafe { libc::pthread_sigmask(libc::SIG_SETMASK, &before, ptr::null_mut()) },
            0
        );
        assert_eq!(status.signal(), Some(libc::SIGUSR1));
    }
}
