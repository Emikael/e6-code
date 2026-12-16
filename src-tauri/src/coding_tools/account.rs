//! The user's own account on this Mac: the basic variables that a started tool gets, and the shell that macOS lists as
//! a login shell.

use std::ffi::{CStr, OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// The account that E6 Code runs as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub name: OsString,
    pub home: PathBuf,
    pub shell: PathBuf,
}

impl Account {
    /// This user's account, read from the accounts of this Mac, never from E6 Code's environment.
    pub fn this_user() -> Option<Account> {
        // SAFETY: getuid can't fail.
        let uid = unsafe { libc::getuid() };
        let mut buffer = vec![0 as libc::c_char; 16 * 1024];
        // SAFETY: an all-zero passwd is a valid value to be written over.
        let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
        let mut found = std::ptr::null_mut();
        // SAFETY: getpwuid_r writes only to `entry`, `buffer` (up to its length) and `found`, which all live until it
        // returns. The strings it points `entry` at live in `buffer`, which outlives the reads below.
        let status = unsafe {
            libc::getpwuid_r(
                uid,
                &mut entry,
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut found,
            )
        };
        if status != 0 || found.is_null() {
            return None;
        }
        let text = |field: *const libc::c_char| -> Option<OsString> {
            if field.is_null() {
                return None;
            }
            // SAFETY: getpwuid_r ends each string it wrote with a NUL, inside `buffer`.
            let bytes = unsafe { CStr::from_ptr(field) }.to_bytes();
            (!bytes.is_empty()).then(|| OsStr::from_bytes(bytes).to_owned())
        };
        let account = Account {
            name: text(entry.pw_name)?,
            home: text(entry.pw_dir)?.into(),
            shell: text(entry.pw_shell)?.into(),
        };
        (account.home.is_absolute() && account.shell.is_absolute()).then_some(account)
    }
}

/// The user's own folder for temporary files, as macOS gives it.
pub fn user_temp_dir() -> Option<PathBuf> {
    let mut buffer = vec![0 as libc::c_char; libc::PATH_MAX as usize];
    // SAFETY: confstr writes at most `buffer.len()` bytes, ending with a NUL, into `buffer`.
    let needed = unsafe {
        libc::confstr(
            libc::_CS_DARWIN_USER_TEMP_DIR,
            buffer.as_mut_ptr(),
            buffer.len(),
        )
    };
    if needed == 0 || needed > buffer.len() {
        return None;
    }
    // SAFETY: confstr ended the text with a NUL inside `buffer`.
    let bytes = unsafe { CStr::from_ptr(buffer.as_ptr()) }.to_bytes();
    let path = PathBuf::from(OsStr::from_bytes(bytes));
    path.is_absolute().then_some(path)
}

/// Whether `shell` is a line of `/etc/shells`, the list of login shells (shells(5)).
pub fn listed(shell: &Path, etc_shells: &str) -> bool {
    shell.is_absolute()
        && etc_shells
            .lines()
            .map(str::trim)
            .any(|line| !line.starts_with('#') && Path::new(line) == shell)
}

/// `shell` when /etc/shells lists it, else zsh.
pub fn login_shell(shell: &Path, etc_shells: &str) -> PathBuf {
    if listed(shell, etc_shells) {
        shell.to_owned()
    } else {
        PathBuf::from(ZSH)
    }
}

/// The shell that macOS starts by default.
pub const ZSH: &str = "/bin/zsh";

/// The list of login shells on this Mac, or none when it can't be read.
pub fn etc_shells() -> String {
    std::fs::read_to_string("/etc/shells").unwrap_or_default()
}

/// The language that a tool gets: E6 Code's own when it is a plain locale name, else US English in UTF-8.
pub fn language(own: Option<&OsStr>) -> OsString {
    let plain = |name: &&OsStr| {
        let bytes = name.as_bytes();
        (1..=32).contains(&bytes.len())
            && bytes
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_.-@".contains(byte))
    };
    own.filter(plain)
        .unwrap_or(OsStr::new("en_US.UTF-8"))
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::{Account, language, listed, login_shell, user_temp_dir};
    use std::ffi::OsStr;
    use std::path::Path;

    #[test]
    fn this_users_account_has_a_name_a_home_and_a_shell() {
        let account = Account::this_user().unwrap();
        assert!(!account.name.is_empty());
        assert!(account.home.is_absolute());
        assert!(account.shell.is_absolute());
    }

    #[test]
    fn the_users_temporary_folder_is_a_full_path_that_exists() {
        let folder = user_temp_dir().unwrap();
        assert!(folder.is_absolute());
        assert!(folder.is_dir());
    }

    #[test]
    fn only_a_whole_line_of_etc_shells_lists_a_shell() {
        let shells = "# List of acceptable shells.\n\n/bin/bash\n/bin/zsh\n";
        assert!(listed(Path::new("/bin/zsh"), shells));
        assert!(!listed(Path::new("/bin/zs"), shells));
        assert!(!listed(Path::new("/usr/local/bin/fish"), shells));
        assert!(!listed(Path::new("# List of acceptable shells."), shells));
        assert_eq!(
            login_shell(Path::new("/bin/bash"), shells),
            Path::new("/bin/bash")
        );
        assert_eq!(
            login_shell(Path::new("/tmp/sh"), shells),
            Path::new("/bin/zsh")
        );
    }

    #[test]
    fn a_tool_gets_a_plain_locale_name_or_us_english() {
        assert_eq!(language(Some(OsStr::new("pl_PL.UTF-8"))), "pl_PL.UTF-8");
        assert_eq!(language(None), "en_US.UTF-8");
        assert_eq!(language(Some(OsStr::new(""))), "en_US.UTF-8");
        assert_eq!(language(Some(OsStr::new("x; rm -rf ~"))), "en_US.UTF-8");
        assert_eq!(language(Some(OsStr::new(&"a".repeat(64)))), "en_US.UTF-8");
    }
}
