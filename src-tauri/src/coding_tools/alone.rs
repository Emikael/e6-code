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
