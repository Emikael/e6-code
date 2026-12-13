//! The facts that `changeable` judges, read from this Mac: a file's owner, group, permission bits and access list
//! (acl(3)), and who belongs to a group (membership(3)).

use std::ffi::{c_char, c_int, c_void};
use std::io;
use std::path::{Path, PathBuf};

use super::changeable::{Accounts, Facts, Reader};

/// Reads files and folders on this Mac.
pub struct Files;

impl Reader for Files {
    fn facts(&self, path: &Path) -> io::Result<Facts> {
        let _ = path;
        todo!()
    }

    fn real(&self, path: &Path) -> io::Result<PathBuf> {
        let _ = path;
        todo!()
    }
}

/// The accounts on this Mac, read once.
pub struct Users {
    accounts: Vec<u32>,
}

impl Users {
    /// Lists the accounts on this Mac.
    pub fn read() -> Users {
        todo!()
    }
}

impl Accounts for Users {
    fn has_other_member(&self, group: u32, user: u32) -> Option<bool> {
        let _ = (group, user, &self.accounts);
        todo!()
    }
}

// acl(3) and membership(3), from <sys/acl.h> and <membership.h>; the libc crate has neither.
#[allow(dead_code)]
const ACL_TYPE_EXTENDED: c_int = 0x0000_0100;

#[allow(dead_code)]
unsafe extern "C" {
    fn acl_get_file(path: *const c_char, kind: c_int) -> *mut c_void;
    fn acl_to_text(acl: *mut c_void, length: *mut isize) -> *mut c_char;
    fn acl_free(object: *mut c_void) -> c_int;
    fn mbr_uid_to_uuid(uid: libc::uid_t, uuid: *mut u8) -> c_int;
    fn mbr_gid_to_uuid(gid: libc::gid_t, uuid: *mut u8) -> c_int;
    fn mbr_check_membership(user: *const u8, group: *const u8, member: *mut c_int) -> c_int;
}

#[cfg(test)]
mod tests {
    use super::{Files, Users};
    use crate::coding_tools::changeable::{Accounts, Acl, Reader, Why, why};
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// A new folder under the temporary folder, removed when dropped.
    struct Folder(PathBuf);

    impl Folder {
        fn new(label: &str) -> Folder {
            let path = std::env::temp_dir().join(format!(
                "e6-code-test-mac-{label}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir(&path).unwrap();
            Folder(std::fs::canonicalize(path).unwrap())
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn user() -> u32 {
        // SAFETY: getuid can't fail.
        unsafe { libc::getuid() }
    }

    fn add_entry(path: &Path, entry: &str) {
        let status = Command::new("/bin/chmod")
            .args(["+a", entry])
            .arg(path)
            .status()
            .unwrap();
        assert!(status.success(), "chmod +a {entry} failed");
    }

    fn made(folder: &Folder, name: &str) -> PathBuf {
        let path = folder.0.join(name);
        std::fs::write(&path, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn a_plain_file_of_the_user_has_no_access_list_and_is_safe() {
        let folder = Folder::new("plain");
        let path = made(&folder, "tool");
        let facts = Files.facts(&path).unwrap();
        assert_eq!(facts.owner, user());
        assert_eq!(facts.mode & 0o777, 0o755);
        assert_eq!(facts.acl, Acl::None);
        assert_eq!(why(&facts, user(), &Users::read()), None);
    }

    #[test]
    fn an_entry_letting_everyone_write_makes_a_file_changeable_and_a_deny_entry_doesnt() {
        let folder = Folder::new("acl");
        let open = made(&folder, "open");
        add_entry(&open, "everyone allow write");
        let facts = Files.facts(&open).unwrap();
        assert!(matches!(facts.acl, Acl::Text(_)), "{facts:?}");
        assert_eq!(why(&facts, user(), &Users::read()), Some(Why::AccessList));

        let closed = made(&folder, "closed");
        add_entry(&closed, "everyone deny delete");
        let facts = Files.facts(&closed).unwrap();
        assert!(matches!(facts.acl, Acl::Text(_)), "{facts:?}");
        assert_eq!(why(&facts, user(), &Users::read()), None);
    }

    #[test]
    fn a_missing_file_has_no_facts() {
        let folder = Folder::new("missing");
        assert!(Files.facts(&folder.0.join("nothing")).is_err());
        assert!(Files.real(&folder.0.join("nothing")).is_err());
    }

    #[test]
    fn real_follows_every_link() {
        let folder = Folder::new("links");
        let target = made(&folder, "tool");
        std::fs::create_dir(folder.0.join("bin")).unwrap();
        symlink(&target, folder.0.join("bin").join("tool")).unwrap();
        symlink(folder.0.join("bin"), folder.0.join("linked-bin")).unwrap();
        assert_eq!(
            Files.real(&folder.0.join("linked-bin").join("tool")).unwrap(),
            target
        );
    }

    /// Group memberships differ from Mac to Mac, so only what holds on every Mac is checked.
    #[test]
    fn every_mac_has_other_accounts_in_everyone_and_none_in_a_group_that_doesnt_exist() {
        let users = Users::read();
        // macOS's group `everyone`, gid 12, holds every account, and macOS always has accounts of its own.
        assert_eq!(users.has_other_member(12, user()), Some(true));
        assert_eq!(users.has_other_member(3_999_999_999, user()), Some(false));
    }
}
