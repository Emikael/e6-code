//! The branch line and the remote (BD-007): what git says a listed repository has checked out, and where its remote
//! is. A read only asks git, which runs nothing the repository or the git settings name and writes nothing (see
//! `git::Git::run`), and looks at a few files in the git data.
//!
//! A remote's address can hold a user name, password or token. Git gives the address in one place only, the answer to
//! `git remote get-url`, and the read turns it at once into a `Remote`, which keeps only what the header shows.
//!
//! The app reads every listed repository when its window gets focus, and while it has focus, reads again each
//! repository whose git data changed. A read tells that from what the last one saw (`Seen`), without running git:
//! that is the files git keeps the checked-out branch and the repository's settings in (decision 0008).

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Output;

use serde::Serialize;

use crate::folder::{self, Places, Presence, same_folder};
use crate::git::Git;

/// What the branch line and the header's second line show for a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    /// The branch checked out, its name even before the first commit, or the short commit id of a detached checkout.
    pub branch: String,
    /// The remote the header shows, when the repository has one.
    pub remote: Option<Remote>,
}

/// A remote as the header shows it: "owner/name" for GitHub, else its host and path, or its path on this Mac. It never
/// holds a user name, password or token: the only way to make one keeps none of the address before its last `@`, and
/// what it keeps never holds an `@`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Remote(String);

impl Remote {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The remote that git's answer to `git remote get-url` shows as. The answer goes nowhere else.
    fn from_answer(answer: Output) -> Option<Remote> {
        if !answer.status.success() {
            return None;
        }
        let address = answer.stdout.strip_suffix(b"\n")?;
        reduce(std::str::from_utf8(address).ok()?)
    }
}

/// What a read saw of a repository's git data, so the next read can tell nothing changed without running git. A read
/// that found no repository saw nothing, so the next one asks git again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen(Option<Watched>);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Watched {
    git_dir: PathBuf,
    common_dir: PathBuf,
    stamps: Vec<Stamp>,
}

/// A file as a change to it shows: its disk, file number, size and the times it last changed. A folder shows only its
/// disk and file number, as anything git does in it changes its times. `None` when nothing is there.
type Stamp = Option<(u64, u64, u64, i64, i64, i64, i64)>;

/// What a read found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The folder isn't there, or can't be read (BD-006): never `Presence::Found`.
    Absent(Presence),
    /// Nothing that the branch or the remote is read from changed since what was seen.
    Unchanged,
    /// Read now: what shows, `None` when git can't read the repository, and what the read saw.
    Read(Option<Info>, Seen),
}

/// Reads the branch and the remote of the repository whose top folder is `folder`. Git runs only when what `seen`
/// holds changed, or holds nothing.
pub fn read(git: &Git, places: &Places, folder: &Path, seen: &Seen) -> Reading {
    match folder::presence(folder) {
        Presence::Found => {}
        absent => return Reading::Absent(absent),
    }
    if let Seen(Some(watched)) = seen
        && stamps(folder, &watched.git_dir, &watched.common_dir) == watched.stamps
    {
        return Reading::Unchanged;
    }
    let ceilings = places.ceilings(folder);
    let Some((git_dir, common_dir)) = locate(git, folder, &ceilings) else {
        return Reading::Read(None, Seen::default());
    };
    // Taken before git reads, so a change while it reads shows at the next read.
    let stamps = stamps(folder, &git_dir, &common_dir);
    let Some(branch) = branch(git, folder, &ceilings) else {
        return Reading::Read(None, Seen::default());
    };
    let info = Info {
        branch,
        remote: remote(git, folder, &ceilings),
    };
    let watched = Watched {
        git_dir,
        common_dir,
        stamps,
    };
    Reading::Read(Some(info), Seen(Some(watched)))
}

