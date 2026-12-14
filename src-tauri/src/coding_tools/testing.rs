//! What the tests of this module share: temporary folders, and a reader that judges only from a test's own folder down.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use super::changeable::{Acl, Facts, Reader};
use super::mac::Files;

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
