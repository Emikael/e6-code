//! The coding tools' `Mac` in the running app: this Mac's accounts, files and login shell, the folders a look skips,
//! and the browser and Terminal that **Get** and **Sign in** open.

use std::ffi::OsString;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use super::account::{Account, etc_shells, language, user_temp_dir};
use super::actions::SignInFiles;
use super::alone;
use super::changeable::Judge;
use super::login_shell;
use super::look::{SHELL_LIMIT, Setup, TOOL_LIMIT};
use super::mac::{Files, Users};
use super::service::Mac;
use super::start::Basics;
use crate::program::command;

/// This Mac, as the coding tools see it. Making one reads nothing: each look reads the account, the login shells and
/// the added repositories afresh.
pub struct RealMac {
    data: PathBuf,
    skipping: Skipping,
}

/// What a look and a start skip on this Mac: E6 Code's own folders and the added repositories.
struct Skipping {
    /// The app's identifier, which names its own folders.
    identifier: String,
    /// The app's program, which may lie in an app bundle.
    exe: Option<PathBuf>,
    /// The folders of the added repositories.
    added: Box<dyn Fn() -> Vec<PathBuf> + Send + Sync>,
}

impl Skipping {
    /// The folders skipped now, for the user whose home folder is `home`: E6 Code's own, then the added repositories.
    fn under(&self, home: &Path) -> Vec<PathBuf> {
        skipped(
            &own_folders(home, &self.identifier, self.exe.as_deref()),
            (self.added)(),
        )
    }
}

impl RealMac {
    /// This Mac, for the app `identifier` whose data is in `data` and whose program is `exe`. `added` gives the folders
    /// of the added repositories.
    pub fn new(
        identifier: String,
        data: PathBuf,
        exe: Option<PathBuf>,
        added: impl Fn() -> Vec<PathBuf> + Send + Sync + 'static,
    ) -> RealMac {
        RealMac {
            data,
            skipping: Skipping {
                identifier,
                exe,
                added: Box::new(added),
            },
        }
    }

    /// Where **Sign in** writes its files.
    pub fn sign_in_files(&self) -> SignInFiles {
        SignInFiles::new(self.data.join("sign-in"))
    }
}

impl Mac for RealMac {
    /// Without this user's account, temporary folder or an empty folder to start in, there is no look, and the rows
    /// stay as they are.
    fn look(&self, using: &mut dyn FnMut(&Setup)) {
        let Some(account) = Account::this_user() else {
            eprintln!(
                "E6 Code could not read this user's account, so it can't look for the coding tools"
            );
            return;
        };
        let Some(tmpdir) = user_temp_dir() else {
            eprintln!(
                "E6 Code could not find this user's temporary folder, so it can't look for the coding tools"
            );
            return;
        };
        let folder = self.data.join("empty");
        if let Err(err) = made_for_user(&folder) {
            eprintln!(
                "E6 Code could not make its empty folder, so it can't look for the coding tools: {err}"
            );
            return;
        }
        let shells = etc_shells();
        let basics = Basics::of(
            &account,
            &shells,
            tmpdir,
            language(std::env::var_os("LANG").as_deref()),
        );
        let skipped = self.skipping.under(&account.home);
        let fallback = login_shell::fallback(&account.home);
        using(&Setup {
            shell: &basics.shell,
            fallback: &fallback,
            skipped: &skipped,
            user: user(),
            accounts: &Users::this_mac(),
            reader: &Files,
            basics: &basics,
            folder: &folder,
            shell_limit: SHELL_LIMIT,
            tool_limit: TOOL_LIMIT,
        });
    }

    /// Without this user's account, E6 Code can't tell its own folders, so nothing starts.
    fn judge(&self, using: &mut dyn FnMut(&Judge, &[PathBuf])) {
        let Some(account) = Account::this_user() else {
            eprintln!("E6 Code could not read this user's account, so it starts no coding tool");
            return;
        };
        judged_as(&account, &self.skipping, using);
    }

    fn open_page(&self, url: &str) {
        opened(in_browser(url));
    }

    fn open_in_terminal(&self, file: &Path) {
        opened(in_terminal(file));
    }
}

/// Gives `using` the judge on this Mac and the folders that `skipping` skips now for `account`, as a look skips them.
fn judged_as(account: &Account, skipping: &Skipping, using: &mut dyn FnMut(&Judge, &[PathBuf])) {
    using(
        &Judge {
            user: user(),
            accounts: &Users::this_mac(),
            reader: &Files,
        },
        &skipping.under(&account.home),
    );
}

fn user() -> u32 {
    // SAFETY: getuid can't fail.
    unsafe { libc::getuid() }
}

/// Starts `program` with `words` and no variables, input or output, and waits for it on another thread, so that it
/// leaves nothing behind when it ends.
fn opened((program, words): (PathBuf, Vec<OsString>)) {
    let started = command(&program)
        .args(&words)
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match started {
        Ok(mut child) => {
            let waited = std::thread::Builder::new()
                .name("waiting for open".to_owned())
                .spawn(move || child.wait());
            if let Err(err) = waited {
                eprintln!("E6 Code could not wait for open: {err}");
            }
        }
        Err(err) => eprintln!("E6 Code could not run open: {err}"),
    }
}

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
    alone::folder(folder)
}

#[cfg(test)]
mod tests {
    use super::{
        Account, Skipping, in_browser, in_terminal, judged_as, made_for_user, own_folders, skipped,
    };
    use crate::coding_tools::testing::Folder;
    use std::ffi::OsString;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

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

    /// The judgement before a start skips what a look skips, with the added repositories read afresh each time.
    #[test]
    fn a_start_skips_the_folders_a_look_skips_with_the_repositories_added_by_then() {
        let added: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
        let skipping = Skipping {
            identifier: "dev.e6.code".into(),
            exe: Some("/Applications/E6 Code.app/Contents/MacOS/e6-code".into()),
            added: Box::new({
                let added = Arc::clone(&added);
                move || added.lock().unwrap().clone()
            }),
        };
        let account = Account {
            name: "someone".into(),
            home: "/Users/someone".into(),
            shell: "/bin/zsh".into(),
        };
        let own = own_folders(
            &account.home,
            "dev.e6.code",
            Some(Path::new(
                "/Applications/E6 Code.app/Contents/MacOS/e6-code",
            )),
        );
        let mut given = Vec::new();
        judged_as(&account, &skipping, &mut |_, skipped| {
            given.push(skipped.to_vec())
        });
        added.lock().unwrap().push("/code/one".into());
        judged_as(&account, &skipping, &mut |_, skipped| {
            given.push(skipped.to_vec())
        });
        let with_one = skipped(&own, vec!["/code/one".into()]);
        assert_eq!(given, [own.clone(), with_one.clone()]);
        assert_eq!(skipping.under(&account.home), with_one);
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

    #[test]
    fn a_start_folder_with_an_access_list_entry_is_refused() {
        let top = Folder::new("real-mac-acl");
        let folder = top.path().join("data").join("empty");
        made_for_user(&folder).unwrap();
        let status = std::process::Command::new("/bin/chmod")
            .args(["+a", "everyone allow add_file,write,file_inherit"])
            .arg(&folder)
            .status()
            .unwrap();
        assert!(status.success());
        let err = made_for_user(&folder).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied, "{err}");
    }
}
