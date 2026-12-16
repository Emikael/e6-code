//! Finds a tool's program in the searched folders, and judges it right before each start (BD-009, "Finding a tool" and
//! "Programs that another user can change").

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use super::Tool;
use super::changeable::{Changeable, Judge, Reader, Why};
use super::folders::{Cleaned, Searched, Skipped};

/// Why E6 Code may not start a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// Another user can change the program, its interpreter, or a folder above one of them.
    Changeable(Changeable),
    /// The program is a script whose first line E6 Code won't start: its interpreter isn't named by a full path or
    /// found in the cleaned folder list, or its words could start something that isn't judged.
    NoInterpreter,
    /// The program, its interpreter, or the program that `env` starts lies inside an added repository, a worktree, or a
    /// folder of E6 Code's own.
    Skipped,
}

/// A program to judge: the path that is judged, after links are followed, and the name it gets as its first argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub path: PathBuf,
    pub name: PathBuf,
}

impl Program {
    /// A program named by the path that is judged, such as the login shell.
    pub fn at(path: &Path) -> Program {
        Program {
            path: path.to_owned(),
            name: path.to_owned(),
        }
    }
}

/// The first program of `tool` in the searched folders that can be run, as a new Terminal window would find it: its
/// real path, after links are followed, and the searched folder, whose links are already followed, joined with the
/// tool's name, which becomes its name. In each folder, the tool's first program name comes first. A program whose real
/// path lies inside a skipped folder is passed over, as if it weren't there.
pub fn find(tool: Tool, searched: &Searched, reader: &dyn Reader) -> Option<Program> {
    searched.folders().iter().find_map(|folder| {
        tool.programs().iter().find_map(|name| {
            let name = folder.join(name);
            let path = runnable(&name, reader)?;
            if searched.skipped().holds(&path) {
                return None;
            }
            Some(Program { path, name })
        })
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

/// A program that may start, as judged right now. What it holds to start is the only way to start it: it keeps no
/// path of the program apart from that.
///
/// ```compile_fail
/// fn started(judged: &e6_code::coding_tools::finder::Judged) -> &std::path::Path {
///     &judged.program
/// }
/// ```
///
/// Nor does it hold the interpreter apart from what starts:
///
/// ```compile_fail
/// fn interpreter(judged: &e6_code::coding_tools::finder::Judged) -> &Option<std::path::PathBuf> {
///     &judged.interpreter
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// What E6 Code starts, before the tool's own arguments.
    pub start: Launch,
}

/// How a judged program starts. The real path that was judged starts, so that no link can be changed between the
/// judgement and the start, and the program gets the name as it is written, as version-manager shims pick their
/// program by it. For a script, what starts is its interpreter, then the script. Only the finder makes one:
///
/// ```compile_fail
/// fn made() -> e6_code::coding_tools::finder::Launch {
///     e6_code::coding_tools::finder::Launch {
///         path: "/bin/sh".into(),
///         name: "sh".into(),
///         words: Vec::new(),
///         changes: Vec::new(),
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    path: PathBuf,
    name: OsString,
    words: Vec<OsString>,
    changes: Vec<Change>,
}

impl Launch {
    /// The real path that was judged.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The name the program gets as its first argument: the searched folder joined with the tool's name, or the
    /// interpreter as the script names it.
    pub fn name(&self) -> &OsStr {
        &self.name
    }

    /// Its words, before the tool's own arguments: the path of each script that starts through it.
    pub fn words(&self) -> &[OsString] {
        &self.words
    }

    /// What the words after `env` on a script's first line do to the variables, in order. E6 Code applies them itself,
    /// after it sets the basic variables and the folder list, and doesn't start `env`.
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// The same launch under another first argument, such as the `-` name that starts a login shell.
    pub(super) fn named(self, name: OsString) -> Launch {
        Launch { name, ..self }
    }

    /// A launch made by hand, for tests of what starts it.
    #[cfg(test)]
    pub(crate) fn made(
        path: PathBuf,
        name: OsString,
        words: Vec<OsString>,
        changes: Vec<Change>,
    ) -> Launch {
        Launch {
            path,
            name,
            words,
            changes,
        }
    }
}

/// A change that a word after `env` makes to the variables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// `-i` or `-`: none of the variables so far.
    Clear,
    /// `-u NAME`.
    Remove(OsString),
}

/// Judges `program` and, when it is a script, its interpreter, and each script that `env` finds after it. A program
/// reached through a link starts under its name in the folder that holds the link, which the judgement of the real path
/// doesn't reach. For a tool that was found, that folder must be in the cleaned list; for a program named by its own
/// path, such as the login shell, it must pass the judge. Otherwise the program is blocked as a file planted there
/// would be. So is a tool found in a searched folder that the cleaned list left out, with the reason it was left out,
/// such as a list entry that is a link in a folder another user can change. Nothing that starts may lie inside one of
/// `skipped`, by the path as written or the real path; that is checked first.
pub fn may_start(
    program: &Program,
    cleaned: &Cleaned,
    skipped: &Skipped,
    judge: &Judge,
) -> Result<Judged, Blocked> {
    if skipped.holds(&program.name) {
        return Err(Blocked::Skipped);
    }
    let folder = program.name.parent().unwrap_or(Path::new("/"));
    if let Some(why) = cleaned.left_out(folder) {
        return Err(Blocked::Changeable(why.clone()));
    }
    if program.name != program.path && !cleaned.folders().iter().any(|clean| clean == folder) {
        let why = judge.judge(folder).err().unwrap_or(Changeable {
            path: folder.to_owned(),
            why: Why::CantTell,
        });
        return Err(Blocked::Changeable(why));
    }
    let real = judged(&program.path, skipped, judge)?;
    let start = launch(
        real,
        program.name.clone().into_os_string(),
        &Levels {
            cleaned,
            skipped,
            judge,
        },
        0,
    )?;
    Ok(Judged { start })
}

/// What judges each level of a start: the cleaned list, the skipped folders, and the judge.
struct Levels<'a> {
    cleaned: &'a Cleaned,
    skipped: &'a Skipped,
    judge: &'a Judge<'a>,
}

/// The real path of the program named `named`, judged: it may not lie inside a skipped folder by the path as written or
/// the real path, and the folder of every part of the written path is judged, link or not, as the program starts under
/// that name. No read decides whether a folder is judged, so a link swapped for a folder between reads can't skip one.
/// The path is followed once, and what it led to is what is judged and what starts. When the judge's own read of it
/// leads elsewhere, a link changed in between, and E6 Code can't tell.
fn judged(named: &Path, skipped: &Skipped, judge: &Judge) -> Result<PathBuf, Blocked> {
    if skipped.holds(named) {
        return Err(Blocked::Skipped);
    }
    let real = judge.reader.real(named).map_err(|_| {
        Blocked::Changeable(Changeable {
            path: named.to_owned(),
            why: Why::CantTell,
        })
    })?;
    if skipped.holds(&real) {
        return Err(Blocked::Skipped);
    }
    for folder in named.ancestors().skip(1) {
        judge.judge(folder).map_err(Blocked::Changeable)?;
    }
    let judged = judge.judge(&real).map_err(Blocked::Changeable)?;
    if judged != real {
        return Err(Blocked::Changeable(Changeable {
            path: real,
            why: Why::CantTell,
        }));
    }
    Ok(judged)
}

