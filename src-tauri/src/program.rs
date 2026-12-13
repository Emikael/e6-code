//! The one way the core starts a program.
//!
//! A program keeps the signals that the process starting it ignores, and the signals that the starting thread blocks
//! (exec(2)). The app ignores SIGUSR1 (`one_copy`), so every program the core starts is made by `command`, which gives
//! it SIGUSR1 at its default action and no blocked signal.

use std::ffi::OsStr;
use std::process::Command;

/// A command that runs `program` with SIGUSR1 at its default action and no signal blocked.
pub(crate) fn command(program: impl AsRef<OsStr>) -> Command {
    Command::new(program)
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
        // As the copy of the app that runs does (`one_copy`).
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
