//! The facts that `changeable` judges, read from this Mac: a file's owner, group, permission bits and access list
//! (acl(3)), and who belongs to a group (membership(3)).

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::changeable::{Accounts, Acl, Facts, Reader};

/// Reads files and folders on this Mac.
pub struct Files;

impl Reader for Files {
    fn facts(&self, path: &Path) -> io::Result<Facts> {
        let metadata = std::fs::metadata(path)?;
        Ok(Facts {
            owner: metadata.uid(),
            group: metadata.gid(),
            mode: metadata.mode(),
            acl: access_list(path),
        })
    }

    fn real(&self, path: &Path) -> io::Result<PathBuf> {
        std::fs::canonicalize(path)
    }
}

/// Who belongs to which group, as a directory of accounts answers it. Tests stand in for this Mac's.
pub trait Directory {
    /// Every account's id, or none when the accounts can't all be listed.
    fn accounts(&self) -> Option<Vec<u32>>;
    /// Whether `account` belongs to `group`, or none when that can't be told. macOS's answer counts the account's main
    /// group and groups inside groups, which the group's own list of members leaves out.
    fn is_member(&self, account: u32, group: u32) -> Option<bool>;
}

/// The accounts and groups of this Mac: getpwent(3) and membership(3).
pub struct ThisMac;

impl Directory for ThisMac {
    fn accounts(&self) -> Option<Vec<u32>> {
        // getpwent(3) keeps its place in the list in the process, so one reader at a time.
        static LISTING: Mutex<()> = Mutex::new(());
        let _listing = LISTING.lock().unwrap_or_else(PoisonError::into_inner);
        let mut accounts = Vec::new();
        // getpwent gives null both at the end of the list and when it fails; only a failure sets errno.
        let failed;
        // SAFETY: the calls run one at a time (above), and each entry is read before the next call replaces it.
        // __error gives this thread's errno.
        unsafe {
            libc::setpwent();
            loop {
                *libc::__error() = 0;
                let entry = libc::getpwent();
                if entry.is_null() {
                    failed = *libc::__error() != 0;
                    break;
                }
                accounts.push((*entry).pw_uid);
            }
            libc::endpwent();
        }
        accounts.sort_unstable();
        accounts.dedup();
        (!failed).then_some(accounts)
    }

    fn is_member(&self, account: u32, group: u32) -> Option<bool> {
        let mut group_id = [0u8; 16];
        let mut account_id = [0u8; 16];
        let mut member: c_int = 0;
        // SAFETY: the first two calls each write 16 bytes, the size of a uuid_t, to `group_id` and `account_id`; the
        // third reads both 16-byte ids and writes one int to `member`.
        let asked = unsafe {
            mbr_gid_to_uuid(group, group_id.as_mut_ptr()) == 0
                && mbr_uid_to_uuid(account, account_id.as_mut_ptr()) == 0
                && mbr_check_membership(account_id.as_ptr(), group_id.as_ptr(), &mut member) == 0
        };
        asked.then_some(member != 0)
    }
}

/// The accounts of a directory, listed again each time a group is judged, and who of them belongs to it.
pub struct Users<D = ThisMac> {
    directory: D,
}

impl Users {
    /// The accounts of this Mac.
    pub fn this_mac() -> Users {
        Users::of(ThisMac)
    }
}

impl<D: Directory> Users<D> {
    pub fn of(directory: D) -> Users<D> {
        Users { directory }
    }
}

impl<D: Directory> Accounts for Users<D> {
    /// Lists the accounts, then asks the directory about each one, so a member that the group's own list leaves out,
    /// such as an account whose main group it is, counts too. A list that can't be read, or that leaves out the user's
    /// own account, can't tell.
    fn has_other_member(&self, group: u32, user: u32) -> Option<bool> {
        let accounts = self.directory.accounts()?;
        if !accounts.contains(&user) {
            return None;
        }
        let mut cant_tell = false;
        for account in accounts {
            if account == user || account == 0 {
                continue;
            }
            match self.directory.is_member(account, group) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => cant_tell = true,
            }
        }
        (!cant_tell).then_some(false)
    }
}

/// The access list of the file at `path`, in text form.
fn access_list(path: &Path) -> Acl {
    let Ok(path) = CString::new(path.as_os_str().as_bytes()) else {
        return Acl::Unreadable;
    };
    // SAFETY: `path` is a valid C string that lives until the call returns.
    let acl = unsafe { acl_get_file(path.as_ptr(), ACL_TYPE_EXTENDED) };
    if acl.is_null() {
        // A file with no access list gives ENOENT.
        return match io::Error::last_os_error().raw_os_error() {
            Some(libc::ENOENT) => Acl::None,
            _ => Acl::Unreadable,
        };
    }
    // SAFETY: `acl` came from acl_get_file and isn't freed until below. acl_to_text gives a C string or null.
    let text = unsafe { acl_to_text(acl, std::ptr::null_mut()) };
    let read = if text.is_null() {
        Acl::Unreadable
    } else {
        // SAFETY: a non-null result of acl_to_text is a valid C string until it is freed below.
        match unsafe { CStr::from_ptr(text) }.to_str() {
            Ok(text) => Acl::Text(text.to_owned()),
            Err(_) => Acl::Unreadable,
        }
    };
    // SAFETY: both came from the acl calls above and are freed once each.
    unsafe {
        if !text.is_null() {
            acl_free(text.cast());
        }
        acl_free(acl);
    }
    read
}

