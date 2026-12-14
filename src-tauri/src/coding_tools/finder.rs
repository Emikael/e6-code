//! Finds a tool's program in the searched folders, and judges it right before each start (BD-009, "Finding a tool" and
//! "Programs that another user can change").

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::Tool;
use super::changeable::{Changeable, Judge, Reader};
use super::folders::{Cleaned, Searched};

/// Why E6 Code may not start a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// Another user can change the program, its interpreter, or a folder above one of them.
    Changeable(Changeable),
    /// The program is a script whose interpreter isn't in the cleaned folder list, or isn't named by a full path.
    NoInterpreter,
}

/// The first program of `tool` in the searched folders that can be run, after links are followed. In each folder, the
/// tool's first program name comes first.
pub fn find(tool: Tool, searched: &Searched, reader: &dyn Reader) -> Option<PathBuf> {
    searched.folders().iter().find_map(|folder| {
        tool.programs()
            .iter()
            .find_map(|name| runnable(&folder.join(name), reader))
    })
}

/// The real path of `path` when it is a file that this user can run, as access(2) tells it.
fn runnable(path: &Path, reader: &dyn Reader) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let real = reader.real(path).ok()?;
    if !std::fs::metadata(&real).ok()?.is_file() {
        return None;
    }
    let text = std::ffi::CString::new(real.as_os_str().as_bytes()).ok()?;
    // SAFETY: the path ends in a NUL and outlives the call.
    (unsafe { libc::access(text.as_ptr(), libc::X_OK) } == 0).then_some(real)
}

/// A program that may start, as judged right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// The program's real path, which is what E6 Code starts, so that a link can't be changed between the judgement
    /// and the start.
    pub program: PathBuf,
    /// The interpreter that a script finds through the cleaned list, judged too, when there is one.
    pub interpreter: Option<PathBuf>,
    /// What E6 Code starts, before the tool's own arguments: the program to start first, then its arguments.
    pub start: Vec<OsString>,
}

/// Judges `program` and, when it is a script, its interpreter.
pub fn may_start(program: &Path, cleaned: &Cleaned, judge: &Judge) -> Result<Judged, Blocked> {
    let real = judge.judge(program).map_err(Blocked::Changeable)?;
    let interpreter = interpreter(&real, cleaned, judge)?;
    Ok(Judged {
        start: vec![real.clone().into_os_string()],
        program: real,
        interpreter,
    })
}

/// Judges the interpreter of the script at `real`, when it is one. The kernel or `env` starts the interpreter by the
/// path that the script names, so a link there is judged where it leads, as BD-009 asks.
fn interpreter(real: &Path, cleaned: &Cleaned, judge: &Judge) -> Result<Option<PathBuf>, Blocked> {
    let Some(line) = first_line(real) else {
        return Ok(None);
    };
    let mut words = line.split_whitespace();
    let interpreter = Path::new(words.next().ok_or(Blocked::NoInterpreter)?);
    if !interpreter.is_absolute() {
        return Err(Blocked::NoInterpreter);
    }
    judge.judge(interpreter).map_err(Blocked::Changeable)?;
    if interpreter.file_name().is_none_or(|name| name != "env") {
        return Ok(None);
    }
    let name = env_program(words)?;
    if name.contains('/') {
        let path = Path::new(&name);
        if !path.is_absolute() {
            return Err(Blocked::NoInterpreter);
        }
        judge.judge(path).map_err(Blocked::Changeable)?;
        return Ok(None);
    }
    let found = cleaned
        .folders()
        .iter()
        .find_map(|folder| runnable(&folder.join(&name), judge.reader))
        .ok_or(Blocked::NoInterpreter)?;
    judge.judge(&found).map_err(Blocked::Changeable).map(Some)
}

/// The most of a script's first line that E6 Code reads.
const LINE_CAP: usize = 512;

/// The text after `#!` on the first line of `path`, when the file is a script.
fn first_line(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut head = Vec::with_capacity(LINE_CAP);
    std::fs::File::open(path)
        .ok()?
        .take(LINE_CAP as u64)
        .read_to_end(&mut head)
        .ok()?;
    let rest = head.strip_prefix(b"#!")?;
    let line = rest.split(|byte| *byte == b'\n').next().unwrap_or(rest);
    Some(String::from_utf8_lossy(line).into_owned())
}