/// The most levels of scripts in one start: the program and the scripts that `env` finds after it.
const LEVELS: usize = 4;

/// How the judged file at `real`, named `name`, starts: as itself when it isn't a script, and otherwise through its
/// interpreter, judged in turn, with the script's real path after the interpreter's words. `scripts` counts the scripts
/// read so far, so that a level past the fourth blocks, and so does a loop.
fn launch(
    real: PathBuf,
    name: OsString,
    levels: &Levels,
    scripts: usize,
) -> Result<Launch, Blocked> {
    let Some(line) = first_line(&real)? else {
        return Ok(Launch {
            path: real,
            name,
            words: Vec::new(),
            changes: Vec::new(),
        });
    };
    if scripts == LEVELS {
        return Err(Blocked::NoInterpreter);
    }
    let mut start = interpreter(&words(&line)?, levels, scripts + 1)?;
    start.words.push(real.into_os_string());
    Ok(start)
}

/// How the script whose first line has `words` starts, all judged, before the script's own path. The first word is
/// `env` when its name or the name of its real file is `env`, and the program that `env` starts can't be `env` in turn,
/// as that `env` would read the script's path as its own words. Any word after an interpreter other than `env`, or
/// after the program that `env` starts, blocks: the program could read it as a program or file to find, unjudged, as a
/// copy of `env` under another name reads `-Sname`. The program that `env` starts may be a script in turn: what its own
/// `env` changes comes after what this `env` changes, as they run in that order.
fn interpreter(words: &[&str], levels: &Levels, scripts: usize) -> Result<Launch, Blocked> {
    let (first, words) = words.split_first().ok_or(Blocked::NoInterpreter)?;
    let named = Path::new(first);
    if !named.is_absolute() {
        return Err(Blocked::NoInterpreter);
    }
    let real = judged(named, levels.skipped, levels.judge)?;
    if !is_env(named, &real) {
        if !words.is_empty() {
            return Err(Blocked::NoInterpreter);
        }
        // The kernel would start a script here by its own first line, which isn't judged.
        if first_line(&real)?.is_some() {
            return Err(Blocked::NoInterpreter);
        }
        return Ok(Launch {
            path: real,
            name: OsString::from(first),
            words: Vec::new(),
            changes: Vec::new(),
        });
    }
    let line = env_line(words)?;
    let named = Path::new(line.program);
    let found = if line.program.contains('/') {
        if !named.is_absolute() {
            return Err(Blocked::NoInterpreter);
        }
        named.to_owned()
    } else {
        levels
            .cleaned
            .folders()
            .iter()
            .map(|folder| folder.join(line.program))
            .find(|path| runnable(path, levels.judge.reader).is_some())
            .ok_or(Blocked::NoInterpreter)?
    };
    let real = judged(&found, levels.skipped, levels.judge)?;
    if is_env(named, &real) {
        return Err(Blocked::NoInterpreter);
    }
    let mut start = launch(real, OsString::from(line.program), levels, scripts)?;
    start.changes.splice(0..0, line.changes);
    Ok(start)
}

/// Whether the program `named`, whose real path is `real`, is `env`: by the name as written or the name of its real
/// file, as Homebrew's gnubin/env leads to a file named genv.
fn is_env(named: &Path, real: &Path) -> bool {
    [named, real]
        .iter()
        .any(|path| path.file_name().is_some_and(|name| name == "env"))
}

/// The most of a script's first line that E6 Code reads.
const LINE_CAP: usize = 512;

/// The bytes after `#!` on the first line of `path`, when the file is a script, read as the kernel reads them: up to
/// the first `#` or the line's end. A line that doesn't end within the first 512 bytes blocks, which is stricter than
/// the kernel: it also runs such a line when a `#` comes within those bytes. A file that can't be read counts as
/// changeable with the reason "can't tell", as the kernel reads it all the same. So does anything but a regular file:
/// it is opened without waiting (`O_NONBLOCK`), so a FIFO can't hold up a look or **Sign in** outside their limits.
fn first_line(path: &Path) -> Result<Option<Vec<u8>>, Blocked> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let cant_tell = || {
        Blocked::Changeable(Changeable {
            path: path.to_owned(),
            why: Why::CantTell,
        })
    };
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| cant_tell())?;
    if !file.metadata().map_err(|_| cant_tell())?.is_file() {
        return Err(cant_tell());
    }
    let mut head = Vec::with_capacity(LINE_CAP);
    file.take(LINE_CAP as u64)
        .read_to_end(&mut head)
        .map_err(|_| cant_tell())?;
    let Some(rest) = head.strip_prefix(b"#!") else {
        return Ok(None);
    };
    let end = rest
        .iter()
        .position(|byte| *byte == b'\n')
        .ok_or(Blocked::NoInterpreter)?;
    let line = &rest[..end];
    let line = line
        .iter()
        .position(|byte| *byte == b'#')
        .map_or(line, |hash| &line[..hash]);
    Ok(Some(line.to_vec()))
}

/// The words of a first line, split as the kernel and `env -S` split it: only at spaces and tabs. A line with any other
/// byte that isn't printable ASCII can't start, as another split would read it otherwise.
fn words(line: &[u8]) -> Result<Vec<&str>, Blocked> {
    if !line
        .iter()
        .all(|byte| *byte == b'\t' || (b' '..=b'~').contains(byte))
    {
        return Err(Blocked::NoInterpreter);
    }
    let line = std::str::from_utf8(line).map_err(|_| Blocked::NoInterpreter)?;
    Ok(line
        .split([' ', '\t'])
        .filter(|word| !word.is_empty())
        .collect())
}

/// The words after `env` on a first line, read as `env` reads them.
struct EnvLine<'a> {
    /// What the options do to the variables, in order.
    changes: Vec<Change>,
    /// The program that `env` runs, as the line names it.
    program: &'a str,
}

/// Reads the words after `env` on a first line. Only the forms whose meaning is plain are read, and anything else gives
/// no interpreter: `-i`, `-`, `-u NAME`, and `-S` text without quotes, backslashes or `$`, which is dropped and whose
/// text is read as more words. Other options, such as `-P` and `-C`, could name folders that E6 Code doesn't judge. A
/// `NAME=value` setting gives no interpreter either: it could make the program load a file that E6 Code never judged,
/// such as `BASH_ENV`, or `NODE_OPTIONS` with `--require`. Then comes the program, and no word after it.
fn env_line<'a>(words: &[&'a str]) -> Result<EnvLine<'a>, Blocked> {
    let mut words: std::collections::VecDeque<&'a str> = words.iter().copied().collect();
    let mut changes = Vec::new();
    while let Some(word) = words.pop_front() {
        if word == "-i" || word == "-" {
            changes.push(Change::Clear);
            continue;
        }
        if word == "-u" {
            let name = words.pop_front().ok_or(Blocked::NoInterpreter)?;
            // env fails on a name that holds `=`.
            if name.contains('=') {
                return Err(Blocked::NoInterpreter);
            }
            changes.push(Change::Remove(OsString::from(name)));
            continue;
        }
        if let Some(text) = word.strip_prefix("-S") {
            let text = match text {
                "" => words.pop_front().ok_or(Blocked::NoInterpreter)?,
                text => text,
            };
            let plain = |word: &&str| !word.contains(['\'', '"', '\\', '$']);
            if !plain(&text) || !words.iter().all(plain) {
                return Err(Blocked::NoInterpreter);
            }
            words.push_front(text);
            continue;
        }
        if word.starts_with('-') || word.contains('=') || !words.is_empty() {
            return Err(Blocked::NoInterpreter);
        }
        return Ok(EnvLine {
            changes,
            program: word,
        });
    }
    Err(Blocked::NoInterpreter)
}

