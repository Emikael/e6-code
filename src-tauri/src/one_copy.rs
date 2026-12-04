//! One copy of the app at a time for each identifier. Not built yet.

use std::io;
use std::path::Path;

/// The file in the app's data folder whose lock marks the running copy.
pub const LOCK_FILE: &str = "instance.lock";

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
    _private: (),
}

/// Claims `folder`, the app's data folder, for this copy, or asks the copy that has it to show its window.
pub fn claim(_folder: &Path) -> io::Result<Claim> {
    todo!("claim the data folder")
}

impl FirstCopy {
    /// Calls `show` each time a later copy asks for the window.
    pub fn answer(&mut self, _show: impl Fn() + Send + 'static) -> io::Result<()> {
        todo!("answer later copies")
    }
}

/// The id of one process, the only kind of id a copy may signal. Not built yet.
#[allow(dead_code, reason = "claim uses it once it is built")]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pid(i32);

#[allow(dead_code, reason = "claim uses it once it is built")]
impl Pid {
    fn new(_id: i32) -> Option<Pid> {
        todo!("check the process id")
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
