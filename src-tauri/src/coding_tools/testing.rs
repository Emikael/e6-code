//! What the tests of this module share: temporary folders, a reader that judges only from a test's own folder down,
//! and a stand-in Mac.

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::OsString;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::actions::SignInFiles;
use super::changeable::{Acl, Facts, Judge, Reader};
use super::look::Setup;
use super::mac::{Files, Users};
use super::service::Mac;
use super::start::Basics;

/// A new folder under the temporary folder, after links are followed, removed when dropped.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new(label: &str) -> Folder {
        let path =
            std::env::temp_dir().join(format!("e6-code-test-tools-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).unwrap();
        Folder(std::fs::canonicalize(path).unwrap())
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Makes the folder `name` inside, with the folders above it.
    pub fn folder(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::create_dir_all(&path).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Reads this Mac's files, but takes the folders above `top` as root's and safe. The temporary folder lies under
/// `/private/tmp` or `/private/var/folders`, which the tests don't control.
pub struct Below {
    top: PathBuf,
    pretended: HashMap<PathBuf, Facts>,
}

impl Below {
    pub fn new(top: &Path) -> Below {
        Below {
            top: top.to_owned(),
            pretended: HashMap::new(),
        }
    }

    /// From now on, reads `facts` for the file or folder at `path`, for an owner, group or access list that a test
    /// can't give a real file.
    pub fn pretend(&mut self, path: &Path, facts: Facts) {
        self.pretended.insert(path.to_owned(), facts);
    }
}

/// A compiled stand-in at `path` that prints the name it was started by, then each of its variables, one a line. A
/// script can't stand in: the kernel gives a script's interpreter the script's path, not its name.
pub fn name_printer(path: &Path) -> PathBuf {
    compiled(
        path,
        "#include <stdio.h>\nextern char **environ;\nint main(int count, char **words) {\n\
         printf(\"%s\\n\", words[0]);\n\
         for (char **each = environ; *each; each++) printf(\"%s\\n\", *each);\nreturn 0;\n}\n",
    )
}

/// A compiled interpreter at `path` that runs its words in /bin/sh, so that a script whose first line names it runs.
/// A copy of /bin/sh can't stand in: macOS ends a copy of a system program.
pub fn shell_runner(path: &Path) -> PathBuf {
    compiled(
        path,
        "#include <unistd.h>\nint main(int count, char **words) {\n\
         words[0] = \"sh\";\nexecv(\"/bin/sh\", words);\nreturn 127;\n}\n",
    )
}

/// A compiled stand-in at `path` that adds a line to `record` with the name it was started by and each of its words
/// but the last, then ends with 1.
pub fn word_recorder(path: &Path, record: &Path) -> PathBuf {
    let record = record
        .to_str()
        .unwrap()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    compiled(
        path,
        &format!(
            "#include <stdio.h>\nint main(int count, char **words) {{\n\
             FILE *out = fopen(\"{record}\", \"a\");\nif (!out) return 2;\n\
             for (int each = 0; each < count - 1; each++) fprintf(out, each ? \" %s\" : \"%s\", words[each]);\n\
             fprintf(out, \"\\n\");\nfclose(out);\nreturn 1;\n}}\n"
        ),
    )
}

/// The C program `text` built at `path`.
fn compiled(path: &Path, text: &str) -> PathBuf {
    let source = path.with_extension("c");
    std::fs::write(&source, text).unwrap();
    let built = std::process::Command::new("/usr/bin/cc")
        .arg(&source)
        .arg("-o")
        .arg(path)
        .status()
        .unwrap();
    assert!(built.success());
    path.to_owned()
}

impl Reader for Below {
    fn facts(&self, path: &Path) -> io::Result<Facts> {
        if let Some(facts) = self.pretended.get(path) {
            return Ok(facts.clone());
        }
        if self.top.starts_with(path) && self.top != path {
            return Ok(Facts {
                owner: 0,
                group: 0,
                mode: 0o755,
                acl: Acl::None,
            });
        }
        Files.facts(path)
    }

    fn real(&self, path: &Path) -> io::Result<PathBuf> {
        Files.real(path)
    }
}

/// A reader that runs something, such as a whole look, before its first answer.
pub struct Racing<'a> {
    reader: &'a dyn Reader,
    first: Cell<Option<Box<dyn FnOnce() + 'a>>>,
}

impl<'a> Racing<'a> {
    pub fn new(reader: &'a dyn Reader, first: Option<Box<dyn FnOnce() + 'a>>) -> Racing<'a> {
        Racing {
            reader,
            first: Cell::new(first),
        }
    }

    fn first(&self) {
        if let Some(first) = self.first.take() {
            first();
        }
    }
}

impl Reader for Racing<'_> {
    fn facts(&self, path: &Path) -> io::Result<Facts> {
        self.first();
        self.reader.facts(path)
    }
    fn real(&self, path: &Path) -> io::Result<PathBuf> {
        self.first();
        self.reader.real(path)
    }
}

