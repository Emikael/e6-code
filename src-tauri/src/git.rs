//! Finds git on this Mac and runs it so that nothing a repository or the git settings name runs (BD-003, "Nothing from
//! the folder runs"): no hook, no file system monitor, no pager, and no prompt. The app only asks git where a
//! repository is, and sets one up when the user chooses "Initialize git".

use std::ffi::OsString;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The only `PATH` git gets: the system's own folders.
const SYSTEM_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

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
    let output = Command::new("/usr/bin/xcode-select")
        .arg("--print-path")
        .env_clear()
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let path = PathBuf::from(String::from_utf8(output.stdout).ok()?.trim_end());
    path.is_absolute().then_some(path)
}

/// The git program the app runs, and the home folder whose git settings it reads.
#[derive(Clone, Debug)]
pub struct Git {
    program: PathBuf,
    home: Option<PathBuf>,
}

impl Git {
    /// The first runnable `git` in the places `search` gives, which reads the git settings in `home`.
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
            .map(|program| Git { program, home })
    }

    /// The git at `program`, which reads the git settings in `home`.
    pub fn at(program: PathBuf, home: Option<PathBuf>) -> Git {
        Git { program, home }
    }

    /// The program it runs.
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// Runs git with `args` in `folder`. A search for a repository stops before it goes up into any of `ceilings`.
    /// Git gets no environment from the app but the home folder, so a repository's settings can't name a program for
    /// it to run, and it never waits for input.
    pub(crate) fn run(
        &self,
        folder: &Path,
        ceilings: &[PathBuf],
        args: &[&str],
    ) -> io::Result<Output> {
        let mut command = Command::new(&self.program);
        command
            .args([
                "--no-pager",
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .current_dir(folder)
            .env_clear()
            .env("PATH", SYSTEM_PATH)
            .env("LC_ALL", "C")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null());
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
        command.output()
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

fn runnable(program: &Path) -> bool {
    std::fs::metadata(program)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}
