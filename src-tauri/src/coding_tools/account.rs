//! The user's own account on this Mac: the basic variables that a started tool gets, and the shell that macOS lists as
//! a login shell.

use std::ffi::{OsStr, OsString};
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
        todo!()
    }
}

/// The user's own folder for temporary files, as macOS gives it.
pub fn user_temp_dir() -> Option<PathBuf> {
    todo!()
}

/// Whether `shell` is a line of `/etc/shells`, the list of login shells (shells(5)).
pub fn listed(shell: &Path, etc_shells: &str) -> bool {
    let _ = (shell, etc_shells);
    todo!()
}

/// `shell` when /etc/shells lists it, else zsh.
pub fn login_shell(shell: &Path, etc_shells: &str) -> PathBuf {
    let _ = (shell, etc_shells);
    todo!()
}

/// The language that a tool gets: E6 Code's own when it is a plain locale name, else US English in UTF-8.
pub fn language(own: Option<&OsStr>) -> OsString {
    let _ = own;
    todo!()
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