/// The git data of the repository whose top folder is `folder`, and the git data it shares with its other worktrees.
/// `None` when git finds no repository there, or finds one whose top is another folder.
fn locate(git: &Git, folder: &Path, ceilings: &[PathBuf]) -> Option<(PathBuf, PathBuf)> {
    let output = git
        .run(
            folder,
            ceilings,
            &[
                "rev-parse",
                "--path-format=absolute",
                "--git-dir",
                "--git-common-dir",
                "--show-toplevel",
            ],
        )
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let lines: Vec<&[u8]> = output
        .stdout
        .strip_suffix(b"\n")?
        .split(|byte| *byte == b'\n')
        .collect();
    let [git_dir, common_dir, top] = lines[..] else {
        return None;
    };
    let path = |bytes: &[u8]| PathBuf::from(OsStr::from_bytes(bytes));
    same_folder(&path(top), folder).then(|| (path(git_dir), path(common_dir)))
}

/// The files the branch and the remote are read from: the `.git` in the folder, which can name git data elsewhere,
/// the checked-out branch, as files or in a reftable (a linked worktree has its own), and the repository's settings.
fn stamps(folder: &Path, git_dir: &Path, common_dir: &Path) -> Vec<Stamp> {
    [
        folder.join(".git"),
        git_dir.join("HEAD"),
        git_dir.join("config.worktree"),
        git_dir.join("reftable").join("tables.list"),
        common_dir.join("config"),
        common_dir.join("reftable").join("tables.list"),
    ]
    .iter()
    .map(|path| {
        let metadata = std::fs::symlink_metadata(path).ok()?;
        Some(if metadata.is_dir() {
            (metadata.dev(), metadata.ino(), 0, 0, 0, 0, 0)
        } else {
            (
                metadata.dev(),
                metadata.ino(),
                metadata.size(),
                metadata.mtime(),
                metadata.mtime_nsec(),
                metadata.ctime(),
                metadata.ctime_nsec(),
            )
        })
    })
    .collect()
}

/// The branch checked out, or the short commit id of a detached checkout.
fn branch(git: &Git, folder: &Path, ceilings: &[PathBuf]) -> Option<String> {
    let output = git
        .run(folder, ceilings, &["symbolic-ref", "--quiet", "HEAD"])
        .ok()?;
    match output.status.code() {
        Some(0) => {
            let reference = one_line(&output.stdout)?;
            Some(
                reference
                    .strip_prefix("refs/heads/")
                    .unwrap_or(&reference)
                    .to_owned(),
            )
        }
        // `--quiet` gives 1, and says nothing, when the checkout is detached.
        Some(1) => {
            let output = git
                .run(folder, ceilings, &["rev-parse", "--short", "HEAD"])
                .ok()?;
            output
                .status
                .success()
                .then(|| one_line(&output.stdout))
                .flatten()
        }
        _ => None,
    }
}

/// `bytes` as one line of text ending in a new line, without it.
fn one_line(bytes: &[u8]) -> Option<String> {
    let line = bytes.strip_suffix(b"\n")?;
    (!line.is_empty() && !line.contains(&b'\n')).then(|| String::from_utf8_lossy(line).into_owned())
}

/// The remote the header shows: "origin", else the first remote the settings name. Only the remotes' names are read
/// from the settings; their addresses come from git, which applies the settings' `insteadOf` rewrites.
fn remote(git: &Git, folder: &Path, ceilings: &[PathBuf]) -> Option<Remote> {
    let output = git
        .run(
            folder,
            ceilings,
            &[
                "config",
                "--name-only",
                "-z",
                "--get-regexp",
                r"^remote\..*\.url$",
            ],
        )
        .ok()?;
    // 1 when no remote is set.
    if !output.status.success() {
        return None;
    }
    let names: Vec<&[u8]> = output
        .stdout
        .split(|byte| *byte == 0)
        .filter_map(|key| key.strip_prefix(b"remote.")?.strip_suffix(b".url"))
        .collect();
    let name = names
        .iter()
        .find(|name| **name == b"origin")
        .or_else(|| names.first())?;
    let answer = git
        .run(
            folder,
            ceilings,
            &[
                OsStr::new("remote"),
                OsStr::new("get-url"),
                OsStr::new("--"),
                OsStr::from_bytes(name),
            ],
        )
        .ok()?;
    Remote::from_answer(answer)
}

