//! E6 Code's own folders and files for the user alone: the `sign-in` folder and the files in it, and the empty folder
//! that a look starts in (decision 0011).

use std::ffi::{CString, c_char, c_int, c_void};
use std::fs::{File, Metadata};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Checks that `path` is a folder, not a link, that the user owns, that no one else may read, write or enter, and that
/// has no access list entry at all: an entry only for what is made inside still passes to the files made there.
pub fn folder(path: &Path) -> io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.is_dir() || !users_alone(&meta) {
        return Err(refused("the folder isn't the user's alone"));
    }
    let c_path = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| refused("the folder's name has a zero byte"))?;
    // SAFETY: `c_path` is a valid C string that lives until the call returns.
    if has_entries(unsafe { acl_get_link_np(c_path.as_ptr(), ACL_TYPE_EXTENDED) })? {
        return Err(refused("the folder has an access list"));
    }
    Ok(())
}

/// Checks that the open `file` is the user's, that no one else may read, write or run it, and that it has no access
/// list entry.
pub fn file(file: &File) -> io::Result<()> {
    if !users_alone(&file.metadata()?) {
        return Err(refused("the file isn't the user's alone"));
    }
    // SAFETY: the descriptor is open for as long as `file` is borrowed.
    if has_entries(unsafe { acl_get_fd_np(file.as_raw_fd(), ACL_TYPE_EXTENDED) })? {
        return Err(refused("the file has an access list"));
    }
    Ok(())
}

/// Whether the access list that `acl_get_link_np` or `acl_get_fd_np` just gave has an entry, and frees it. A null list
/// with ENOENT is a file with no access list.
fn has_entries(acl: *mut c_void) -> io::Result<bool> {
    if acl.is_null() {
        let err = io::Error::last_os_error();
        return match err.raw_os_error() {
            Some(libc::ENOENT) => Ok(false),
            _ => Err(err),
        };
    }
    let mut entry: *mut c_void = std::ptr::null_mut();
    // SAFETY: `acl` came from the call above and is freed once, below; `entry` is only written.
    let first = unsafe { acl_get_entry(acl, ACL_FIRST_ENTRY, &mut entry) };
    // An empty list gives EINVAL.
    let read = match first {
        0 => Ok(true),
        _ => match io::Error::last_os_error() {
            err if err.raw_os_error() == Some(libc::EINVAL) => Ok(false),
            err => Err(err),
        },
    };
    // SAFETY: as above.
    unsafe { acl_free(acl) };
    read
}

// acl(3), from <sys/acl.h>; the libc crate doesn't have it.
const ACL_TYPE_EXTENDED: c_int = 0x0000_0100;
const ACL_FIRST_ENTRY: c_int = 0;

unsafe extern "C" {
    fn acl_get_link_np(path: *const c_char, kind: c_int) -> *mut c_void;
    fn acl_get_fd_np(fd: c_int, kind: c_int) -> *mut c_void;
    fn acl_get_entry(acl: *mut c_void, entry_id: c_int, entry: *mut *mut c_void) -> c_int;
    fn acl_free(object: *mut c_void) -> c_int;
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
    fn a_file_that_others_may_read_is_refused() {
        let top = Folder::new("alone-file-mode");
        let path = top.path().join("file");
        let made = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o700)
            .open(&path)
            .unwrap();
        made.set_permissions(std::fs::Permissions::from_mode(0o744))
            .unwrap();
        let err = file(&made).unwrap_err();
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
