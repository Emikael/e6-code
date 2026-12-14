//! Helpers shared by the integration tests.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A new, empty folder under the system's temporary folder, removed when dropped. Tests keep their data here and
/// never in the app's real data folders.
pub struct TempFolder(PathBuf);

impl TempFolder {
    pub fn new(label: &str) -> TempFolder {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "e6-code-test-{label}-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path)
            .unwrap_or_else(|err| panic!("cannot create {}: {err}", path.display()));
        TempFolder(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Every file under `folder`, by path relative to it, with its bytes. Folders are listed with no bytes, and links with
/// the path they hold, not followed.
pub fn snapshot(folder: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    use std::os::unix::ffi::OsStrExt;

    let mut found = BTreeMap::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("cannot list a test folder") {
            let path = entry.expect("cannot list a test folder").path();
            let relative = path.strip_prefix(folder).unwrap().to_path_buf();
            if path.is_symlink() {
                let target = std::fs::read_link(&path).unwrap();
                found.insert(relative, Some(target.as_os_str().as_bytes().to_vec()));
            } else if path.is_dir() {
                found.insert(relative, None);
                pending.push(path);
            } else {
                found.insert(relative, Some(std::fs::read(&path).unwrap()));
            }
        }
    }
    found
}