// acl(3) and membership(3), from <sys/acl.h> and <membership.h>; the libc crate has neither.
const ACL_TYPE_EXTENDED: c_int = 0x0000_0100;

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
    use super::{Directory, Files, ThisMac, Users};
    use crate::coding_tools::changeable::{Accounts, Acl, Reader, Why, why};
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::Mutex;

    /// A new folder under the temporary folder, removed when dropped. Its name holds the process, the time and a count,
    /// so a folder left by an earlier run under a reused process number can't collide with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(label: &str) -> Folder {
            static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let count = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "e6-code-test-mac-{label}-{}-{time}-{count}",
                std::process::id()
            ));
            std::fs::create_dir(&path).unwrap();
            Folder(std::fs::canonicalize(path).unwrap())
        }
    }

    impl Drop for Folder {
        /// Removes every access-list entry first, as an entry that denies deleting would keep the folder.
        fn drop(&mut self) {
            let _ = Command::new("/bin/chmod")
                .args(["-R", "-N"])
                .arg(&self.0)
                .status();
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
        assert_eq!(why(&facts, user(), &Users::this_mac()), None);
    }

    #[test]
    fn an_entry_letting_everyone_write_makes_a_file_changeable_and_a_deny_entry_doesnt() {
        let folder = Folder::new("acl");
        let open = made(&folder, "open");
        add_entry(&open, "everyone allow write");
        let facts = Files.facts(&open).unwrap();
        assert!(matches!(facts.acl, Acl::Text(_)), "{facts:?}");
        assert_eq!(
            why(&facts, user(), &Users::this_mac()),
            Some(Why::AccessList)
        );

        let closed = made(&folder, "closed");
        add_entry(&closed, "everyone deny delete");
        let facts = Files.facts(&closed).unwrap();
        assert!(matches!(facts.acl, Acl::Text(_)), "{facts:?}");
        assert_eq!(why(&facts, user(), &Users::this_mac()), None);

        drop(folder);
        assert!(
            std::fs::symlink_metadata(closed.parent().unwrap()).is_err(),
            "the folder with access-list entries is left behind"
        );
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
            Files
                .real(&folder.0.join("linked-bin").join("tool"))
                .unwrap(),
            target
        );
    }

    /// Group memberships differ from Mac to Mac, so only what holds on every Mac is checked.
    #[test]
    fn every_mac_has_other_accounts_in_everyone_and_none_in_a_group_that_doesnt_exist() {
        let users = Users::this_mac();
        // macOS's group `everyone`, gid 12, holds every account, and macOS always has accounts of its own.
        assert_eq!(users.has_other_member(12, user()), Some(true));
        assert_eq!(users.has_other_member(3_999_999_999, user()), Some(false));
    }

    const USER: u32 = 501;
    const SHARED: u32 = 20;

    /// A stand-in directory: what it lists now, which a test changes, and who belongs to `SHARED`.
    struct Listing {
        listed: Mutex<Option<Vec<u32>>>,
        members: Vec<u32>,
    }

    impl Listing {
        fn new(listed: Option<&[u32]>, members: &[u32]) -> Listing {
            Listing {
                listed: Mutex::new(listed.map(<[u32]>::to_vec)),
                members: members.to_vec(),
            }
        }
    }

    impl Directory for &Listing {
        fn accounts(&self) -> Option<Vec<u32>> {
            self.listed.lock().unwrap().clone()
        }

        fn is_member(&self, account: u32, group: u32) -> Option<bool> {
            Some(group == SHARED && self.members.contains(&account))
        }
    }

    #[test]
    fn the_accounts_are_listed_again_each_time_a_group_is_judged() {
        let listing = Listing::new(Some(&[0, USER]), &[USER, 502]);
        let users = Users::of(&listing);
        assert_eq!(users.has_other_member(SHARED, USER), Some(false));
        // An account added after E6 Code started, in the group.
        *listing.listed.lock().unwrap() = Some(vec![0, USER, 502]);
        assert_eq!(users.has_other_member(SHARED, USER), Some(true));
    }

    #[test]
    fn accounts_that_cant_all_be_listed_cant_tell() {
        let cant_list = Listing::new(None, &[]);
        assert_eq!(Users::of(&cant_list).has_other_member(SHARED, USER), None);
        // A list without the user's own account, or with none at all, leaves accounts out.
        let without_user = Listing::new(Some(&[0, 248]), &[]);
        assert_eq!(
            Users::of(&without_user).has_other_member(SHARED, USER),
            None
        );
        let empty = Listing::new(Some(&[]), &[]);
        assert_eq!(Users::of(&empty).has_other_member(SHARED, USER), None);
        let facts = super::super::changeable::Facts {
            owner: USER,
            group: SHARED,
            mode: 0o775,
            acl: Acl::None,
        };
        assert_eq!(
            why(&facts, USER, &Users::of(&cant_list)),
            Some(Why::CantTell)
        );
    }

    #[test]
    fn this_mac_lists_the_user_and_counts_the_users_main_group() {
        let listed = ThisMac.accounts().unwrap();
        assert!(listed.contains(&user()));
        // SAFETY: getgid can't fail.
        let main_group = unsafe { libc::getgid() };
        assert_eq!(ThisMac.is_member(user(), main_group), Some(true));
    }
}