/// The program that `env` runs, given the words after `env` on the first line. Only the forms whose meaning is plain
/// are read, and anything else gives no interpreter: `-i`, `-`, `-u NAME`, a `NAME=value` setting of a variable other
/// than `PATH`, and `-S` text without quotes, backslashes or `$`, which is split into more words. Other options, such
/// as `-P` and `-C`, could name folders that E6 Code doesn't judge.
fn env_program<'a>(words: impl Iterator<Item = &'a str>) -> Result<String, Blocked> {
    let mut words = words.peekable();
    while let Some(word) = words.next() {
        if word == "-i" || word == "-" {
            continue;
        }
        if word == "-u" {
            words.next().ok_or(Blocked::NoInterpreter)?;
            continue;
        }
        if let Some(text) = word.strip_prefix("-S") {
            let rest: Vec<&str> = words.collect();
            let plain = |word: &&str| !word.contains(['\'', '"', '\\', '$']);
            if !plain(&text) || !rest.iter().all(plain) {
                return Err(Blocked::NoInterpreter);
            }
            return env_program(text.split_whitespace().chain(rest));
        }
        if word.starts_with('-') {
            return Err(Blocked::NoInterpreter);
        }
        if let Some((name, _)) = word.split_once('=') {
            if name == "PATH" || !is_name(name) {
                return Err(Blocked::NoInterpreter);
            }
            continue;
        }
        return Ok(word.to_owned());
    }
    Err(Blocked::NoInterpreter)
}

/// Whether `name` is a variable name: a letter or `_`, then letters, digits or `_`.
fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|rest| rest.is_ascii_alphanumeric() || rest == '_')
}

#[cfg(test)]
mod tests {
    use super::{Blocked, find, may_start};
    use crate::coding_tools::Tool;
    use crate::coding_tools::changeable::{Changeable, Judge, Why};
    use crate::coding_tools::folders::Searched;
    use crate::coding_tools::mac::Users;
    use crate::coding_tools::testing::{Below, Folder};
    use std::ffi::{OsStr, OsString};
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::{Path, PathBuf};

    fn program(path: &Path, text: &str, mode: u32) -> PathBuf {
        std::fs::write(path, text).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
        path.to_owned()
    }

