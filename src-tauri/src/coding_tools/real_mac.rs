//! The coding tools' `Mac` in the running app: this Mac's accounts, files and login shell, the folders a look skips,
//! and the browser and Terminal that **Get** and **Sign in** open.

use std::ffi::OsString;
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};

/// The folders of E6 Code's own under `home` for the app `identifier`: its data, its caches, its web view's data and,
/// when `exe` is inside an app bundle, that bundle.
pub fn own_folders(home: &Path, identifier: &str, exe: Option<&Path>) -> Vec<PathBuf> {
    let library = home.join("Library");
    let mut own = vec![
        library.join("Application Support").join(identifier),
        library.join("Caches").join(identifier),
        library.join("WebKit").join(identifier),
    ];
    own.extend(exe.and_then(bundle));
    own
}

/// The app bundle that holds `exe`, which sits at `<bundle>.app/Contents/MacOS/<name>`.
fn bundle(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    (macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app")
        .then(|| bundle.to_owned())
}

/// The folders a look skips: E6 Code's own, then the added repositories.
pub fn skipped(own: &[PathBuf], added: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut skipped = own.to_vec();
    skipped.extend(added);
    skipped
}

/// The program that opens files and pages through macOS, as a double click would.
const OPEN: &str = "/usr/bin/open";
/// Terminal, named by its path so that no other app of that name is picked.
const TERMINAL: &str = "/System/Applications/Utilities/Terminal.app";

/// The program and the words that open `file` in Terminal.
pub fn in_terminal(file: &Path) -> (PathBuf, Vec<OsString>) {
    (
        PathBuf::from(OPEN),
        vec!["-a".into(), TERMINAL.into(), file.as_os_str().to_owned()],
    )
}

/// The program and the words that open `url` in the default browser.
pub fn in_browser(url: &str) -> (PathBuf, Vec<OsString>) {
    (PathBuf::from(OPEN), vec![url.into()])
}

/// Makes `folder`, and the folders above it, for the user alone, when it isn't there yet. A folder that is there
/// already must be a folder, not a link, of the user's, that no one else may enter.
pub fn made_for_user(folder: &Path) -> io::Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let meta = std::fs::symlink_metadata(folder)?;
    // SAFETY: getuid can't fail.
    let user = unsafe { libc::getuid() };
    if !meta.is_dir() || meta.uid() != user || meta.mode() & 0o077 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the folder isn't the user's alone",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{in_browser, in_terminal, made_for_user, own_folders, skipped};
    use crate::coding_tools::testing::Folder;
    use std::ffi::OsString;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    #[test]
    fn own_folders_are_the_data_caches_web_view_data_and_the_app_bundle() {
        let home = Path::new("/Users/someone");
        let exe = Path::new("/Applications/E6 Code.app/Contents/MacOS/e6-code");
        assert_eq!(
            own_folders(home, "dev.e6.code", Some(exe)),
            [
                "/Users/someone/Library/Application Support/dev.e6.code",
                "/Users/someone/Library/Caches/dev.e6.code",
                "/Users/someone/Library/WebKit/dev.e6.code",
                "/Applications/E6 Code.app",
            ]
            .map(PathBuf::from)
        );
    }

    #[test]
    fn a_program_outside_an_app_bundle_or_unknown_adds_no_bundle() {
        let home = Path::new("/Users/someone");
        let bare = Path::new("/work/target/debug/e6-code");
        for exe in [Some(bare), None] {
            assert_eq!(own_folders(home, "id", exe).len(), 3, "{exe:?}");
        }
    }

    #[test]
    fn a_look_skips_e6_codes_own_folders_and_every_added_repository() {
        let own = [PathBuf::from("/own/data"), PathBuf::from("/own/caches")];
        let added = vec![PathBuf::from("/code/one"), PathBuf::from("/code/two")];
        assert_eq!(
            skipped(&own, added),
            ["/own/data", "/own/caches", "/code/one", "/code/two"].map(PathBuf::from)
        );
    }

    #[test]
    fn sign_in_opens_its_file_in_terminal_named_by_its_system_path() {
        let file = Path::new("/Users/someone/Library/Application Support/id/sign-in/ab12.command");
        let (program, words) = in_terminal(file);
        assert_eq!(program, Path::new("/usr/bin/open"));
        assert_eq!(
            words,
            [
                OsString::from("-a"),
                OsString::from("/System/Applications/Utilities/Terminal.app"),
                file.as_os_str().to_owned(),
            ]
        );
    }

    #[test]
    fn get_opens_the_page_in_the_default_browser() {
        let (program, words) = in_browser("https://example.com/install");
        assert_eq!(program, Path::new("/usr/bin/open"));
        assert_eq!(words, [OsString::from("https://example.com/install")]);
    }

    #[test]
    fn the_start_folder_is_made_for_the_user_alone_and_made_again_is_fine() {
        let top = Folder::new("real-mac-empty");
        let folder = top.path().join("data").join("empty");
        made_for_user(&folder).unwrap();
        made_for_user(&folder).unwrap();
        for made in [&folder, &top.path().join("data")] {
            let meta = std::fs::symlink_metadata(made).unwrap();
            assert!(meta.is_dir(), "{made:?}");
            assert_eq!(meta.permissions().mode() & 0o777, 0o700, "{made:?}");
        }
    }

    #[test]
    fn a_start_folder_that_is_a_link_or_others_can_enter_is_refused() {
        let top = Folder::new("real-mac-refused");
        let open = top.path().join("open");
        std::fs::create_dir(&open).unwrap();
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(made_for_user(&open).is_err());
        let link = top.path().join("link");
        std::os::unix::fs::symlink(top.path().join("elsewhere"), &link).unwrap();
        std::fs::create_dir(top.path().join("elsewhere")).unwrap();
        assert!(made_for_user(&link).is_err());
    }
}