#[cfg(test)]
mod tests {
    use super::{Blocked, Change, Launch, Program, find, may_start};
    use crate::coding_tools::Tool;
    use crate::coding_tools::changeable::{Changeable, Facts, Judge, Reader, Why};
    use crate::coding_tools::folders::{Searched, Skipped};
    use crate::coding_tools::mac::Users;
    use crate::coding_tools::testing::{Below, Folder, fifo, free_fifo};
    use std::ffi::{OsStr, OsString};
    use std::io;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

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
        Searched::new(&list, &Skipped::default(), reader)
    }

    /// The real path that starts for `path`, as judged with this Mac's accounts from `top` down: the program itself,
    /// or the interpreter that its first line leads to.
    fn judged(top: &Folder, folders: &[&Path], path: &Path) -> Result<PathBuf, Blocked> {
        started(top, folders, path).map(|start| start.path)
    }

    /// What E6 Code starts for `path`, as judged with this Mac's accounts from `top` down.
    fn started(top: &Folder, folders: &[&Path], path: &Path) -> Result<Launch, Blocked> {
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
        may_start(&Program::at(path), &cleaned, &Skipped::default(), &judge)
            .map(|judged| judged.start)
    }

    fn words(words: &[&dyn AsRef<OsStr>]) -> Vec<OsString> {
        words.iter().map(|word| word.as_ref().to_owned()).collect()
    }

    fn launch(
        path: &dyn AsRef<Path>,
        name: &dyn AsRef<OsStr>,
        words: Vec<OsString>,
        changes: Vec<Change>,
    ) -> Launch {
        Launch::made(
            path.as_ref().to_owned(),
            name.as_ref().to_owned(),
            words,
            changes,
        )
    }

    /// The kernel and `env` start the interpreter and the program by the paths that the script names, which a link can
    /// change after the judgement. E6 Code starts the real paths that were judged instead, under the names as written,
    /// tells `env` by the name as written or the name of its real file, and applies `env`'s words itself.
    #[test]
    fn what_starts_is_what_was_judged_the_real_interpreter_and_for_env_the_real_program() {
        let top = Folder::new("judged-start");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        program(&shared.join("e6-test-node"), "#!/bin/sh\n", 0o755);
        open_to_all(&shared);
        let node = program(&safe.join("e6-test-node"), "binary", 0o755);
        let list: [&Path; 3] = [&shared, &safe, &bin];

        let binary = program(&bin.join("claude"), "binary", 0o755);
        assert_eq!(
            started(&top, &list, &binary),
            Ok(launch(&binary, &binary, vec![], vec![]))
        );

        let sh = safe.join("sh");
        symlink("/bin/sh", &sh).unwrap();
        let script = program(&bin.join("codex"), &format!("#!{}\n", sh.display()), 0o755);
        assert_eq!(
            started(&top, &list, &script),
            Ok(launch(&"/bin/sh", &sh, words(&[&script]), vec![]))
        );

        let env = |line: &str| {
            let script = program(&bin.join("codex"), &format!("#!{line}\n"), 0o755);
            started(&top, &list, &script).map(|mut start| {
                assert_eq!(start.words.pop(), Some(script.clone().into_os_string()));
                start
            })
        };
        assert_eq!(
            env("/usr/bin/env -i e6-test-node"),
            Ok(launch(&node, &"e6-test-node", vec![], vec![Change::Clear]))
        );
        assert_eq!(
            env("/usr/bin/env -u HOME e6-test-node"),
            Ok(launch(
                &node,
                &"e6-test-node",
                vec![],
                vec![Change::Remove("HOME".into())]
            ))
        );
        assert_eq!(
            env("/usr/bin/env -S e6-test-node"),
            Ok(launch(&node, &"e6-test-node", vec![], vec![]))
        );
        assert_eq!(
            env(&format!("/usr/bin/env {}", node.display())),
            Ok(launch(&node, &node, vec![], vec![]))
        );

        // A link with another name that leads to env is env.
        let renamed = safe.join("myenv");
        symlink("/usr/bin/env", &renamed).unwrap();
        assert_eq!(
            env(&format!("{} e6-test-node", renamed.display())),
            Ok(launch(&node, &"e6-test-node", vec![], vec![]))
        );

        // A link named env whose real file has another name, as Homebrew's gnubin/env leads to genv, is env too.
        let genv = program(&safe.join("genv"), "binary", 0o755);
        let gnubin = top.folder("gnubin");
        symlink(&genv, gnubin.join("env")).unwrap();
        assert_eq!(
            env(&format!("{} e6-test-node", gnubin.join("env").display())),
            Ok(launch(&node, &"e6-test-node", vec![], vec![]))
        );
    }

    /// E6 Code doesn't start `env`, so a program whose real path holds `=` starts as any other.
    #[test]
    fn a_program_for_env_whose_real_path_holds_an_equals_sign_starts() {
        let top = Folder::new("env-equals");
        let [safe, odd, bin] = ["safe", "a=b", "bin"].map(|name| top.folder(name));
        let inside = program(&odd.join("e6-test-node"), "binary", 0o755);
        symlink(&inside, safe.join("linked-node")).unwrap();
        for line in [
            "/usr/bin/env e6-test-node".to_owned(),
            format!("/usr/bin/env {}", safe.join("linked-node").display()),
        ] {
            let script = program(&bin.join("codex"), &format!("#!{line}\n"), 0o755);
            assert_eq!(
                started(&top, &[&odd, &bin], &script).map(|start| start.path),
                Ok(inside.clone()),
                "{line}"
            );
        }
    }

    /// The kernel and `env` split a first line only at spaces and tabs. A line with any other byte that isn't
    /// printable ASCII can't start.
    #[test]
    fn a_first_line_splits_only_at_spaces_and_tabs_and_other_unprintable_bytes_block() {
        let top = Folder::new("line-bytes");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        let node = program(&safe.join("e6-test-node"), "binary", 0o755);
        let tool = bin.join("codex");
        let line = |bytes: &[u8]| {
            std::fs::write(&tool, [b"#!", bytes, b"\n"].concat()).unwrap();
            std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
            judged(&top, &[&safe, &bin], &tool)
        };
        assert_eq!(line(b"/usr/bin/env\t-i\te6-test-node"), Ok(node));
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

    /// The kernel reads a first line up to its first `#` or its end. E6 Code also blocks a line with no end within 512
    /// bytes, even when a `#` comes within them, which is stricter than the kernel.
    #[test]
    fn a_first_line_ends_at_its_first_hash_and_one_with_no_end_in_512_bytes_blocks() {
        let top = Folder::new("line-end");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        let node = program(&safe.join("e6-test-node"), "binary", 0o755);
        let tool = bin.join("codex");
        let line = |text: &str| {
            program(&tool, &format!("#!{text}"), 0o755);
            started(&top, &[&safe, &bin], &tool)
        };
        assert_eq!(
            line("/usr/bin/env e6-test-node # a note\n"),
            Ok(launch(&node, &"e6-test-node", words(&[&tool]), vec![]))
        );
        // 2 bytes of #!, 509 of line and its end: 512 bytes.
        let fits = format!("{:<509}\n", "/usr/bin/env e6-test-node");
        assert_eq!(line(&fits).map(|start| start.path), Ok(node.clone()));
        let too_long = format!("{:<510}\n", "/usr/bin/env e6-test-node");
        assert_eq!(line(&too_long), Err(Blocked::NoInterpreter));
        assert_eq!(
            line("/usr/bin/env e6-test-node"),
            Err(Blocked::NoInterpreter)
        );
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
        assert_eq!(
            find(Tool::ClaudeCode, &list, &reader),
            Some(Program {
                path: real,
                name: second.join("claude")
            })
        );
        assert_eq!(
            find(Tool::Codex, &list, &reader),
            Some(Program::at(&third.join("codex")))
        );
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
        assert_eq!(
            find(Tool::ClaudeCode, &list, &reader),
            Some(Program::at(&runnable))
        );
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
            Some(Program::at(&one.join("agy")))
        );
        assert_eq!(
            find(Tool::Gemini, &searched(&[&two], &reader), &reader),
            Some(Program::at(&two.join("gemini")))
        );
    }

    #[test]
    fn a_program_in_a_safe_place_may_start() {
        let top = Folder::new("safe");
        let bin = top.folder("bin");
        let tool = program(&bin.join("claude"), "\x7fELF or Mach-O", 0o755);
        assert_eq!(judged(&top, &[&bin], &tool), Ok(tool.clone()));
        let script = program(&bin.join("codex"), "#!/bin/sh\necho\n", 0o755);
        assert_eq!(judged(&top, &[&bin], &script), Ok(PathBuf::from("/bin/sh")));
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
        let [links, safe] = ["links", "safe"].map(|name| top.folder(name));
        let real = program(&safe.join("claude"), "binary", 0o755);
        symlink(&real, links.join("claude")).unwrap();
        assert_eq!(judged(&top, &[], &links.join("claude")), Ok(real));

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

    /// Manager's second ruling on the review of `641ae71`: a program named by its own path, such as the login shell,
    /// starts under that path, so when the path is a link, the folder that holds the link must be safe too.
    #[test]
    fn a_program_named_by_a_link_in_a_folder_another_user_can_change_is_blocked() {
        let top = Folder::new("link-at");
        let [shared, safe] = ["shared", "safe"].map(|name| top.folder(name));
        let real = program(&safe.join("zsh"), "binary", 0o755);
        symlink(&real, shared.join("zsh")).unwrap();
        open_to_all(&shared);
        assert_eq!(
            judged(&top, &[], &shared.join("zsh")),
            Err(Blocked::Changeable(Changeable {
                path: shared,
                why: Why::Everyone
            }))
        );
    }

    /// Manager's ruling on the review of `641ae71`: a tool found through a link in a folder that another user can change
    /// is blocked as a file planted there would be, as that folder's path becomes its name. The first copy in the list
    /// stays the one found, so a later safe copy isn't started instead.
    #[test]
    fn a_tool_found_through_a_link_in_a_folder_another_user_can_change_is_blocked() {
        let top = Folder::new("link-folder");
        let [shared, safe] = ["shared", "safe"].map(|name| top.folder(name));
        let real = program(&safe.join("real"), "binary", 0o755);
        program(&safe.join("codex"), "binary", 0o755);
        symlink(&real, shared.join("codex")).unwrap();
        open_to_all(&shared);
        let reader = Below::new(top.path());
        let users = Users::this_mac();
        // SAFETY: getuid can't fail.
        let user = unsafe { libc::getuid() };
        let judge = Judge {
            user,
            accounts: &users,
            reader: &reader,
        };
        let list = searched(&[&shared, &safe], &reader);
        let found = find(Tool::Codex, &list, &reader).unwrap();
        assert_eq!(
            found,
            Program {
                path: real,
                name: shared.join("codex")
            }
        );
        assert_eq!(
            may_start(&found, &list.cleaned(&judge), list.skipped(), &judge),
            Err(Blocked::Changeable(Changeable {
                path: shared,
                why: Why::Everyone
            }))
        );
    }

    /// Manager's ruling on the review of part B: a list entry that is a link, in a folder that another user can change,
    /// could be pointed somewhere else, so a tool found through it is blocked with that folder's reason, though the
    /// folder it leads to is safe. A later entry for the same folder doesn't make it safe, as the first one is searched
    /// first.
    #[test]
    fn a_tool_found_through_a_list_entry_that_is_a_link_in_a_folder_another_user_can_change_is_blocked()
     {
        let top = Folder::new("link-entry");
        let [shared, safe] = ["shared", "safe"].map(|name| top.folder(name));
        let codex = program(&safe.join("codex"), "binary", 0o755);
        let entry = shared.join("bin");
        symlink(&safe, &entry).unwrap();
        open_to_all(&shared);
        let reader = Below::new(top.path());
        let users = Users::this_mac();
        // SAFETY: getuid can't fail.
        let user = unsafe { libc::getuid() };
        let judge = Judge {
            user,
            accounts: &users,
            reader: &reader,
        };
        let blocked = Err(Blocked::Changeable(Changeable {
            path: shared.clone(),
            why: Why::Everyone,
        }));
        for folders in [vec![entry.as_path()], vec![&entry, &safe]] {
            let list = searched(&folders, &reader);
            let found = find(Tool::Codex, &list, &reader).unwrap();
            assert_eq!(found, Program::at(&codex));
            assert_eq!(
                may_start(&found, &list.cleaned(&judge), list.skipped(), &judge),
                blocked
            );
        }
        let list = searched(&[&safe], &reader);
        let found = find(Tool::Codex, &list, &reader).unwrap();
        assert!(may_start(&found, &list.cleaned(&judge), list.skipped(), &judge).is_ok());
    }

    /// The same ruling for an interpreter that `env` finds: one reached only through such an entry isn't found.
    #[test]
    fn a_script_whose_interpreter_is_reached_only_through_a_link_in_a_folder_another_user_can_change_cant_start()
     {
        let top = Folder::new("link-entry-env");
        let [shared, other, bin] = ["shared", "other", "bin"].map(|name| top.folder(name));
        let node = program(&other.join("e6-test-node"), "binary", 0o755);
        let entry = shared.join("bin");
        symlink(&other, &entry).unwrap();
        open_to_all(&shared);
        let tool = program(&bin.join("codex"), "#!/usr/bin/env e6-test-node\n", 0o755);
        assert_eq!(judged(&top, &[&other, &bin], &tool), Ok(node));
        assert_eq!(
            judged(&top, &[&entry, &bin], &tool),
            Err(Blocked::NoInterpreter)
        );
    }

    /// Decision 0011, the link-folder rule for interpreters: an interpreter that a first line names by a link starts
    /// under that path, so the folder that holds the link must be safe too, for the interpreter itself, for `env`, and
    /// for the program that `env` starts when the line names it by its path.
    #[test]
    fn an_interpreter_named_by_a_link_in_a_folder_another_user_can_change_is_blocked() {
        let top = Folder::new("interpreter-link-folder");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        let node = program(&safe.join("e6-test-node"), "binary", 0o755);
        symlink(&node, shared.join("e6-test-node")).unwrap();
        symlink("/usr/bin/env", shared.join("env")).unwrap();
        open_to_all(&shared);
        let blocked = Err(Blocked::Changeable(Changeable {
            path: shared.clone(),
            why: Why::Everyone,
        }));
        for line in [
            format!("#!{}\n", shared.join("e6-test-node").display()),
            format!("#!{} e6-test-node\n", shared.join("env").display()),
            format!("#!/usr/bin/env {}\n", shared.join("e6-test-node").display()),
        ] {
            let tool = program(&bin.join("codex"), &line, 0o755);
            assert_eq!(judged(&top, &[&safe, &bin], &tool), blocked, "{line}");
        }
    }

    /// Manager's ruling (a) on review r2 of part A: a link anywhere along a written path counts, not only its last part.
    /// A path through a folder link in a folder that another user can change is blocked, whether a first line names the
    /// interpreter by it, `env`'s program is named by it, or a program is named by its own path.
    #[test]
    fn a_path_through_a_folder_link_in_a_folder_another_user_can_change_is_blocked() {
        let top = Folder::new("folder-link-on-path");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        program(&safe.join("e6-test-node"), "binary", 0o755);
        symlink(&safe, shared.join("d")).unwrap();
        open_to_all(&shared);
        let written = shared.join("d").join("e6-test-node");
        let blocked = Err(Blocked::Changeable(Changeable {
            path: shared.clone(),
            why: Why::Everyone,
        }));
        for line in [
            format!("#!{}\n", written.display()),
            format!("#!/usr/bin/env {}\n", written.display()),
        ] {
            let tool = program(&bin.join("codex"), &line, 0o755);
            assert_eq!(judged(&top, &[&safe, &bin], &tool), blocked, "{line}");
        }
        assert_eq!(judged(&top, &[], &written), blocked);
    }

    /// Security's M2 on `4675bed`: an interpreter that is a FIFO can't be told, and reading the script's first line
    /// doesn't wait for a writer, as nothing else bounds that wait.
    #[test]
    fn an_interpreter_that_is_a_fifo_is_cant_tell_without_waiting_for_a_writer() {
        let top = Folder::new("fifo-interpreter");
        let bin = top.folder("bin");
        let pipe = bin.join("pipe");
        fifo(&pipe);
        let tool = program(
            &bin.join("codex"),
            &format!("#!{}\n", pipe.display()),
            0o755,
        );
        let (sent, got) = mpsc::channel();
        std::thread::spawn(move || {
            let started = started(&top, &[&bin], &tool);
            drop(sent.send(started));
        });
        let started = got.recv_timeout(Duration::from_secs(5));
        if started.is_err() {
            free_fifo(&pipe);
        }
        assert!(
            matches!(
                &started,
                Ok(Err(Blocked::Changeable(Changeable { path, why: Why::CantTell }))) if *path == pipe
            ),
            "{started:?}"
        );
    }

    /// A reader for which `folder` is a link, as `Below` reads it, on the first read, and a real folder after: another
    /// user swapped the link for a folder between two reads.
    struct LinkThenFolder<'a> {
        below: &'a Below,
        folder: &'a Path,
        reads: AtomicUsize,
    }

    impl Reader for LinkThenFolder<'_> {
        fn facts(&self, path: &Path) -> io::Result<Facts> {
            self.below.facts(path)
        }
        fn real(&self, path: &Path) -> io::Result<PathBuf> {
            if path == self.folder && self.reads.fetch_add(1, Ordering::SeqCst) > 0 {
                return Ok(path.to_owned());
            }
            self.below.real(path)
        }
    }

    /// What E6 Code starts for `path`, judged from `top` down while the link `folder` turns into a folder after the
    /// first read of it.
    fn started_while_swapped(
        top: &Folder,
        folder: &Path,
        folders: &[&Path],
        path: &Path,
    ) -> Result<Launch, Blocked> {
        let below = Below::new(top.path());
        let reader = LinkThenFolder {
            below: &below,
            folder,
            reads: AtomicUsize::new(0),
        };
        let users = Users::this_mac();
        // SAFETY: getuid can't fail.
        let user = unsafe { libc::getuid() };
        let judge = Judge {
            user,
            accounts: &users,
            reader: &reader,
        };
        let cleaned = searched(folders, &below).cleaned(&judge);
        may_start(&Program::at(path), &cleaned, &Skipped::default(), &judge)
            .map(|judged| judged.start)
    }

    /// Security's M1 on `4675bed`: a folder link that another user swaps for a real folder between two reads is judged
    /// all the same. No read decides whether the folder of a part of the written path is judged, so the folder that
    /// held the link, open to everyone, blocks a program named by its own path.
    #[test]
    fn a_folder_link_swapped_for_a_folder_while_judged_still_blocks_a_program_named_by_its_path() {
        let top = Folder::new("swap-own-path");
        let [shared, safe] = ["shared", "safe"].map(|name| top.folder(name));
        program(&safe.join("e6-test-node"), "binary", 0o755);
        symlink(&safe, shared.join("d")).unwrap();
        open_to_all(&shared);
        let written = shared.join("d").join("e6-test-node");
        let started = started_while_swapped(&top, &shared.join("d"), &[], &written);
        assert!(
            matches!(started, Err(Blocked::Changeable(_))),
            "{started:?}"
        );
    }

    /// Security's M1 on `4675bed`, through a script's first line: the interpreter named through the swapped link is
    /// blocked too.
    #[test]
    fn a_folder_link_swapped_for_a_folder_while_judged_still_blocks_an_interpreter() {
        let top = Folder::new("swap-interpreter");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        program(&safe.join("e6-test-node"), "binary", 0o755);
        symlink(&safe, shared.join("d")).unwrap();
        open_to_all(&shared);
        let written = shared.join("d").join("e6-test-node");
        let tool = program(
            &bin.join("codex"),
            &format!("#!{}\n", written.display()),
            0o755,
        );
        let started = started_while_swapped(&top, &shared.join("d"), &[&safe, &bin], &tool);
        assert!(
            matches!(started, Err(Blocked::Changeable(_))),
            "{started:?}"
        );
    }

    /// Nothing inside a skipped folder starts, by the path as written or the real path, whether it is the program, its
    /// interpreter, `env`, or the program that `env` starts. That reason comes first, before another user's changes.
    #[test]
    fn nothing_inside_a_skipped_folder_starts_by_its_path_as_written_or_its_real_path() {
        let top = Folder::new("skipped-start");
        let [repository, safe, bin] = ["repository", "safe", "bin"].map(|name| top.folder(name));
        let reader = Below::new(top.path());
        let users = Users::this_mac();
        let judge = Judge {
            // SAFETY: getuid can't fail.
            user: unsafe { libc::getuid() },
            accounts: &users,
            reader: &reader,
        };
        let skipped = Skipped::new(std::slice::from_ref(&repository), &reader);
        let list = searched(&[&safe, &bin], &reader);
        let start = |path: &Path| {
            may_start(&Program::at(path), &list.cleaned(&judge), &skipped, &judge)
                .map(|judged| judged.start)
        };
        let inside = program(&repository.join("e6-test-node"), "binary", 0o755);
        let linked = safe.join("e6-test-node");
        symlink(&inside, &linked).unwrap();
        symlink("/bin/sh", repository.join("sh")).unwrap();
        symlink("/usr/bin/env", repository.join("env")).unwrap();
        for line in [
            format!("#!{}\n", inside.display()),
            format!("#!{}\n", linked.display()),
            format!("#!{}\n", repository.join("sh").display()),
            format!("#!{} sh\n", repository.join("env").display()),
            "#!/usr/bin/env e6-test-node\n".to_owned(),
            format!("#!/usr/bin/env {}\n", linked.display()),
        ] {
            let tool = program(&bin.join("codex"), &line, 0o755);
            assert_eq!(start(&tool), Err(Blocked::Skipped), "{line}");
        }
        assert_eq!(start(&inside), Err(Blocked::Skipped));
        assert_eq!(start(&linked), Err(Blocked::Skipped));
        open_to_all(&repository);
        assert_eq!(start(&inside), Err(Blocked::Skipped));
    }

    /// `env -u` with a name that holds `=` fails, so E6 Code doesn't read it as a removal.
    #[test]
    fn a_removal_of_a_name_with_an_equals_sign_blocks() {
        let top = Folder::new("unset-equals");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        program(&safe.join("e6-test-node"), "binary", 0o755);
        let tool = program(
            &bin.join("codex"),
            "#!/usr/bin/env -u A=b e6-test-node\n",
            0o755,
        );
        assert_eq!(
            judged(&top, &[&safe, &bin], &tool),
            Err(Blocked::NoInterpreter)
        );
    }

    /// A lone `NAME=value` is a setting, not the program, even when a file of that name could be found in the list.
    #[test]
    fn a_lone_setting_blocks_even_when_a_program_of_that_name_is_in_the_list() {
        let top = Folder::new("lone-setting");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        program(&safe.join("A=b"), "binary", 0o755);
        let tool = program(&bin.join("codex"), "#!/usr/bin/env A=b\n", 0o755);
        assert_eq!(
            judged(&top, &[&safe, &bin], &tool),
            Err(Blocked::NoInterpreter)
        );
    }

    #[test]
    fn a_script_finding_its_interpreter_through_the_list_never_gets_a_planted_one() {
        let top = Folder::new("planted");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        program(&shared.join("e6-test-node"), "#!/bin/sh\n", 0o755);
        open_to_all(&shared);
        let node = program(&safe.join("e6-test-node"), "binary", 0o755);
        let tool = program(&bin.join("codex"), "#!/usr/bin/env e6-test-node\n", 0o755);
        assert_eq!(judged(&top, &[&shared, &safe, &bin], &tool), Ok(node));

        let flags = program(
            &bin.join("claude"),
            "#!/usr/bin/env -S e6-test-node\n",
            0o755,
        );
        assert_eq!(
            judged(&top, &[&shared, &safe, &bin], &flags),
            Ok(safe.join("e6-test-node"))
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
    fn env_words_that_could_name_other_folders_or_load_an_unjudged_file_block_and_plain_ones_still_work()
     {
        let top = Folder::new("env-words");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        open_to_all(&shared);
        let node = program(&safe.join("e6-test-node"), "binary", 0o755);
        // env would drop this name as a comment, so it mustn't be judged as the program.
        program(&safe.join("#e6-test-node"), "#!/bin/sh\n", 0o755);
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
            // The line ends at its first #, which leaves -S with no text.
            "-S #e6-test-node e6-test-node".to_owned(),
            // A setting can make the program load a file that E6 Code never judged, with or without a `/`.
            "A=b e6-test-node".to_owned(),
            "-S A_1=b e6-test-node".to_owned(),
            "BASH_ENV=x e6-test-node".to_owned(),
            "NODE_OPTIONS=--require=x e6-test-node".to_owned(),
            "-i NODE_OPTIONS=--require=x e6-test-node".to_owned(),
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
            "-S e6-test-node",
            "-Se6-test-node",
            "-i -u HOME e6-test-node",
            "-S e6-test-node #c",
        ];
        let plain: Vec<_> = plain.iter().map(|words| outcome(words)).collect();
        let expected: Vec<_> = plain
            .iter()
            .map(|(words, _)| (words.clone(), Ok(node.clone())))
            .collect();
        assert_eq!(plain, expected);
    }

    /// The kernel would start an interpreter that is itself a script by that script's own first line, which E6 Code
    /// doesn't judge. Through `env`, the program may be a script, as its own first line is judged in turn.
    #[test]
    fn an_interpreter_named_by_full_path_that_is_itself_a_script_blocks() {
        let top = Folder::new("interpreter-script");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        let node = program(&safe.join("e6-test-node"), "#!/bin/sh\n", 0o755);
        let direct = program(
            &bin.join("codex"),
            &format!("#!{}\n", node.display()),
            0o755,
        );
        assert_eq!(
            judged(&top, &[&safe, &bin], &direct),
            Err(Blocked::NoInterpreter)
        );
        let through_env = program(&bin.join("claude"), "#!/usr/bin/env e6-test-node\n", 0o755);
        assert_eq!(
            started(&top, &[&safe, &bin], &through_env),
            Ok(launch(
                &"/bin/sh",
                &"/bin/sh",
                words(&[&node, &through_env]),
                vec![]
            ))
        );
    }

    /// The kernel starts a script that `env` finds by that script's own first line, so each level is judged too, and
    /// starts from judged real paths with the words of every level applied in order.
    #[test]
    fn every_level_of_scripts_that_env_finds_is_judged_down_to_four() {
        let top = Folder::new("levels");
        let [shared, safe, bin] = ["shared", "safe", "bin"].map(|name| top.folder(name));
        let changeable = program(&shared.join("e6-test-node"), "binary", 0o755);
        open_to_all(&shared);
        let node = program(&safe.join("e6-test-node"), "binary", 0o755);
        let list: [&Path; 2] = [&safe, &bin];
        let tool = |line: &str| program(&bin.join("codex"), &format!("#!{line}\n"), 0o755);
        let wrapper =
            |name: &str, line: &str| program(&safe.join(name), &format!("#!{line}\n"), 0o755);

        wrapper(
            "e6-wrap-shared",
            &format!("/usr/bin/env {}", changeable.display()),
        );
        assert_eq!(
            judged(&top, &list, &tool("/usr/bin/env e6-wrap-shared")),
            Err(Blocked::Changeable(Changeable {
                path: shared.clone(),
                why: Why::Everyone
            }))
        );

        let wrap = wrapper("e6-wrap", "/usr/bin/env -u HOME e6-test-node");
        let codex = tool("/usr/bin/env -i e6-wrap");
        assert_eq!(
            started(&top, &list, &codex),
            Ok(launch(
                &node,
                &"e6-test-node",
                words(&[&wrap, &codex]),
                vec![Change::Clear, Change::Remove("HOME".into())]
            ))
        );

        wrapper("e6-loop-a", "/usr/bin/env e6-loop-b");
        wrapper("e6-loop-b", "/usr/bin/env e6-loop-a");
        assert_eq!(
            judged(&top, &list, &tool("/usr/bin/env e6-loop-a")),
            Err(Blocked::NoInterpreter)
        );

        // The tool and three wrappers are four levels of scripts; a fourth wrapper is one too many.
        wrapper("e6-level-1", "/usr/bin/env e6-test-node");
        wrapper("e6-level-2", "/usr/bin/env e6-level-1");
        wrapper("e6-level-3", "/usr/bin/env e6-level-2");
        wrapper("e6-level-4", "/usr/bin/env e6-level-3");
        assert_eq!(
            judged(&top, &list, &tool("/usr/bin/env e6-level-3")),
            Ok(node.clone())
        );
        assert_eq!(
            judged(&top, &list, &tool("/usr/bin/env e6-level-4")),
            Err(Blocked::NoInterpreter)
        );
    }

    /// When the program that `env` starts is `env` itself, by its name or the name of its real file, the second `env`
    /// would read the script's path as its own words and look a program up, unjudged. That blocks at every level, with
    /// no word after it too.
    #[test]
    fn env_whose_program_is_env_blocks_at_every_level() {
        let top = Folder::new("env-env");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        let node = program(&safe.join("e6-test-node"), "binary", 0o755);
        symlink("/usr/bin/env", safe.join("env")).unwrap();
        symlink("/usr/bin/env", safe.join("e6-env")).unwrap();
        program(&safe.join("e6-wrap"), "#!/usr/bin/env env\n", 0o755);
        let outcome = |line: &str| {
            let tool = program(&bin.join("codex"), &format!("#!{line}\n"), 0o755);
            started(&top, &[&safe, &bin], &tool).map(|start| start.path)
        };
        assert_eq!(outcome("/usr/bin/env e6-test-node"), Ok(node));
        for line in [
            "/usr/bin/env env",
            "/usr/bin/env e6-env",
            "/usr/bin/env /usr/bin/env",
            "/usr/bin/env -i env",
            "/usr/bin/env e6-wrap",
        ] {
            assert_eq!((line, outcome(line)), (line, Err(Blocked::NoInterpreter)));
        }
    }

    /// A setting in `env`'s words blocks at every level, not only on the tool's own first line.
    #[test]
    fn a_setting_in_envs_words_blocks_at_a_deeper_level() {
        let top = Folder::new("deep-setting");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        let node = program(&safe.join("e6-test-node"), "binary", 0o755);
        let wrapper =
            |name: &str, line: &str| program(&safe.join(name), &format!("#!{line}\n"), 0o755);
        wrapper("e6-plain", "/usr/bin/env e6-test-node");
        wrapper("e6-set", "/usr/bin/env BASH_ENV=x e6-test-node");
        wrapper("e6-plain-2", "/usr/bin/env e6-plain");
        wrapper("e6-set-2", "/usr/bin/env e6-set");
        let outcome = |line: &str| {
            let tool = program(&bin.join("codex"), &format!("#!{line}\n"), 0o755);
            started(&top, &[&safe, &bin], &tool).map(|start| start.path)
        };
        assert_eq!(outcome("/usr/bin/env e6-plain"), Ok(node.clone()));
        assert_eq!(outcome("/usr/bin/env e6-plain-2"), Ok(node));
        assert_eq!(outcome("/usr/bin/env e6-set"), Err(Blocked::NoInterpreter));
        assert_eq!(
            outcome("/usr/bin/env e6-set-2"),
            Err(Blocked::NoInterpreter)
        );
    }

    /// A word after an interpreter other than `env` blocks at every level, not only on the tool's own first line.
    #[test]
    fn a_word_after_an_interpreter_other_than_env_blocks_at_a_deeper_level() {
        let top = Folder::new("deep-word");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        let wrapper =
            |name: &str, line: &str| program(&safe.join(name), &format!("#!{line}\n"), 0o755);
        wrapper("e6-sh", "/bin/sh");
        wrapper("e6-sh-e", "/bin/sh -e");
        wrapper("e6-sh-2", "/usr/bin/env e6-sh");
        wrapper("e6-sh-e-2", "/usr/bin/env e6-sh-e");
        let outcome = |line: &str| {
            let tool = program(&bin.join("codex"), &format!("#!{line}\n"), 0o755);
            started(&top, &[&safe, &bin], &tool).map(|start| start.path)
        };
        assert_eq!(outcome("/usr/bin/env e6-sh"), Ok(PathBuf::from("/bin/sh")));
        assert_eq!(
            outcome("/usr/bin/env e6-sh-2"),
            Ok(PathBuf::from("/bin/sh"))
        );
        assert_eq!(outcome("/usr/bin/env e6-sh-e"), Err(Blocked::NoInterpreter));
        assert_eq!(
            outcome("/usr/bin/env e6-sh-e-2"),
            Err(Blocked::NoInterpreter)
        );
    }

    /// An interpreter other than `env` could read any word of the first line as a program or file to find, unjudged:
    /// an attached option such as `-Sname` too, as a copy of `env` under another name reads it. So any word blocks.
    #[test]
    fn any_word_after_an_interpreter_other_than_env_blocks() {
        let top = Folder::new("interpreter-words");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        program(&safe.join("e6-test-node"), "binary", 0o755);
        let copy = safe.join("e6-test-copy");
        std::fs::copy("/usr/bin/env", &copy).unwrap();
        let copied = format!("{} -Se6-test-node", copy.display());
        let outcome = |line: &str| {
            let tool = program(&bin.join("codex"), &format!("#!{line}\n"), 0o755);
            (line.to_owned(), judged(&top, &[&safe, &bin], &tool).is_ok())
        };
        let lines = [
            ("/bin/sh", true),
            ("/usr/bin/env e6-test-node", true),
            ("/bin/bash -e", false),
            ("/bin/bash --rcfile", false),
            ("/bin/bash --rcfile e6-test-node", false),
            ("/bin/sh -e -x", false),
            (copied.as_str(), false),
            ("/bin/sh e6-test-node", false),
            ("/usr/bin/nice e6-test-node", false),
            ("/bin/sh -e e6-test-node", false),
            ("/bin/sh -c/tmp/x", false),
            ("/bin/sh -A=b", false),
        ];
        let got: Vec<_> = lines.iter().map(|(line, _)| outcome(line)).collect();
        let expected: Vec<_> = lines
            .iter()
            .map(|(line, starts)| ((*line).to_owned(), *starts))
            .collect();
        assert_eq!(got, expected);
    }

    /// The program that `env` starts could read any word after it as a program or file to find, unjudged, so any word
    /// after it blocks, at every level. That holds when the program is `env` itself.
    #[test]
    fn any_word_after_the_program_that_env_starts_blocks() {
        let top = Folder::new("env-program-words");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        program(&safe.join("e6-test-node"), "binary", 0o755);
        program(
            &safe.join("e6-wrap"),
            "#!/usr/bin/env e6-test-node X\n",
            0o755,
        );
        let outcome = |line: &str| {
            let tool = program(&bin.join("codex"), &format!("#!{line}\n"), 0o755);
            (line.to_owned(), judged(&top, &[&safe, &bin], &tool).is_ok())
        };
        let lines = [
            ("/usr/bin/env e6-test-node", true),
            ("/usr/bin/env -S e6-test-node --flag", false),
            ("/usr/bin/env -S \"e6-test-node --flag\"", false),
            ("/usr/bin/env e6-test-node --flag", false),
            ("/usr/bin/env e6-test-node -e", false),
            ("/usr/bin/env /usr/bin/env -Se6-test-node", false),
            ("/usr/bin/env e6-test-node X", false),
            ("/usr/bin/env -S e6-test-node run", false),
            ("/usr/bin/env -S e6-test-node run --script", false),
            ("/usr/bin/env e6-test-node --x=/tmp", false),
            ("/usr/bin/env e6-wrap", false),
        ];
        let got: Vec<_> = lines.iter().map(|(line, _)| outcome(line)).collect();
        let expected: Vec<_> = lines
            .iter()
            .map(|(line, starts)| ((*line).to_owned(), *starts))
            .collect();
        assert_eq!(got, expected);
    }

    /// The kernel reads the first line of a file that this user may run but not read, and would start what it names
    /// unjudged. As anything that can't be read, it counts as changeable with the reason "can't tell".
    #[test]
    fn a_program_whose_first_line_cant_be_read_blocks() {
        let top = Folder::new("unreadable");
        let [shared, bin] = ["shared", "bin"].map(|name| top.folder(name));
        let node = program(&shared.join("e6-test-node"), "binary", 0o755);
        open_to_all(&shared);
        let tool = program(
            &bin.join("codex"),
            &format!("#!/usr/bin/env {}\n", node.display()),
            0o311,
        );
        assert_eq!(
            judged(&top, &[&bin], &tool),
            Err(Blocked::Changeable(Changeable {
                path: tool.clone(),
                why: Why::CantTell
            }))
        );
    }

    #[test]
    fn a_script_naming_an_interpreter_others_can_change_by_full_path_may_not_start() {
        let top = Folder::new("interpreter");
        let [shared, bin] = ["shared", "bin"].map(|name| top.folder(name));
        let interpreter = program(&shared.join("node"), "#!/bin/sh\n", 0o755);
        open_to_all(&shared);
        let text = format!("#!{}\n", interpreter.display());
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

    /// A reader that can't follow `folder` and reads everything else as `Below` does.
    struct NoFolder<'a> {
        below: &'a Below,
        folder: &'a Path,
    }

    impl Reader for NoFolder<'_> {
        fn facts(&self, path: &Path) -> io::Result<Facts> {
            self.below.facts(path)
        }
        fn real(&self, path: &Path) -> io::Result<PathBuf> {
            if path == self.folder {
                return Err(io::Error::other("can't follow"));
            }
            self.below.real(path)
        }
    }

    /// When E6 Code can't tell whether a program's last part is a link, it judges the folder that holds it as it would
    /// for a link, and a folder it can't follow counts as changeable.
    #[test]
    fn a_program_whose_folder_cant_be_followed_is_blocked_as_cant_tell() {
        let top = Folder::new("no-folder");
        let [safe, bin] = ["safe", "bin"].map(|name| top.folder(name));
        let codex = program(&safe.join("codex"), "binary", 0o755);
        symlink(&codex, bin.join("codex")).unwrap();
        let below = Below::new(top.path());
        let reader = NoFolder {
            below: &below,
            folder: &bin,
        };
        let users = Users::this_mac();
        // SAFETY: getuid can't fail.
        let user = unsafe { libc::getuid() };
        let judge = Judge {
            user,
            accounts: &users,
            reader: &reader,
        };
        let cleaned = searched(&[&safe], &below).cleaned(&judge);
        assert_eq!(
            may_start(
                &Program::at(&bin.join("codex")),
                &cleaned,
                &Skipped::default(),
                &judge
            )
            .map(|judged| judged.start),
            Err(Blocked::Changeable(Changeable {
                path: bin.clone(),
                why: Why::CantTell,
            }))
        );
    }

    /// A reader for which the link at `link` leads to `first`, and `first`, read again, leads to `then`: a link swapped
    /// between the two reads.
    struct Swapped<'a> {
        below: &'a Below,
        link: &'a Path,
        first: &'a Path,
        then: &'a Path,
    }

    impl Reader for Swapped<'_> {
        fn facts(&self, path: &Path) -> io::Result<Facts> {
            self.below.facts(path)
        }
        fn real(&self, path: &Path) -> io::Result<PathBuf> {
            if path == self.link {
                return Ok(self.first.to_owned());
            }
            if path == self.first {
                return Ok(self.then.to_owned());
            }
            self.below.real(path)
        }
    }

    /// The judgement follows the program's links once more than the first read did. When that second read leads
    /// somewhere else, such as into a skipped repository, E6 Code can't tell what would start, and starts nothing.
    #[test]
    fn a_program_whose_links_lead_elsewhere_when_judged_is_blocked_as_cant_tell() {
        let top = Folder::new("swapped");
        let [safe, bin, repository] = ["safe", "bin", "repository"].map(|name| top.folder(name));
        let first = program(&safe.join("codex"), "binary", 0o755);
        let then = program(&repository.join("codex"), "binary", 0o755);
        let link = bin.join("codex");
        let below = Below::new(top.path());
        let reader = Swapped {
            below: &below,
            link: &link,
            first: &first,
            then: &then,
        };
        let users = Users::this_mac();
        // SAFETY: getuid can't fail.
        let user = unsafe { libc::getuid() };
        let judge = Judge {
            user,
            accounts: &users,
            reader: &reader,
        };
        let skipped = Skipped::new(std::slice::from_ref(&repository), &reader);
        let cleaned = searched(&[&bin], &below).cleaned(&judge);
        assert_eq!(
            may_start(&Program::at(&link), &cleaned, &skipped, &judge).map(|judged| judged.start),
            Err(Blocked::Changeable(Changeable {
                path: first.clone(),
                why: Why::CantTell,
            }))
        );
    }
}
