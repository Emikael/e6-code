//! The two actions of a row: **Get** opens the tool's own page, and **Sign in** opens a Terminal window that runs the
//! tool's own sign-in (BD-009, "Settings, Coding tools" and "Sign in").

use std::ffi::OsStr;
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::PathBuf;

use super::alone;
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
    name: fn() -> String,
}

impl SignInFiles {
    pub fn new(folder: PathBuf) -> SignInFiles {
        SignInFiles {
            folder,
            name: random_name,
        }
    }

    /// Files whose names come from `name`, so that a test can put something at the next one first.
    #[cfg(test)]
    pub fn named(folder: PathBuf, name: fn() -> String) -> SignInFiles {
        SignInFiles { folder, name }
    }

    /// Writes a new file that, opened in Terminal, starts what was judged with `tool`'s own sign-in in the home
    /// folder, with `path` as its folder list. Gives where it is.
    pub fn write(&self, tool: Runs, start: &Launch, path: &OsStr) -> io::Result<PathBuf> {
        self.own_folder()?;
        let file = self.folder.join(format!("{}.{EXTENSION}", (self.name)()));
        let mut text = Vec::new();
        // zsh, because `sh` can't start a program under another name; `-f` reads none of the user's start files.
        // The file removes itself first; `cd` alone goes to the home folder of the window's shell. zsh starts each
        // command under the name an exported `ARGV0` gives, so that goes before anything starts.
        text.extend_from_slice(
            b"#!/bin/zsh -f\nunset ARGV0\n/bin/rm -f -- \"$0\"\ncd || exit 1\nPATH=",
        );
        quoted(&mut text, path);
        text.extend_from_slice(b"\nexport PATH\n");
        // `exec -c` starts the program with no variables, as `env -i` does; a clear makes every other change moot.
        // zsh's own loop over its variables would stop at a read-only name or one that hides its list of names.
        let clear = start
            .changes()
            .iter()
            .any(|change| matches!(change, Change::Clear));
        if !clear {
            for change in start.changes() {
                if let Change::Remove(name) = change {
                    remove(&mut text, name);
                }
            }
        }
        text.extend_from_slice(if clear { b"exec -c -a " } else { b"exec -a " });
        quoted(&mut text, start.name());
        text.push(b' ');
        quoted(&mut text, start.path().as_os_str());
        for word in start.words() {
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
        // A file made in the folder takes the folder's inherited access list entries, so it is checked as made.
        if let Err(err) = alone::file(&out).and_then(|()| out.write_all(&text)) {
            drop(out);
            let _ = std::fs::remove_file(&file);
            return Err(err);
        }
        Ok(file)
    }

    /// Removes every file that **Sign in** left, from the folder only while it is the user's alone, never through a link.
    pub fn sweep(&self) {
        if alone::folder(&self.folder).is_err() {
            return;
        }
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
        alone::folder(&self.folder)
    }
}

const EXTENSION: &str = "command";

/// The lines that take the variable `name` out of what the program gets, and stop the file if it is still there.
/// zsh 5.9 passes on its read-only names, such as `PPID`, with its own values when the window has them, and gives
/// `SHLVL` back to the program after `unset`; `typeset +x` takes each of them out of what is passed on. A name zsh
/// can't hold, it passes on not at all.
fn remove(text: &mut Vec<u8>, name: &OsStr) {
    if shell_name(name) {
        text.extend_from_slice(b"typeset +x -- ");
        quoted(text, name);
        text.push(b'\n');
        // Unsetting a name zsh ties to another would unset that one too (`path` clears PATH), and unsetting a
        // read-only one is refused.
        if !ZSH_OWN.iter().any(|own| name == *own) {
            text.extend_from_slice(b"unset -- ");
            quoted(text, name);
            text.push(b'\n');
        }
    }
    text.extend_from_slice(b"if /usr/bin/printenv -- ");
    quoted(text, name);
    text.extend_from_slice(b" >/dev/null; then print -u2 -r -- 'E6 Code: '");
    quoted(text, name);
    text.extend_from_slice(b"' is still set, so Sign in stops.'; exit 1; fi\n");
}

/// zsh 5.9's lower-case arrays tied to a variable, and its read-only names that `unset` refuses. Its other own
/// names, such as `history`, unset cleanly. So does `module_path`: it is tied to `MODULE_PATH`, but zsh doesn't pass a
/// `MODULE_PATH` of the window's on, and the file sets none, so unsetting it takes nothing from the program.
const ZSH_OWN: &[&str] = &[
    "cdpath",
    "fignore",
    "fpath",
    "mailpath",
    "manpath",
    "path",
    "psvar",
    "ARGC",
    "HISTCMD",
    "LINENO",
    "PPID",
    "TTYIDLE",
    "ZSH_EVAL_CONTEXT",
    "ZSH_SUBSHELL",
    "status",
    "zsh_eval_context",
];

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
    use std::io::ErrorKind;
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
        Launch::made(PathBuf::from(path), name.into(), words.to_vec(), changes)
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
        for name in ["rm", "tool", "pwd", "sh", "zsh", "env", "printenv"] {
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

    /// zsh starts each command under the name an exported `ARGV0` gives, so `/bin/rm` would run as `unlink`, which
    /// refuses those words. The file still removes itself, and the program starts.
    #[test]
    fn a_window_argv0_does_not_keep_the_sign_in_file() {
        let top = Folder::new("sign-in-argv0");
        let record = top.path().join("record");
        let program = stand_in(&top.folder("bin"), &record);
        let home = top.folder("home");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let start = launch("/bin/sh", "sh", &[program.into_os_string()], Vec::new());
        let file = files
            .write(Runs::Codex, &start, &OsString::from("/usr/bin:/bin"))
            .unwrap();
        let status = Command::new("/bin/zsh")
            .arg("-f")
            .arg(&file)
            .env_clear()
            .env("HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .env("ARGV0", "unlink")
            .status()
            .unwrap();
        assert!(status.success());
        assert!(record.exists(), "the program didn't start");
        assert!(!file.exists(), "the .command file is still there");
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

    /// Adds an entry to the access list of `path`, as `chmod +a` does.
    fn add_entry(path: &Path, entry: &str) {
        let status = Command::new("/bin/chmod")
            .args(["+a", entry])
            .arg(path)
            .status()
            .unwrap();
        assert!(status.success(), "chmod +a {entry} failed");
    }

    fn echo() -> Launch {
        launch("/bin/echo", "echo", &[], Vec::new())
    }

    fn names_in(folder: &Path) -> Vec<OsString> {
        std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect()
    }

    /// An entry that others' files made inside would inherit passes the mode bits; with `only_inherit` it gives the
    /// folder itself nothing, but every new file there gets it.
    #[test]
    fn a_sign_in_folder_with_any_access_list_entry_is_not_used_and_gets_no_file() {
        let entry =
            "everyone allow list,add_file,delete_child,write,append,file_inherit,directory_inherit";
        for entry in [entry.to_owned(), format!("{entry},only_inherit")] {
            let top = Folder::new("sign-in-acl");
            let folder = top.folder("sign-in");
            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
            add_entry(&folder, &entry);
            let files = SignInFiles::new(folder.clone());
            let err = files
                .write(Runs::Codex, &echo(), &OsString::from("/bin"))
                .unwrap_err();
            assert_eq!(err.kind(), ErrorKind::PermissionDenied, "{entry}: {err}");
            assert_eq!(names_in(&folder), Vec::<OsString>::new(), "{entry}");
        }
    }

    #[test]
    fn a_sign_in_folder_that_is_a_link_to_another_folder_of_the_users_gets_no_file() {
        let top = Folder::new("sign-in-link");
        let elsewhere = top.folder("elsewhere");
        std::fs::set_permissions(&elsewhere, std::fs::Permissions::from_mode(0o700)).unwrap();
        let link = top.path().join("sign-in");
        std::os::unix::fs::symlink(&elsewhere, &link).unwrap();
        let err = SignInFiles::new(link)
            .write(Runs::Codex, &echo(), &OsString::from("/bin"))
            .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::PermissionDenied, "{err}");
        assert_eq!(names_in(&elsewhere), Vec::<OsString>::new());
    }

    fn planted_name() -> String {
        "planted".to_owned()
    }

    #[test]
    fn a_file_or_link_already_at_the_name_is_left_as_it_is() {
        let top = Folder::new("sign-in-taken");
        let folder = top.path().join("sign-in");
        let files = SignInFiles::named(folder.clone(), planted_name);
        let path = OsString::from("/bin");
        // The first write makes the folder; its file is then replaced by one that isn't E6 Code's.
        let file = files.write(Runs::Codex, &echo(), &path).unwrap();
        std::fs::remove_file(&file).unwrap();
        std::fs::write(&file, "mine").unwrap();
        let err = files.write(Runs::Codex, &echo(), &path).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::AlreadyExists, "{err}");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "mine");

        std::fs::remove_file(&file).unwrap();
        let theirs = top.path().join("theirs");
        std::fs::write(&theirs, "theirs").unwrap();
        std::os::unix::fs::symlink(&theirs, &file).unwrap();
        let err = files.write(Runs::Codex, &echo(), &path).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::AlreadyExists, "{err}");
        assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "theirs");
    }

    thread_local! {
        /// The folder that `name_after_an_entry` gives an inherited access list entry.
        static GIVEN_AN_ENTRY: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
    }

    /// A name, given after the folder passed its check and before the file is made: the folder gets an entry that
    /// passes to the files made in it, as if another program added it in between.
    fn name_after_an_entry() -> String {
        GIVEN_AN_ENTRY.with(|folder| {
            add_entry(
                folder.borrow().as_ref().unwrap(),
                "everyone allow read,write,append,file_inherit",
            )
        });
        "given".to_owned()
    }

    #[test]
    fn a_new_file_that_takes_an_access_list_entry_is_removed_and_nothing_opens() {
        let top = Folder::new("sign-in-file-entry");
        let folder = top.path().join("sign-in");
        std::fs::create_dir(&folder).unwrap();
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
        GIVEN_AN_ENTRY.with(|given| *given.borrow_mut() = Some(folder.clone()));
        let files = SignInFiles::named(folder.clone(), name_after_an_entry);
        let err = files
            .write(Runs::Codex, &echo(), &OsString::from("/bin"))
            .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::PermissionDenied, "{err}");
        assert_eq!(names_in(&folder), Vec::<OsString>::new());
    }

    #[test]
    fn a_sweep_removes_nothing_through_a_linked_sign_in_folder() {
        let top = Folder::new("sign-in-sweep-link");
        let elsewhere = top.folder("elsewhere");
        std::fs::set_permissions(&elsewhere, std::fs::Permissions::from_mode(0o700)).unwrap();
        let kept = elsewhere.join("kept.command");
        std::fs::write(&kept, "kept").unwrap();
        let link = top.path().join("sign-in");
        std::os::unix::fs::symlink(&elsewhere, &link).unwrap();
        SignInFiles::new(link).sweep();
        assert!(kept.exists());
    }

    /// zsh ties `path` and other lower-case arrays to a variable: unsetting `path` clears `PATH`. And it refuses to
    /// unset a read-only special such as `PPID`, which ends the file. Removing them leaves the folder list and starts the
    /// program.
    #[test]
    fn removing_a_name_zsh_ties_or_keeps_read_only_leaves_the_list_and_starts_the_program() {
        let top = Folder::new("sign-in-zsh-names");
        let program = printer(top.path());
        let home = top.folder("home");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let mut changes: Vec<Change> = [
            "path",
            "fpath",
            "cdpath",
            "manpath",
            "module_path",
            "PPID",
            "status",
        ]
        .into_iter()
        .map(|name| Change::Remove(name.into()))
        .collect();
        changes.push(Change::Remove("E6_MARK".into()));
        let start = Launch::made(program, "node".into(), Vec::new(), changes);
        let file = files
            .write(Runs::Codex, &start, "/usr/bin:/bin".as_ref())
            .unwrap();
        // `module_path` is tied to `MODULE_PATH`, which zsh never passes on, so it is unset like any other name.
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("unset -- 'module_path'\n"), "{text}");
        assert!(!text.contains("unset -- 'path'\n"), "{text}");
        let (words, variables) = printed(&file, &home, &[]);
        assert_eq!(words, ["node", "login"]);
        assert!(
            variables.contains(&"PATH=/usr/bin:/bin".to_owned()),
            "{variables:?}"
        );
        assert!(
            !variables.iter().any(|line| line.starts_with("E6_MARK=")),
            "{variables:?}"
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
    /// `extra` are more variables of the window's.
    fn printed(file: &Path, home: &Path, extra: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
        let out = Command::new(file)
            .env_clear()
            .env("HOME", home)
            .env("PATH", "/usr/bin:/bin")
            .env("E6_MARK", "from the terminal")
            .env("E6_KEPT", "kept")
            .envs(extra.iter().copied())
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
        let start = Launch::made(
            program,
            "node".into(),
            vec!["--first".into(), "it's".into()],
            vec![Change::Remove("E6_MARK".into())],
        );
        let file = files
            .write(Runs::Codex, &start, "/usr/bin:/bin".as_ref())
            .unwrap();
        let (words, variables) = printed(&file, &home, &[]);
        assert_eq!(words, ["node", "--first", "it's", "login"]);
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
    fn a_cleared_environment_keeps_nothing_of_the_windows() {
        let top = Folder::new("sign-in-clear");
        let program = printer(top.path());
        let home = top.folder("home");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let start = Launch::made(program, "node".into(), Vec::new(), vec![Change::Clear]);
        let file = files
            .write(Runs::ClaudeCode, &start, "/usr/bin:/bin".as_ref())
            .unwrap();
        let (words, variables) = printed(&file, &home, &[]);
        assert_eq!(words, ["node", "auth", "login"]);
        // The shell always tells a program its own path in `_`; nothing else of the window's is left.
        let left: Vec<&String> = variables
            .iter()
            .filter(|line| !line.starts_with("_="))
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn a_variable_name_the_shell_cant_hold_is_dropped_when_removed() {
        let top = Folder::new("sign-in-odd");
        let program = printer(top.path());
        let home = top.folder("home");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let start = Launch::made(
            program,
            "node".into(),
            Vec::new(),
            vec![
                Change::Remove("E6.ODD".into()),
                Change::Remove("E6_MARK".into()),
            ],
        );
        // The window's shell passes no such variable on, so removing it changes nothing, and the program starts.
        let file = files
            .write(Runs::Codex, &start, "/usr/bin:/bin".as_ref())
            .unwrap();
        let (words, variables) = printed(&file, &home, &[]);
        assert_eq!(words, ["node", "login"]);
        assert!(
            variables.contains(&"E6_KEPT=kept".to_owned()),
            "{variables:?}"
        );
        assert!(
            !variables.iter().any(|line| line.starts_with("E6_MARK=")),
            "{variables:?}"
        );
    }

    /// Writes a file for `changes` and gives what the printer printed, run from a window with `extra` too.
    fn printed_with(
        name: &str,
        changes: Vec<Change>,
        extra: &[(&str, &str)],
    ) -> (Vec<String>, Vec<String>) {
        let top = Folder::new(name);
        let program = printer(top.path());
        let home = top.folder("home");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let start = Launch::made(program, "node".into(), Vec::new(), changes);
        let file = files
            .write(Runs::Codex, &start, "/usr/bin:/bin".as_ref())
            .unwrap();
        printed(&file, &home, extra)
    }

    /// Unsetting a lower-case array that zsh ties to a variable would unset the variable too.
    #[test]
    fn removing_a_tied_lower_case_name_keeps_the_upper_case_variable() {
        let tied = [
            ("fpath", "FPATH"),
            ("cdpath", "CDPATH"),
            ("manpath", "MANPATH"),
            ("fignore", "FIGNORE"),
            ("mailpath", "MAILPATH"),
            ("psvar", "PSVAR"),
        ];
        let extra: Vec<(&str, &str)> = tied.iter().map(|(_, upper)| (*upper, "/e6")).collect();
        let changes = tied
            .iter()
            .map(|(lower, _)| Change::Remove((*lower).into()))
            .collect();
        let (words, variables) = printed_with("sign-in-tied", changes, &extra);
        assert_eq!(words, ["node", "login"]);
        for (_, upper) in tied {
            assert!(
                variables.contains(&format!("{upper}=/e6")),
                "{upper}: {variables:?}"
            );
        }
    }

    #[test]
    fn a_clear_after_removing_module_path_keeps_nothing_of_the_windows() {
        let (words, variables) = printed_with(
            "sign-in-module-path",
            vec![Change::Remove("module_path".into()), Change::Clear],
            &[],
        );
        assert_eq!(words, ["node", "login"]);
        assert!(
            !variables
                .iter()
                .any(|line| line.starts_with("E6_MARK=") || line.starts_with("E6_KEPT=")),
            "{variables:?}"
        );
    }

    /// zsh passes on a variable named after one of its modules' arrays, such as `history`, and unsets it cleanly.
    #[test]
    fn removing_a_name_of_a_zsh_module_removes_it() {
        let (_, variables) = printed_with(
            "sign-in-module-name",
            vec![Change::Remove("history".into())],
            &[("history", "x")],
        );
        assert!(
            variables.contains(&"E6_KEPT=kept".to_owned()),
            "{variables:?}"
        );
        assert!(
            !variables.iter().any(|line| line.starts_with("history=")),
            "{variables:?}"
        );
    }

    /// What the program got of the window's: every variable but `_`, which the shell always sets to the program's path.
    fn of_the_window(variables: &[String]) -> Vec<&String> {
        variables
            .iter()
            .filter(|line| !line.starts_with("_="))
            .collect()
    }

    /// A window variable named `parameters` hides the array that lists zsh's variables.
    #[test]
    fn a_clear_keeps_nothing_when_the_window_has_a_variable_named_parameters() {
        let (_, variables) = printed_with(
            "sign-in-parameters",
            vec![Change::Clear],
            &[("parameters", "x")],
        );
        assert_eq!(of_the_window(&variables), Vec::<&String>::new());
    }

    /// zsh refuses to unset its read-only names, which window variables of those names would meet in a clear.
    #[test]
    fn a_clear_starts_the_program_when_the_window_has_read_only_names() {
        let (words, variables) = printed_with(
            "sign-in-read-only",
            vec![Change::Clear],
            &[("PPID", "1"), ("status", "1"), ("LINENO", "1")],
        );
        assert_eq!(words, ["node", "login"]);
        assert_eq!(of_the_window(&variables), Vec::<&String>::new());
    }

    /// zsh passes its read-only names on with its own values when the window has them, so each must be taken out.
    #[test]
    fn removing_zshs_own_names_that_the_window_has_leaves_them_out_and_starts_the_program() {
        let own = [
            "cdpath",
            "fignore",
            "fpath",
            "mailpath",
            "manpath",
            "module_path",
            "path",
            "psvar",
            "ARGC",
            "HISTCMD",
            "LINENO",
            "PPID",
            "TTYIDLE",
            "ZSH_EVAL_CONTEXT",
            "ZSH_SUBSHELL",
            "status",
            "zsh_eval_context",
        ];
        let mut extra: Vec<(&str, &str)> = own.iter().map(|name| (*name, "1")).collect();
        extra.push(("FPATH", "/e6"));
        let changes = own
            .iter()
            .map(|name| Change::Remove((*name).into()))
            .collect();
        let (words, variables) = printed_with("sign-in-own-names", changes, &extra);
        assert_eq!(words, ["node", "login"]);
        for name in own {
            assert!(
                !variables
                    .iter()
                    .any(|line| line.starts_with(&format!("{name}="))),
                "{name}: {variables:?}"
            );
        }
        for kept in ["PATH=/usr/bin:/bin", "FPATH=/e6", "E6_KEPT=kept"] {
            assert!(
                variables.contains(&kept.to_owned()),
                "{kept}: {variables:?}"
            );
        }
    }

    /// zsh gives `SHLVL` back to a program that it starts with `exec`, even after `unset`.
    #[test]
    fn removing_shlvl_leaves_it_out() {
        let (words, variables) = printed_with(
            "sign-in-shlvl",
            vec![Change::Remove("SHLVL".into())],
            &[("SHLVL", "5")],
        );
        assert_eq!(words, ["node", "login"]);
        assert!(
            !variables.iter().any(|line| line.starts_with("SHLVL=")),
            "{variables:?}"
        );
    }

    /// `_` is set again for every program the file runs, so a removal can't take it out: the file stops instead.
    #[test]
    fn a_name_that_is_still_set_after_its_removal_stops_the_file_and_starts_nothing() {
        let top = Folder::new("sign-in-still-set");
        let program = printer(top.path());
        let home = top.folder("home");
        let files = SignInFiles::new(top.path().join("sign-in"));
        let start = Launch::made(
            program,
            "node".into(),
            Vec::new(),
            vec![Change::Remove("_".into())],
        );
        let file = files
            .write(Runs::Codex, &start, "/usr/bin:/bin".as_ref())
            .unwrap();
        let out = Command::new(&file)
            .env_clear()
            .env("HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .output()
            .unwrap();
        assert!(!out.status.success(), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        let said = String::from_utf8(out.stderr).unwrap();
        assert!(said.contains("_ is still set"), "{said}");
    }
}
