//! The two actions of a row: **Get** opens the tool's own page, and **Sign in** opens a Terminal window that runs the
//! tool's own sign-in (BD-009, "Settings, Coding tools" and "Sign in").

use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::PathBuf;

use super::{Runs, Tool};

/// The page that **Get** opens for `tool`, from the table of BD-009. Gemini's is the Antigravity page.
pub fn page(tool: Tool) -> &'static str {
    match tool {
        Tool::ClaudeCode => "https://code.claude.com/docs/en/setup",
        Tool::Codex => "https://learn.chatgpt.com/docs/codex/cli",
        Tool::Gemini => "https://antigravity.google/docs/getting-started/?tab=cli",
        Tool::Grok => "https://docs.grok.com/build/overview",
        Tool::OpenCode => "https://opencode.ai/docs/",
    }
}

/// The tool's own sign-in command after the program, from its command-line docs.
fn sign_in_words(tool: Runs) -> &'static [&'static str] {
    match tool {
        Runs::ClaudeCode => &["auth", "login"],
        Runs::Codex => &["login"],
    }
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

    /// Writes a new file that, opened in Terminal, starts what was judged (`start`: a real path, then its own words)
    /// with `tool`'s own sign-in in the home folder, with `path` as its folder list. Gives where it is.
    pub fn write(&self, tool: Runs, start: &[OsString], path: &OsStr) -> io::Result<PathBuf> {
        self.own_folder()?;
        let file = self.folder.join(format!("{}.{EXTENSION}", random_name()));
        let mut text = Vec::new();
        // The file removes itself first; `cd` alone goes to the home folder of the window's shell.
        text.extend_from_slice(b"#!/bin/sh\n/bin/rm -f -- \"$0\"\ncd || exit 1\nPATH=");
        quoted(&mut text, path);
        text.extend_from_slice(b"\nexport PATH\nexec ");
        if start.is_empty() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        for (index, word) in start.iter().enumerate() {
            if index > 0 {
                text.push(b' ');
            }
            quoted(&mut text, word);
        }
        for word in sign_in_words(tool) {
            text.push(b' ');
            text.extend_from_slice(word.as_bytes());
        }
        text.push(b'\n');
        let mut out = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o700)
            .open(&file)?;
        out.write_all(&text)?;
        Ok(file)
    }

    /// Removes every file that **Sign in** left.
    pub fn sweep(&self) {
        let Ok(entries) = std::fs::read_dir(&self.folder) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|extension| extension == EXTENSION)
            {
                let _ = std::fs::remove_file(path);
            }
        }
    }

    /// Makes the folder for the user alone, or checks that it is: a folder, not a link, that the user owns and no one
    /// else may read, write or enter.
    fn own_folder(&self) -> io::Result<()> {
        match std::fs::DirBuilder::new().mode(0o700).create(&self.folder) {
            Err(err) if err.kind() != io::ErrorKind::AlreadyExists => return Err(err),
            _ => {}
        }
        let meta = std::fs::symlink_metadata(&self.folder)?;
        // SAFETY: getuid can't fail.
        let user = unsafe { libc::getuid() };
        if !meta.is_dir() || meta.uid() != user || meta.mode() & 0o077 != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the sign-in folder isn't the user's alone",
            ));
        }
        Ok(())
    }
}

const EXTENSION: &str = "command";

/// 32 hex digits from the system's random source, so that no one can guess the file's name.
fn random_name() -> String {
    let mut bytes = [0u8; 16];
    // SAFETY: the buffer is valid for its length.
    unsafe { libc::arc4random_buf(bytes.as_mut_ptr().cast(), bytes.len()) };
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `text` in single quotes for `sh`, with each single quote inside closed, escaped and opened again.
fn quoted(out: &mut Vec<u8>, text: &OsStr) {
    out.push(b'\'');
    for &byte in text.as_encoded_bytes() {
        if byte == b'\'' {
            out.extend_from_slice(b"'\\''");
        } else {
            out.push(byte);
        }
    }
    out.push(b'\'');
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

            // A script starts as judged: its interpreter, the interpreter's words, then the script.
            let start = ["/bin/sh".into(), "-e".into(), program.into_os_string()];
            let file = files.write(tool, &start, &cleaned).unwrap();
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
            .write(Runs::Codex, &["/bin/echo".into()], &path)
            .unwrap();
        let second = files
            .write(Runs::Codex, &["/bin/echo".into()], &path)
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
                .write(Runs::Codex, &["/bin/echo".into()], &OsString::from("/bin"))
                .is_err()
        );
    }
}