    fn open_to_all(path: &Path) {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o777)).unwrap();
    }

    fn searched(folders: &[&Path], reader: &Below) -> Searched {
        let list = std::env::join_paths(folders).unwrap_or_else(|_| OsString::new());
        Searched::new(&list, &[], reader)
    }

    /// Judges with this Mac's accounts, from `top` down.
    fn judged(top: &Folder, folders: &[&Path], path: &Path) -> Result<Option<PathBuf>, Blocked> {
        judged_whole(top, folders, path).map(|judged| judged.interpreter)
    }

    /// What E6 Code starts for `path`, as judged with this Mac's accounts from `top` down.
    fn started(top: &Folder, folders: &[&Path], path: &Path) -> Result<Vec<OsString>, Blocked> {
        judged_whole(top, folders, path).map(|judged| judged.start)
    }

    fn judged_whole(
        top: &Folder,
        folders: &[&Path],
        path: &Path,
    ) -> Result<super::Judged, Blocked> {
        let reader = Below::new(top.path());
        let users = Users::this_mac();
        // SAFETY: getuid can't fail.
        let user = unsafe { libc::getuid() };
        let judge = Judge {
            user,
            accounts: &users,
            reader: &reader,
        };
        let cleaned = searched(folders, &reader).cleaned(&judge);
        may_start(path, &cleaned, &judge)
    }

    fn words(words: &[&dyn AsRef<OsStr>]) -> Vec<OsString> {
        words.iter().map(|word| word.as_ref().to_owned()).collect()
    }

    /// The kernel and `env` start the interpreter and the program by the paths that the script names, which a link can
    /// change after the judgement. E6 Code starts the real paths that were judged instead, and tells `env` by the real
    /// path of the file, not by the name that the script gives it.
    #[test]
    fn what_starts_is_what_was_judged_the_real_interpreter_and_for_env_the_real_program() {
        let top = Folder::new("judged-start");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        program(&shared.join("e6-test-node"), "#!/bin/sh\n", 0o755);
        open_to_all(&shared);
        let node = program(&safe.join("e6-test-node"), "#!/bin/sh\n", 0o755);
        let list: [&Path; 3] = [&shared, &safe, &bin];

        let binary = program(&bin.join("claude"), "binary", 0o755);
        assert_eq!(started(&top, &list, &binary), Ok(words(&[&binary])));

        let sh = safe.join("sh");
        symlink("/bin/sh", &sh).unwrap();
        let script = program(
            &bin.join("codex"),
            &format!("#!{} -e\n", sh.display()),
            0o755,
        );
        assert_eq!(
            started(&top, &list, &script),
            Ok(words(&[&"/bin/sh", &"-e", &script]))
        );

        let env = |line: &str| {
            let script = program(&bin.join("codex"), &format!("#!{line}\n"), 0o755);
            started(&top, &list, &script).map(|start| {
                assert_eq!(start.last(), Some(&script.clone().into_os_string()));
                start[..start.len() - 1].to_vec()
            })
        };
        assert_eq!(
            env("/usr/bin/env -i A=b e6-test-node --flag"),
            Ok(words(&[&"/usr/bin/env", &"-i", &"A=b", &node, &"--flag"]))
        );
        assert_eq!(
            env("/usr/bin/env -S e6-test-node --flag"),
            Ok(words(&[&"/usr/bin/env", &node, &"--flag"]))
        );
        assert_eq!(
            env(&format!("/usr/bin/env {}", node.display())),
            Ok(words(&[&"/usr/bin/env", &node]))
        );

        // A link with another name that leads to env is env.
        let renamed = safe.join("myenv");
        symlink("/usr/bin/env", &renamed).unwrap();
        assert_eq!(
            env(&format!("{} e6-test-node", renamed.display())),
            Ok(words(&[&"/usr/bin/env", &node]))
        );
    }

    /// The kernel and `env` split a first line only at spaces and tabs. A line with any other byte that isn't
    /// printable ASCII can't start.
    #[test]
    fn a_first_line_splits_only_at_spaces_and_tabs_and_other_unprintable_bytes_block() {
        let top = Folder::new("line-bytes");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        let node = program(&safe.join("e6-test-node"), "#!/bin/sh\n", 0o755);
        let tool = bin.join("codex");
        let line = |bytes: &[u8]| {
            std::fs::write(&tool, [b"#!", bytes, b"\n"].concat()).unwrap();
            std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
            judged(&top, &[&safe, &bin], &tool)
        };
        assert_eq!(line(b"/usr/bin/env\t-i\te6-test-node"), Ok(Some(node)));
        for bytes in [
            "/usr/bin/env -S\u{a0}e6-test-node".as_bytes(),
            "/usr/bin/env e6-test-node\u{a0}".as_bytes(),
            b"/usr/bin/env e6-test-node\xff",
            b"/usr/bin/env e6-test-node\r",
            b"/usr/bin/env\x0be6-test-node",
        ] {
            assert_eq!(
                line(bytes),
                Err(Blocked::NoInterpreter),
                "{}",
                String::from_utf8_lossy(bytes)
            );
        }
    }

    #[test]
    fn the_first_runnable_program_in_list_order_is_found_after_links_are_followed() {
        let top = Folder::new("find");
        let [first, second, third] = ["first", "second", "third"].map(|name| top.folder(name));
        program(&first.join("claude"), "not runnable", 0o644);
        std::fs::create_dir(second.join("codex")).unwrap();
        let real = program(&third.join("real-claude"), "#!/bin/sh\n", 0o755);
        symlink(&real, second.join("claude")).unwrap();
        program(&third.join("codex"), "#!/bin/sh\n", 0o755);
        let reader = Below::new(top.path());
        let list = searched(&[&first, &second, &third], &reader);
        assert_eq!(find(Tool::ClaudeCode, &list, &reader), Some(real));
        assert_eq!(find(Tool::Codex, &list, &reader), Some(third.join("codex")));
        assert_eq!(find(Tool::Grok, &list, &reader), None);
    }

    #[test]
    fn a_copy_that_this_user_cant_run_is_passed_over_for_a_later_one_this_user_can_run() {
        let top = Folder::new("find-access");
        let [first, second, third] = ["first", "second", "third"].map(|name| top.folder(name));
        // Only others, or only the group and others, may run these two.
        program(&first.join("claude"), "#!/bin/sh\n", 0o601);
        program(&second.join("claude"), "#!/bin/sh\n", 0o645);
        let runnable = program(&third.join("claude"), "#!/bin/sh\n", 0o755);
        let reader = Below::new(top.path());
        let list = searched(&[&first, &second, &third], &reader);
        assert_eq!(find(Tool::ClaudeCode, &list, &reader), Some(runnable));
    }

    #[test]
    fn gemini_is_found_by_the_antigravity_program_alone_or_the_gemini_cli_alone() {
        let top = Folder::new("gemini");
        let [one, two] = ["one", "two"].map(|name| top.folder(name));
        program(&one.join("agy"), "#!/bin/sh\n", 0o755);
        program(&two.join("gemini"), "#!/bin/sh\n", 0o755);
        let reader = Below::new(top.path());
        assert_eq!(
            find(Tool::Gemini, &searched(&[&one], &reader), &reader),
            Some(one.join("agy"))
        );
        assert_eq!(
            find(Tool::Gemini, &searched(&[&two], &reader), &reader),
            Some(two.join("gemini"))
        );
    }

    #[test]
    fn a_program_in_a_safe_place_may_start() {
        let top = Folder::new("safe");
        let bin = top.folder("bin");
        let tool = program(&bin.join("claude"), "\x7fELF or Mach-O", 0o755);
        assert_eq!(judged(&top, &[&bin], &tool), Ok(None));
        let script = program(&bin.join("codex"), "#!/bin/sh\necho\n", 0o755);
        assert_eq!(judged(&top, &[&bin], &script), Ok(None));
    }

    #[test]
    fn a_program_others_can_change_or_under_a_folder_they_can_change_may_not_start() {
        let top = Folder::new("changeable");
        let bin = top.folder("bin");
        let tool = program(&bin.join("claude"), "binary", 0o757);
        assert_eq!(
            judged(&top, &[&bin], &tool),
            Err(Blocked::Changeable(Changeable {
                path: tool.clone(),
                why: Why::Everyone
            }))
        );

        let shared = top.folder("shared");
        let safe = top.folder("shared/safe");
        open_to_all(&shared);
        let tool = program(&safe.join("codex"), "binary", 0o755);
        assert_eq!(
            judged(&top, &[&safe], &tool),
            Err(Blocked::Changeable(Changeable {
                path: shared,
                why: Why::Everyone
            }))
        );
    }

    #[test]
    fn a_link_counts_where_it_leads_not_where_it_lies() {
        let top = Folder::new("links");
        let [shared, safe] = ["shared", "safe"].map(|name| top.folder(name));
        let real = program(&safe.join("claude"), "binary", 0o755);
        symlink(&real, shared.join("claude")).unwrap();
        open_to_all(&shared);
        assert_eq!(judged(&top, &[], &shared.join("claude")), Ok(None));

        let other = top.folder("other");
        let inside = top.folder("other/inside");
        let changeable = program(&inside.join("codex"), "binary", 0o755);
        symlink(&changeable, safe.join("codex")).unwrap();
        open_to_all(&other);
        assert_eq!(
            judged(&top, &[], &safe.join("codex")),
            Err(Blocked::Changeable(Changeable {
                path: other,
                why: Why::Everyone
            }))
        );
    }

    #[test]
    fn a_script_finding_its_interpreter_through_the_list_never_gets_a_planted_one() {
        let top = Folder::new("planted");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        program(&shared.join("e6-test-node"), "#!/bin/sh\n", 0o755);
        open_to_all(&shared);
        let node = program(&safe.join("e6-test-node"), "#!/bin/sh\n", 0o755);
        let tool = program(&bin.join("codex"), "#!/usr/bin/env e6-test-node\n", 0o755);
        assert_eq!(judged(&top, &[&shared, &safe, &bin], &tool), Ok(Some(node)));

        let flags = program(
            &bin.join("claude"),
            "#!/usr/bin/env -S e6-test-node --flag\n",
            0o755,
        );
        assert_eq!(
            judged(&top, &[&shared, &safe, &bin], &flags),
            Ok(Some(safe.join("e6-test-node")))
        );
        // env given its own folder list would search folders that E6 Code didn't judge.
        let own_list = program(
            &bin.join("grok"),
            "#!/usr/bin/env PATH=/tmp e6-test-node\n",
            0o755,
        );
        assert_eq!(
            judged(&top, &[&safe, &bin], &own_list),
            Err(Blocked::NoInterpreter)
        );
        // Only the planted one: no interpreter in the cleaned list.
        assert_eq!(
            judged(&top, &[&shared, &bin], &tool),
            Err(Blocked::NoInterpreter)
        );
    }

    #[test]
    fn env_words_that_could_name_other_folders_or_an_unjudged_program_block_and_plain_ones_still_work()
     {
        let top = Folder::new("env-words");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        open_to_all(&shared);
        let node = program(&safe.join("e6-test-node"), "#!/bin/sh\n", 0o755);
        let (shared, safe_text) = (shared.display(), safe.display());
        let outcome = |words: &str| {
            let tool = program(
                &bin.join("codex"),
                &format!("#!/usr/bin/env {words}\n"),
                0o755,
            );
            (words.to_owned(), judged(&top, &[&safe, &bin], &tool))
        };
        let blocked = [
            format!("-iP{shared} e6-test-node"),
            format!("-vP{shared} e6-test-node"),
            format!("-iSPATH={shared} e6-test-node"),
            format!("-S'PATH={shared}' e6-test-node"),
            format!("-S \"PATH={shared}\" e6-test-node"),
            format!("-S\"PATH={shared}\" e6-test-node"),
            format!("-S'P'ATH={shared} e6-test-node"),
            format!("-S\\_PATH={shared} e6-test-node"),
            format!("-C {safe_text} e6-test-node"),
            "-x e6-test-node".to_owned(),
            "1A=b e6-test-node".to_owned(),
            format!("{safe_text}/a=b e6-test-node"),
            "-S $X e6-test-node".to_owned(),
            "-u".to_owned(),
            // env reads no option after the first setting: it would start a file with the option's name.
            "A=b -i e6-test-node".to_owned(),
            "A=b - e6-test-node".to_owned(),
            "A=b -u HOME e6-test-node".to_owned(),
            "A=b -S e6-test-node".to_owned(),
            "-S A=b -i e6-test-node".to_owned(),
            // env drops -S text from a word that starts with # on.
            "-S #e6-test-node e6-test-node".to_owned(),
            "-S e6-test-node #c".to_owned(),
        ];
        let blocked: Vec<_> = blocked.iter().map(|words| outcome(words)).collect();
        let expected: Vec<_> = blocked
            .iter()
            .map(|(words, _)| (words.clone(), Err(Blocked::NoInterpreter)))
            .collect();
        assert_eq!(blocked, expected);

        let plain = [
            "e6-test-node",
            "-i e6-test-node",
            "- e6-test-node",
            "-u HOME e6-test-node",
            "-S e6-test-node --flag",
            "-Se6-test-node",
            "A=b e6-test-node",
            "-S A_1=b e6-test-node",
        ];
        let plain: Vec<_> = plain.iter().map(|words| outcome(words)).collect();
        let expected: Vec<_> = plain
            .iter()
            .map(|(words, _)| (words.clone(), Ok(Some(node.clone()))))
            .collect();
        assert_eq!(plain, expected);
    }

    #[test]
    fn a_script_naming_an_interpreter_others_can_change_by_full_path_may_not_start() {
        let top = Folder::new("interpreter");
        let [shared, bin] = ["shared", "bin"].map(|name| top.folder(name));
        let interpreter = program(&shared.join("node"), "#!/bin/sh\n", 0o755);
        open_to_all(&shared);
        let text = format!("#!{} --flag\n", interpreter.display());
        let tool = program(&bin.join("codex"), &text, 0o755);
        assert_eq!(
            judged(&top, &[&bin], &tool),
            Err(Blocked::Changeable(Changeable {
                path: shared,
                why: Why::Everyone
            }))
        );
        let relative = program(&bin.join("claude"), "#!node\n", 0o755);
        assert_eq!(
            judged(&top, &[&bin], &relative),
            Err(Blocked::NoInterpreter)
        );
    }
}