/// The remote `address` shows as, or `None` when it shows as nothing, and the header shows the folder's path.
///
/// The user part, a user name, password or token before the host, is never kept. It ends at the last `@` of the part git
/// takes the host from: a URL's up to the first `/` after `//`, or an scp-like address's up to its first `:`. Nor is an
/// address that could hold one where it can't be told apart: with an `@` anywhere else, a query or a fragment, a port
/// that isn't a number, a host with a `%`, or a remote helper's own address (`<transport>::<address>`).
fn reduce(address: &str) -> Option<Remote> {
    if address.is_empty() || address.chars().any(char::is_control) {
        return None;
    }
    let shown = if is_for_helper(address) {
        None
    } else if let Some((scheme, rest)) = address.split_once("://") {
        url(scheme, rest)
    } else if is_scp_like(address) {
        scp_like(address)
    } else {
        Some(on_this_mac(address))
    };
    shown.filter(|shown| !shown.contains('@')).map(Remote)
}

/// Whether `address` is `<transport>::<address>`, for a remote helper git runs.
fn is_for_helper(address: &str) -> bool {
    address.split_once("::").is_some_and(|(transport, _)| {
        !transport.is_empty()
            && transport
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    })
}

/// `<scheme>://<rest>` as it shows.
fn url(scheme: &str, rest: &str) -> Option<String> {
    let mut chars = scheme.chars();
    let valid = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c));
    if !valid {
        return None;
    }
    if scheme.eq_ignore_ascii_case("file") {
        return rest.starts_with('/').then(|| on_this_mac(rest));
    }
    if rest.contains(['?', '#']) {
        return None;
    }
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    let authority = without_user(authority);
    let (host, port) = match authority.strip_prefix('[') {
        Some(bracketed) => {
            let (inside, after) = bracketed.split_once(']')?;
            let port = if after.is_empty() {
                ""
            } else {
                after.strip_prefix(':')?
            };
            (&authority[..inside.len() + 2], port)
        }
        None => authority.split_once(':').unwrap_or((authority, "")),
    };
    if !port.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(host_and_path(&host_name(host)?, path))
}

/// Whether `address` is git's scp-like `[<user>@]<host>:<path>`: a `:` with no `/` before it.
fn is_scp_like(address: &str) -> bool {
    address
        .find(':')
        .is_some_and(|colon| !address[..colon].contains('/'))
}

/// `[<user>@]<host>:<path>` as it shows. The host ends at the first `:` outside the brackets of an IPv6 address.
fn scp_like(address: &str) -> Option<String> {
    if address.contains(['?', '#']) {
        return None;
    }
    let mut bracketed = false;
    let (colon, _) = address.char_indices().find(|&(_, c)| {
        bracketed = (bracketed || c == '[') && c != ']';
        c == ':' && !bracketed
    })?;
    let (host, path) = (without_user(&address[..colon]), &address[colon + 1..]);
    Some(host_and_path(&host_name(host)?, path))
}

/// `[<user>@]<host>`, an address's part before its path, without the user part.
fn without_user(start: &str) -> &str {
    start.rsplit_once('@').map_or(start, |(_, host)| host)
}

/// `host` in lower case, when it is a host's name or an IPv6 address in brackets.
fn host_name(host: &str) -> Option<String> {
    let valid = match host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
    {
        Some(address) => {
            !address.is_empty()
                && address
                    .chars()
                    .all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.')
        }
        None => {
            !host.is_empty()
                && host
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-._".contains(c))
        }
    };
    valid.then(|| host.to_ascii_lowercase())
}

/// "owner/name" for a GitHub repository, else the host and the path, without `.git`.
fn host_and_path(host: &str, path: &str) -> String {
    let path = path.trim_matches('/');
    let path = path
        .strip_suffix(".git")
        .unwrap_or(path)
        .trim_end_matches('/');
    let github = ["github.com", "www.github.com", "ssh.github.com"].contains(&host);
    match path.split('/').collect::<Vec<_>>()[..] {
        [owner, name] if github && !owner.is_empty() && !name.is_empty() => {
            format!("{owner}/{name}")
        }
        _ if path.is_empty() => host.to_owned(),
        _ => format!("{host}/{path}"),
    }
}

