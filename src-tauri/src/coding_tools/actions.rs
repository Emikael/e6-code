//! The two actions of a row: **Get** opens the tool's own page, and **Sign in** opens a Terminal window that runs the
//! tool's own sign-in (BD-009, "Settings, Coding tools" and "Sign in").

use std::ffi::OsStr;
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::PathBuf;

use super::finder::{Change, Launch};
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

    /// Writes a new file that, opened in Terminal, starts what was judged with `tool`'s own sign-in in the home
    /// folder, with `path` as its folder list. Gives where it is.
    pub fn write(&self, tool: Runs, start: &Launch, path: &OsStr) -> io::Result<PathBuf> {
        self.own_folder()?;
        let file = self.folder.join(format!("{}.{EXTENSION}", random_name()));
        let mut text = Vec::new();
        // zsh, because `sh` can't start a program under another name; `-f` reads none of the user's start files.
        // The file removes itself first; `cd` alone goes to the home folder of the window's shell.
        text.extend_from_slice(b"#!/bin/zsh -f\n/bin/rm -f -- \"$0\"\ncd || exit 1\nPATH=");
        quoted(&mut text, path);
        text.extend_from_slice(b"\nexport PATH\n");
        for change in &start.changes {
            match change {
                // Every exported variable goes, as with `env -i`; the shell's own count of levels isn't exported.
                Change::Clear => text.extend_from_slice(
                    b"for name in ${(k)parameters[(R)*export*]}; do unset -- $name; done\ntypeset +x SHLVL\n",
                ),
                // zsh passes on no variable whose name it can't hold, so such a name is gone already.
                Change::Remove(name) if !shell_name(name) => {}
                Change::Set(name, _) if !shell_name(name) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "env sets a variable that the Terminal's shell can't",
                    ));
                }
                Change::Remove(name) => {
                    text.extend_from_slice(b"unset -- ");
                    quoted(&mut text, name);
                    text.extend_from_slice(b" || exit 1\n");
                }
                Change::Set(name, value) => {
                    text.extend_from_slice(b"export ");
                    quoted(&mut text, name);
                    text.push(b'=');
                    quoted(&mut text, value);
                    text.extend_from_slice(b" || exit 1\n");
                }
            }
        }
        text.extend_from_slice(b"exec -a ");
        quoted(&mut text, &start.name);
        text.push(b' ');
        quoted(&mut text, start.path.as_os_str());
        for word in &start.words {
            text.push(b' ');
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

/// Whether zsh can hold a variable of this name: a letter or `_`, then letters, digits and `_`.
fn shell_name(name: &OsStr) -> bool {
    let bytes = name.as_encoded_bytes();
    bytes
        .first()
        .is_some_and(|first| first.is_ascii_alphabetic() || *first == b'_')
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
}

/// `text` in single quotes for `sh` or `zsh`, with each single quote inside closed, escaped and opened again.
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
    use crate::coding_tools::finder::{Change, Launch};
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

    fn launch(path: &str, name: &str, words: &[OsString], changes: Vec<Change>) -> Launch {
        Launch {
            path: PathBuf::from(path),
            name: name.into(),
            words: words.to_vec(),
            changes,
        }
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
        for name in ["rm", "tool", "pwd", "sh", "zsh", "env"] {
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
            let start = launch(
                "/bin/sh",
                "sh",
                &["-e".into(), program.into_os_string()],
                Vec::new(),
            );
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
            .write(
                Runs::Codex,
                &launch("/bin/echo", "echo", &[], Vec::new()),
                &path,
            )
            .unwrap();
        let second = files
            .write(
                Runs::Codex,
                &launch("/bin/echo", "echo", &[], Vec::new()),
                &path,
            )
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
                .write(
                    Runs::Codex,
                    &launch("/bin/echo", "echo", &[], Vec::new()),
                    &OsString::from("/bin")
                )
                .is_err()
        );
    }

    /// A built stand-in that prints the name it was started under, each of its words, then each of its variables,
    /// one per line. (A script can't show its name: the system gives it the script's path.)
    fn printer(folder: &Path) -> PathBuf {
        let source = folder.join("printer.c");
        std::fs::write(
            &source,
            "#include <stdio.h>\nextern char **environ;\nint main(int count, char **words) {\n\
             for (int at = 0; at < count; at++) printf(\"%s\\n\", words[at]);\n\
             printf(\"--\\n\");\n\
             for (char **each = environ; *each; each++) printf(\"%s\\n\", *each);\nreturn 0;\n}\n",
        )
        .unwrap();
        let path = folder.join("printer");
        let built = Command::new("/usr/bin/cc")
            .arg(&source)
            .arg("-o")
            .arg(&path)
            .status()
            .unwrap();
        assert!(built.success());
        path
    }

    /// Runs the file as Terminal would and gives what the printer printed: its words, then its variables.
    fn printed(file: &Path, home: &Path) -> (Vec<String>, Vec<String>) {
        let out = Command::new(file)
            .env_clear()
            .env("HOME", home)
            .env("PATH", "/usr/bin:/bin")
            .env("E6_MARK", "from the terminal")
            .env("E6_KEPT", "kept")
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        let mut lines = text.lines().map(str::to_owned);
        let words = lines.by_ref().take_while(|line| line != "--").collect();
        (words, lines.collect())
    }

    #[test]
    fn sign_in_starts_the_program_under_its_own_name_with_the_changes_that_env_would_make() {
        let top = Folder::new("sign-in-launch");
        let program = printer(top.path());
        let home = top.folder("home");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let start = Launch {
            path: program,
            name: "node".into(),
            words: vec!["--first".into(), "it's".into()],
            changes: vec![
                Change::Remove("E6_MARK".into()),
                Change::Set("E6_SET".into(), "it's \"set\"".into()),
            ],
        };
        let file = files
            .write(Runs::Codex, &start, "/usr/bin:/bin".as_ref())
            .unwrap();
        let (words, variables) = printed(&file, &home);
        assert_eq!(words, ["node", "--first", "it's", "login"]);
        assert!(
            variables.contains(&"E6_SET=it's \"set\"".to_owned()),
            "{variables:?}"
        );
        assert!(
            variables.contains(&"E6_KEPT=kept".to_owned()),
            "{variables:?}"
        );
        assert!(
            variables.contains(&"PATH=/usr/bin:/bin".to_owned()),
            "{variables:?}"
        );
        assert!(
            !variables.iter().any(|line| line.starts_with("E6_MARK=")),
            "{variables:?}"
        );
    }

    #[test]
    fn a_cleared_environment_keeps_only_what_env_sets_after_it() {
        let top = Folder::new("sign-in-clear");
        let program = printer(top.path());
        let home = top.folder("home");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let start = Launch {
            path: program,
            name: "node".into(),
            words: Vec::new(),
            changes: vec![Change::Clear, Change::Set("ONLY".into(), "this".into())],
        };
        let file = files
            .write(Runs::ClaudeCode, &start, "/usr/bin:/bin".as_ref())
            .unwrap();
        let (words, variables) = printed(&file, &home);
        assert_eq!(words, ["node", "auth", "login"]);
        // The shell always tells a program its own path in `_`; nothing else of the window's is left.
        let left: Vec<&String> = variables
            .iter()
            .filter(|line| !line.starts_with("_="))
            .collect();
        assert_eq!(left, ["ONLY=this"]);
    }

    #[test]
    fn a_variable_name_the_shell_cant_hold_is_dropped_when_removed_and_refused_when_set() {
        let top = Folder::new("sign-in-odd");
        let program = printer(top.path());
        let home = top.folder("home");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let mut start = Launch {
            path: program,
            name: "node".into(),
            words: Vec::new(),
            changes: vec![
                Change::Remove("E6.ODD".into()),
                Change::Remove("E6_MARK".into()),
            ],
        };
        // The window's shell passes no such variable on, so removing it changes nothing, and the program starts.
        let file = files
            .write(Runs::Codex, &start, "/usr/bin:/bin".as_ref())
            .unwrap();
        let (words, variables) = printed(&file, &home);
        assert_eq!(words, ["node", "login"]);
        assert!(
            variables.contains(&"E6_KEPT=kept".to_owned()),
            "{variables:?}"
        );
        assert!(
            !variables.iter().any(|line| line.starts_with("E6_MARK=")),
            "{variables:?}"
        );

        // A setting the shell can't make is refused before any file is written.
        start.changes = vec![Change::Set("E6.ODD".into(), "1".into())];
        assert!(
            files
                .write(Runs::Codex, &start, "/usr/bin:/bin".as_ref())
                .is_err()
        );
        assert_eq!(
            std::fs::read_dir(top.path().join("sign-in"))
                .unwrap()
                .count(),
            0
        );
    }
}