/// Something a test runs inside the next judgement before a start, with the stand-in Mac's setup.
pub type DuringJudge = Box<dyn FnOnce(&Setup) + Send>;

/// What a stand-in Mac was asked to open.
#[derive(Debug, PartialEq, Eq)]
pub enum Opened {
    Page(String),
    Terminal(PathBuf),
}

/// A stand-in Mac: a login shell that lists one folder of stand-in tools, and what it was asked to open. The bench owns
/// its folder, and the Macs it gives hold only paths in it, so the folder goes when the test drops the bench, even when
/// an app keeps a Mac.
pub struct Bench {
    top: Folder,
    bin: PathBuf,
    opened: Arc<Mutex<Vec<Opened>>>,
    /// How often a look was asked for.
    pub looks: Arc<Mutex<usize>>,
    /// Each look and each judgement before a start waits while a test holds this.
    pub held: Arc<Mutex<()>>,
    /// While set, a look is asked for but gets no setup, as when the real Mac can't make its empty folder.
    pub gives_no_setup: Arc<Mutex<bool>>,
    /// The skipped folders as they are now, such as a repository added after a look.
    pub skipped: Arc<Mutex<Vec<PathBuf>>>,
    /// Runs once, at the first read of the next judgement before a start, while that judgement holds `held`.
    pub during_judge: Arc<Mutex<Option<DuringJudge>>>,
}

impl Bench {
    pub fn new(label: &str) -> Bench {
        let top = Folder::new(label);
        let bin = top.folder("bin");
        for made in ["home", "tmp", "empty"] {
            top.folder(made);
        }
        script(
            &top.path().join("shell"),
            &format!("PATH='{}'; export PATH\n/bin/sh -c \"$4\"", bin.display()),
        );
        Bench {
            top,
            bin,
            opened: Arc::default(),
            looks: Arc::default(),
            held: Arc::default(),
            gives_no_setup: Arc::default(),
            skipped: Arc::default(),
            during_judge: Arc::default(),
        }
    }

    pub fn bin(&self) -> &Path {
        &self.bin
    }

    /// A stand-in for Claude Code or Codex whose check ends with `check`.
    pub fn tool(&self, name: &str, check: i32) -> PathBuf {
        self.tool_in(&self.bin, name, check)
    }

    /// As `tool`, in `folder`.
    pub fn tool_in(&self, folder: &Path, name: &str, check: i32) -> PathBuf {
        let path = folder.join(name);
        script(
            &path,
            &format!("case \"$1\" in --version) echo '1.2.3';; *) exit {check};; esac"),
        );
        path
    }

    /// A new folder that the login shell lists before the stand-in tools' folder from the next look on.
    pub fn first_on_path(&self, name: &str) -> PathBuf {
        let folder = self.top.folder(name);
        script(
            &self.top.path().join("shell"),
            &format!(
                "PATH='{}:{}'; export PATH\n/bin/sh -c \"$4\"",
                folder.display(),
                self.bin.display()
            ),
        );
        folder
    }

    pub fn sign_in_folder(&self) -> PathBuf {
        self.top.path().join("sign-in")
    }

    pub fn files(&self) -> SignInFiles {
        SignInFiles::new(self.sign_in_folder())
    }

    pub fn mac(&self) -> Box<dyn Mac> {
        Box::new(Fake {
            top: self.top.path().to_owned(),
            bin: self.bin.clone(),
            opened: Arc::clone(&self.opened),
            looks: Arc::clone(&self.looks),
            held: Arc::clone(&self.held),
            gives_no_setup: Arc::clone(&self.gives_no_setup),
            skipped: Arc::clone(&self.skipped),
            during_judge: Arc::clone(&self.during_judge),
        })
    }

    /// What it was asked to open since the last call.
    pub fn opened(&self) -> Vec<Opened> {
        std::mem::take(&mut *self.opened.lock().unwrap())
    }
}

struct Fake {
    top: PathBuf,
    bin: PathBuf,
    opened: Arc<Mutex<Vec<Opened>>>,
    looks: Arc<Mutex<usize>>,
    held: Arc<Mutex<()>>,
    gives_no_setup: Arc<Mutex<bool>>,
    skipped: Arc<Mutex<Vec<PathBuf>>>,
    during_judge: Arc<Mutex<Option<DuringJudge>>>,
}

