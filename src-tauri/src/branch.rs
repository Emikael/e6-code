//! The branch line and the remote (BD-007): what git says a listed repository has checked out, and where its remote
//! is, read without writing anything and without running anything the repository or the git settings name.

use std::path::Path;

use serde::Serialize;

use crate::folder::{Places, Presence};
use crate::git::Git;

/// What the branch line and the header's second line show for a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    /// The branch checked out, its name even before the first commit, or the short commit id of a detached checkout.
    pub branch: String,
    /// The remote the header shows, when the repository has one.
    pub remote: Option<Remote>,
}

/// A remote as the header shows it: "owner/name" for GitHub, else its host and path. It never holds a user name,
/// password or token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Remote(String);

impl Remote {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What a read saw of a repository's git data, so the next read can tell nothing changed without running git.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen(());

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

/// Reads the branch and the remote of the repository whose top folder is `folder`.
pub fn read(_git: &Git, _places: &Places, _folder: &Path, _seen: &Seen) -> Reading {
    Reading::Read(None, Seen::default())
}

/// The remote `address` shows as, or `None` when it shows as nothing.
fn reduce(_address: &str) -> Option<Remote> {
    None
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
            "https://e6user-ZQX:e6tok/SECRET@git.example.com/team/app.git",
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
            "e6user-ZQX:e6tok-SECRET@git.example.com:team/app.git",
            Some("git.example.com/team/app"),
        ),
        (
            "e6user-ZQX@git.example.com:team/app.git",
            Some("git.example.com/team/app"),
        ),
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
