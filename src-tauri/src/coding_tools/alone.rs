//! E6 Code's own folders and files for the user alone: the `sign-in` folder and the files in it, and the empty folder
//! that a look starts in (decision 0011).

use std::fs::{File, Metadata};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Checks that `path` is a folder, not a link, that the user owns and that no one else may read, write or enter.
pub fn folder(path: &Path) -> io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.is_dir() || !users_alone(&meta) {
        return Err(refused("the folder isn't the user's alone"));
    }
    Ok(())
}

/// Checks that the open `file` is the user's and that no one else may read, write or run it.
pub fn file(file: &File) -> io::Result<()> {
    if !users_alone(&file.metadata()?) {
        return Err(refused("the file isn't the user's alone"));
    }
    Ok(())
}

fn users_alone(meta: &Metadata) -> bool {
    // SAFETY: getuid can't fail.
    let user = unsafe { libc::getuid() };
    meta.uid() == user && meta.mode() & 0o077 == 0
}

fn refused(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, what)
}

#[cfg(test)]
mod tests {
    use super::{file, folder};
    use crate::coding_tools::testing::Folder;
    use std::io::ErrorKind;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    use std::path::Path;
    use std::process::Command;

    fn add_entry(path: &Path, entry: &str) {
        let status = Command::new("/bin/chmod")
            .args(["+a", entry])
            .arg(path)
            .status()
            .unwrap();
        assert!(status.success(), "chmod +a {entry} failed");
    }

    #[test]
    fn a_file_of_the_users_alone_passes_and_one_with_an_access_list_entry_is_refused() {
        let top = Folder::new("alone-file");
        let path = top.path().join("file");
        let open = || {
            std::fs::OpenOptions::new()
                .read(true)
                .mode(0o700)
                .open(&path)
        };
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o700)
            .open(&path)
            .unwrap();
        file(&open().unwrap()).unwrap();
        add_entry(&path, "everyone allow read");
        let err = file(&open().unwrap()).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::PermissionDenied, "{err}");
    }

    #[test]
    fn a_folder_with_an_access_list_entry_is_refused_even_one_only_for_what_is_made_inside() {
        for entry in [
            "everyone allow list",
            "everyone allow read,file_inherit,only_inherit",
        ] {
            let top = Folder::new("alone-folder");
            let made = top.folder("folder");
            std::fs::set_permissions(&made, std::fs::Permissions::from_mode(0o700)).unwrap();
            folder(&made).unwrap();
            add_entry(&made, entry);
            let err = folder(&made).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::PermissionDenied, "{entry}: {err}");
        }
    }
}