impl Fake {
    fn with<T>(&self, using: impl FnOnce(&Setup) -> T) -> T {
        let shell = self.top.join("shell");
        let users = Users::this_mac();
        let reader = Below::new(&self.top);
        let basics = Basics {
            home: self.top.join("home"),
            user: "e6-test".into(),
            tmpdir: self.top.join("tmp"),
            lang: "en_US.UTF-8".into(),
            shell: "/bin/zsh".into(),
        };
        let empty = self.top.join("empty");
        let fallback = OsString::from(&self.bin);
        let skipped = self.skipped.lock().unwrap().clone();
        using(&Setup {
            shell: &shell,
            fallback: &fallback,
            skipped: &skipped,
            // SAFETY: getuid can't fail.
            user: unsafe { libc::getuid() },
            accounts: &users,
            reader: &reader,
            basics: &basics,
            folder: &empty,
            shell_limit: Duration::from_secs(5),
            tool_limit: Duration::from_secs(10),
        })
    }
}

impl Mac for Fake {
    fn look(&self, using: &mut dyn FnMut(&Setup)) {
        *self.looks.lock().unwrap() += 1;
        let _held = self.held.lock().unwrap();
        if *self.gives_no_setup.lock().unwrap() {
            return;
        }
        self.with(|setup| using(setup));
    }

    fn judge(&self, using: &mut dyn FnMut(&Judge, &[PathBuf])) {
        let _held = self.held.lock().unwrap();
        let during = self.during_judge.lock().unwrap().take();
        self.with(|setup| {
            let first =
                during.map(|during| -> Box<dyn FnOnce() + '_> { Box::new(move || during(setup)) });
            let reader = Racing::new(setup.reader, first);
            using(
                &Judge {
                    user: setup.user,
                    accounts: setup.accounts,
                    reader: &reader,
                },
                setup.skipped,
            )
        });
    }

    fn open_page(&self, url: &str) {
        self.opened
            .lock()
            .unwrap()
            .push(Opened::Page(url.to_owned()));
    }

    fn open_in_terminal(&self, file: &Path) {
        self.opened
            .lock()
            .unwrap()
            .push(Opened::Terminal(file.to_owned()));
    }
}

/// Only one test at a time changes this process's input.
static INPUT: Mutex<()> = Mutex::new(());

/// A pipe on this process's input until it is dropped, when the input before it comes back. The pipe's ends and the
/// copy of the input before close when a program starts, so that what the tests running meanwhile start doesn't keep
/// them: only the input itself, a copy of the pipe's reading end, is passed on.
pub struct PipeOnInput {
    _lock: MutexGuard<'static, ()>,
    before: libc::c_int,
    ends: [libc::c_int; 2],
}

impl PipeOnInput {
    pub fn new() -> PipeOnInput {
        let lock = INPUT.lock().unwrap_or_else(PoisonError::into_inner);
        let mut ends = [0; 2];
        // SAFETY: pipe writes two descriptors into `ends`; fcntl and dup2 only copy descriptors or set their flags.
        unsafe {
            assert_eq!(libc::pipe(ends.as_mut_ptr()), 0);
            for end in ends {
                assert_eq!(libc::fcntl(end, libc::F_SETFD, libc::FD_CLOEXEC), 0);
            }
            let before = libc::fcntl(0, libc::F_DUPFD_CLOEXEC, 0);
            assert!(before >= 0);
            // The copy on 0 doesn't close when a program starts: dup2 clears the flag.
            assert_eq!(libc::dup2(ends[0], 0), 0);
            PipeOnInput {
                _lock: lock,
                before,
                ends,
            }
        }
    }
}

impl Drop for PipeOnInput {
    fn drop(&mut self) {
        // SAFETY: the descriptors are this value's own.
        unsafe {
            libc::dup2(self.before, 0);
            libc::close(self.before);
            libc::close(self.ends[0]);
            libc::close(self.ends[1]);
        }
    }
}

/// Writes a shell script that anyone may run.
pub fn script(path: &Path, body: &str) {
    std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Makes a FIFO at `path` that anyone may run, as a program would be: opening it to read waits for a writer.
pub fn fifo(path: &Path) {
    use std::os::unix::ffi::OsStrExt;
    let text = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: `text` is a NUL-ended path.
    assert_eq!(unsafe { libc::mkfifo(text.as_ptr(), 0o755) }, 0);
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Lets a read of the FIFO at `path` that waits for a writer end: opens it to write, when a reader waits, and closes
/// it, so the reader reads the end of the file.
pub fn free_fifo(path: &Path) {
    use std::os::unix::fs::OpenOptionsExt;
    drop(
        std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path),
    );
}