/// A remote on this Mac, as its path.
fn on_this_mac(path: &str) -> String {
    match path.trim_end_matches('/') {
        "" => "/".to_owned(),
        trimmed => trimmed.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A user name and token no address shows, in pieces a search can find in any form.
    const SECRETS: [&str; 4] = ["e6user", "ZQX", "e6tok", "SECRET"];

    /// Each address git can give, and what the header shows for it. `None` shows the folder's path instead.
    const ADDRESSES: &[(&str, Option<&str>)] = &[
        // GitHub, as "owner/name".
        (
            "https://github.com/acme/docs-site.git",
            Some("acme/docs-site"),
        ),
        ("https://github.com/acme/docs-site", Some("acme/docs-site")),
        (
            "https://github.com/acme/docs-site.git/",
            Some("acme/docs-site"),
        ),
        (
            "HTTPS://GitHub.COM/acme/docs-site.git",
            Some("acme/docs-site"),
        ),
        (
            "https://github.com:443/acme/docs-site",
            Some("acme/docs-site"),
        ),
        (
            "https://www.github.com/acme/docs-site",
            Some("acme/docs-site"),
        ),
        ("git@github.com:acme/docs-site.git", Some("acme/docs-site")),
        (
            "ssh://git@github.com/acme/docs-site.git",
            Some("acme/docs-site"),
        ),
        (
            "ssh://git@ssh.github.com:443/acme/docs-site.git",
            Some("acme/docs-site"),
        ),
        (
            "git://github.com/acme/docs-site.git",
            Some("acme/docs-site"),
        ),
        // GitHub addresses that aren't one repository, and hosts that only look like GitHub.
        (
            "https://github.com/acme/docs-site/tree/main",
            Some("github.com/acme/docs-site/tree/main"),
        ),
        ("https://github.com/acme", Some("github.com/acme")),
        (
            "https://github.com.example.net/acme/docs-site.git",
            Some("github.com.example.net/acme/docs-site"),
        ),
        (
            "https://gist.github.com/acme/abc.git",
            Some("gist.github.com/acme/abc"),
        ),
        // Any other host, as its host and path, without a port.
        (
            "https://gitlab.example.com/group/sub/project.git",
            Some("gitlab.example.com/group/sub/project"),
        ),
        (
            "https://Git.Example.com:8443/team/app.git",
            Some("git.example.com/team/app"),
        ),
        ("https://git.example.com", Some("git.example.com")),
        ("https://git.example.com/", Some("git.example.com")),
        (
            "ssh://git@[2001:db8::1]:2222/team/app.git",
            Some("[2001:db8::1]/team/app"),
        ),
        (
            "git@host.example:team/app.git",
            Some("host.example/team/app"),
        ),
        ("host.example:team/app.git", Some("host.example/team/app")),
        (
            "git@host.example:/srv/git/app.git",
            Some("host.example/srv/git/app"),
        ),
        (
            "git@[2001:db8::1]:team/app.git",
            Some("[2001:db8::1]/team/app"),
        ),
        // A remote on this Mac, as its path.
        ("/srv/git/app.git", Some("/srv/git/app.git")),
        ("/srv/git/app/", Some("/srv/git/app")),
        ("../upstream", Some("../upstream")),
        ("file:///srv/git/app.git", Some("/srv/git/app.git")),
        // A user name, password or token is never shown, whatever it holds and however it is written.
        (
            "https://e6user-ZQX:e6tok-SECRET@github.com/acme/docs-site.git",
            Some("acme/docs-site"),
        ),
        (
            "https://e6tok-SECRET@github.com/acme/docs-site.git",
            Some("acme/docs-site"),
        ),
        (
            "https://e6tok-SECRET:x-oauth-basic@github.com/acme/docs-site",
            Some("acme/docs-site"),
        ),
        (
            "https://e6user-ZQX:e6tok@SECRET@git.example.com/team/app.git",
            Some("git.example.com/team/app"),
        ),
        (
            "https://e6user-ZQX:e6tok:SECRET@git.example.com:8443/team/app.git",
            Some("git.example.com/team/app"),
        ),
        (
            "https://e6user%2DZQX:e6tok%2FSECRET%40x@git.example.com/team/app.git",
            Some("git.example.com/team/app"),
        ),
        (
            "HTTPS://e6user-ZQX:e6tok-SECRET@GIT.EXAMPLE.COM/team/app",
            Some("git.example.com/team/app"),
        ),
        (
            "https://e6user-ZQX:e6tok-SECRET@[2001:db8::1]:8443/team/app.git",
            Some("[2001:db8::1]/team/app"),
        ),
        (
            "ssh://e6user-ZQX:e6tok-SECRET@git.example.com:2222/team/app.git",
            Some("git.example.com/team/app"),
        ),
        (
            "e6user-ZQX@git.example.com:team/app.git",
            Some("git.example.com/team/app"),
        ),
        // The user part ends at the host: an `@` in the path is no user's, and shows nothing, as it can't be shown.
        ("https://git.example.com/team/pkg@2.git", None),
        ("https://git.example.com/@acme/app.git", None),
        ("git@host.example:team/pkg@mirror.example:app.git", None),
        // Git takes the host from before the first `/` of a URL, and from before the first `:` of an scp-like address,
        // so a `/` or a `:` in a password makes what comes before it the host.
        (
            "https://e6user-ZQX:e6tok/SECRET@git.example.com/team/app.git",
            None,
        ),
        ("e6user-ZQX:e6tok-SECRET@git.example.com:team/app.git", None),
        // Addresses that show as nothing: they hold a credential where it can't be told apart, or are no address.
        ("", None),
        (
            "https://e6user-ZQX:e6tok-SECRET%40git.example.com/team/app",
            None,
        ),
        ("https://e6user-ZQX%40git.example.com/team/app", None),
        (
            "https://git.example.com/team/app.git?private_token=e6tok-SECRET",
            None,
        ),
        ("https://git.example.com/team/app.git#e6tok-SECRET", None),
        (
            "ssh://e6user-ZQX:e6tok-SECRET@git.example.com:e6tok/team",
            None,
        ),
        ("https://e6user-ZQX:e6tok-SECRET@", None),
        ("https://e6user-ZQX@/team/app", None),
        ("https://:8443/team/app", None),
        ("https://git.exa mple.com/team/app", None),
        ("https://git.example.com/team\napp", None),
        ("https://git.example.com/team/app\u{7f}", None),
        ("https://[2001:db8::1%25en0]/team/app", None),
        ("ext::ssh -i e6tok-SECRET git.example.com %S team/app", None),
        ("fd::17", None),
        ("/srv/e6user-ZQX@corp/app", None),
        ("://git.example.com/team/app", None),
    ];

    #[test]
    fn an_address_shows_as_owner_and_name_or_host_and_path_and_never_with_a_user_or_token() {
        let wrong: Vec<String> = ADDRESSES
            .iter()
            .filter_map(|(address, shown)| {
                let reduced = reduce(address);
                (reduced.as_ref().map(Remote::as_str) != *shown)
                    .then(|| format!("{address:?} showed as {reduced:?}, not {shown:?}"))
            })
            .collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn a_remote_holds_no_user_or_token_in_any_form_it_is_given_out() {
        let mut shown = 0;
        for (address, _) in ADDRESSES {
            let Some(remote) = reduce(address) else {
                continue;
            };
            shown += 1;
            let forms = [
                remote.as_str().to_owned(),
                format!("{remote:?}"),
                serde_json::to_string(&remote).unwrap(),
            ];
            for form in forms {
                assert!(!form.contains('@'), "{address:?} gave {form}");
                for secret in SECRETS {
                    assert!(!form.contains(secret), "{address:?} gave {form}");
                }
            }
        }
        assert!(shown >= 30, "only {shown} addresses showed as a remote");
    }
}
