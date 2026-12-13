//! The two actions of a row: **Get** opens the tool's own page, and **Sign in** opens a Terminal window that runs the
//! tool's own sign-in (BD-009, "Settings, Coding tools" and "Sign in").

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

use super::{Runs, Tool};

/// The page that **Get** opens for `tool`, from the table of BD-009. Gemini's is the Antigravity page.
pub fn page(_tool: Tool) -> &'static str {
    todo!()
}

/// The folder of E6 Code's own that holds the files that open a Terminal window for **Sign in**. Only the user can
/// read it or anything in it.
pub struct SignInFiles {
    folder: PathBuf,
}

impl SignInFiles {
    pub fn new(folder: PathBuf) -> SignInFiles {
        SignInFiles { folder }
    }

    /// Writes a new file that, opened in Terminal, starts `program` with `tool`'s own sign-in in the home folder, with
    /// `path` as its folder list. Gives where it is.
    pub fn write(&self, _tool: Runs, _program: &Path, _path: &OsStr) -> io::Result<PathBuf> {
        todo!()
    }

    /// Removes every file that **Sign in** left.
    pub fn sweep(&self) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::{SignInFiles, page};
    use crate::coding_tools::testing::Folder;
    use crate::coding_tools::{Runs, Tool};
    use std::ffi::OsString;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    #[test]
    fn get_opens_each_tools_own_page() {
        assert_eq!(
            Tool::ALL.map(page),
            [
                "https://code.claude.com/docs/en/setup",
                "https://learn.chatgpt.com/docs/codex/cli",
                "https://antigravity.google/docs/getting-started/?tab=cli",
                "https://docs.grok.com/build/overview",
                "https://opencode.ai/docs/",
            ]
        );
    }

    /// A stand-in tool that records its arguments, its folder list and the folder it starts in, one per line.
    fn stand_in(folder: &Path, record: &Path) -> PathBuf {
        let path = folder.join("tool");
        std::fs::write(
            &path,
            format!(
                "#!/bin/sh\n{{ echo \"$*\"; echo \"$PATH\"; /bin/pwd; echo \"$E6_MARK\"; }} > '{}'\n",
                record.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// Runs the file as Terminal would, from a shell whose folder list starts with a folder that holds a planted copy
    /// of each command the file might use.
    fn open_as_terminal(file: &Path, home: &Path, planted: &Path) {
        for name in ["rm", "tool", "pwd", "sh"] {
            let path = planted.join(name);
            std::fs::write(&path, "#!/bin/sh\necho planted >> \"$HOME/planted\"\n").unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let status = Command::new(file)
            .env_clear()
            .env("HOME", home)
            .env("PATH", format!("{}:/usr/bin:/bin", planted.display()))
            .env("E6_MARK", "from the terminal")
            .current_dir(planted)
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn sign_in_runs_the_settled_program_with_its_own_sign_in_in_home_with_the_cleaned_list_and_leaves_no_file()
     {
        for (tool, words) in [(Runs::ClaudeCode, "auth login"), (Runs::Codex, "login")] {
            let top = Folder::new("sign-in");
            // A location with a space and both quotes.
            let bin = top.folder("it's a \"bin\" folder");
            let record = top.path().join("record");
            let program = stand_in(&bin, &record);
            let home = top.folder("home");
            let planted = top.folder("planted");
            let files = SignInFiles::new(top.path().join("sign-in"));
            let cleaned = OsString::from(format!("{}:/usr/bin:/bin", bin.display()));

            let file = files.write(tool, &program, &cleaned).unwrap();
            let meta = std::fs::metadata(&file).unwrap();
            assert_eq!(meta.permissions().mode() & 0o777, 0o700);
            let folder = std::fs::metadata(file.parent().unwrap()).unwrap();
            assert_eq!(folder.permissions().mode() & 0o777, 0o700);
            assert_eq!(file.extension().unwrap(), "command");
            let text = std::fs::read_to_string(&file).unwrap();
            assert!(!text.contains(home.to_str().unwrap()), "{text}");

            open_as_terminal(&file, &home, &planted);
            let recorded = std::fs::read_to_string(&record).unwrap();
            let lines: Vec<&str> = recorded.lines().collect();
            assert_eq!(lines[0], words);
            assert_eq!(OsString::from(lines[1]), cleaned);
            assert_eq!(Path::new(lines[2]), home);
            // The window's own variables reach the tool; E6 Code adds none of its own.
            assert_eq!(lines[3], "from the terminal");
            assert!(!home.join("planted").exists());
            assert!(!file.exists());
        }
    }

    #[test]
    fn each_sign_in_file_has_a_new_name_and_a_sweep_removes_every_one() {
        let top = Folder::new("sign-in-sweep");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let path = OsString::from("/usr/bin:/bin");
        let first = files
            .write(Runs::Codex, Path::new("/bin/echo"), &path)
            .unwrap();
        let second = files
            .write(Runs::Codex, Path::new("/bin/echo"), &path)
            .unwrap();
        assert_ne!(first, second);
        let name = first.file_stem().unwrap().to_string_lossy().into_owned();
        assert!(name.len() >= 16, "{name}");
        files.sweep();
        assert!(!first.exists());
        assert!(!second.exists());
        // A sweep with no folder yet does nothing.
        SignInFiles::new(top.path().join("none")).sweep();
    }

    #[test]
    fn a_sign_in_folder_that_another_user_could_read_is_not_used() {
        let top = Folder::new("sign-in-open");
        let folder = top.folder("sign-in");
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
        let files = SignInFiles::new(folder);
        assert!(
            files
                .write(Runs::Codex, Path::new("/bin/echo"), &OsString::from("/bin"))
                .is_err()
        );
    }
}
