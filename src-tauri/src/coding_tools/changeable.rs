//! Whether another user of this Mac can change a file or a folder (BD-009, "Programs that another user can change";
//! decision 0011). The rule reads only the facts it is given, so it is the same for the files on this Mac and for the
//! facts a test makes up.
//!
//! Another user is any account but the user's own and root. A file or folder counts as changeable when it is
//! world-writable, when its group can write and that group has another member, when an ACL entry lets another user or a
//! group with another member write to it, add or remove entries in it, or change its permissions or owner, or when
//! another user owns it. Anything the rule can't tell counts as changeable.

use std::io;
use std::path::{Component, Path, PathBuf};

/// The root account.
const ROOT: u32 = 0;

/// What the rule reads about one file or folder, after links are followed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    pub owner: u32,
    pub group: u32,
    /// The permission bits, as `st_mode` holds them.
    pub mode: u32,
    pub acl: Acl,
}

/// A file's extended access list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Acl {
    /// The file has none.
    None,
    /// The list in the text form `acl_to_text(3)` gives.
    Text(String),
    /// The list is there but couldn't be read.
    Unreadable,
}

/// Who belongs to a group.
pub trait Accounts {
    /// Whether an account other than `user` and root belongs to `group`. `None` when it can't be told.
    fn has_other_member(&self, group: u32, user: u32) -> Option<bool>;
}

/// Why another user can change a file or a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Another user owns it.
    Owner,
    /// Everyone may write to it.
    Everyone,
    /// Its group may write to it, and another user is in that group.
    Group,
    /// An entry in its access list lets another user change it.
    AccessList,
    /// E6 Code couldn't tell who can change it.
    CantTell,
}

/// Why another user can change the file or folder these facts are about, or `None` when only the user and root can.
pub fn why(facts: &Facts, user: u32, accounts: &dyn Accounts) -> Option<Why> {
    if facts.owner != user && facts.owner != ROOT {
        return Some(Why::Owner);
    }
    if facts.mode & 0o002 != 0 {
        return Some(Why::Everyone);
    }
    if facts.mode & 0o020 != 0 {
        match accounts.has_other_member(facts.group, user) {
            Some(false) => {}
            Some(true) => return Some(Why::Group),
            None => return Some(Why::CantTell),
        }
    }
    match &facts.acl {
        Acl::None => None,
        Acl::Unreadable => Some(Why::CantTell),
        Acl::Text(text) => access_list(text, user, accounts),
    }
}

/// The rights in an access list that let someone change a file or a folder: write to it or add to it, remove it or
/// remove entries from it, and change its permissions or its owner. In a folder, `write` adds a file and `append` a
/// folder.
const CHANGES: [&str; 6] = [
    "write",
    "append",
    "delete",
    "delete_child",
    "writesecurity",
    "chown",
];

/// Why an access list in `acl_to_text(3)`'s form lets another user change its file, or `None` when it doesn't. The text
/// starts with `!#acl 1`, then one entry a line: `tag:uuid:name:id:allow|deny[,flags]:rights`.
fn access_list(text: &str, user: u32, accounts: &dyn Accounts) -> Option<Why> {
    let mut lines = text.lines();
    if lines.next() != Some("!#acl 1") {
        return Some(Why::CantTell);
    }
    lines
        .filter(|line| !line.is_empty())
        .find_map(|line| entry(line, user, accounts))
}

fn entry(line: &str, user: u32, accounts: &dyn Accounts) -> Option<Why> {
    // A name may hold colons, so the fields after it are read from the end.
    let fields: Vec<&str> = line.split(':').collect();
    let [tag, .., id, kind, rights] = fields[..] else {
        return Some(Why::CantTell);
    };
    if fields.len() < 6 {
        return Some(Why::CantTell);
    }
    let Ok(id) = id.parse::<u32>() else {
        return Some(Why::CantTell);
    };
    let mut kind = kind.split(',');
    let allows = match kind.next() {
        Some("allow") => true,
        Some("deny") => false,
        _ => return Some(Why::CantTell),
    };
    // An entry only for what is made inside a folder doesn't apply to the folder itself.
    let inherited_only = kind.any(|flag| flag == "only_inherit");
    let changes = rights.split(',').any(|right| CHANGES.contains(&right));
    let who = match tag {
        "user" if id == user || id == ROOT => Some(false),
        "user" => Some(true),
        "group" => accounts.has_other_member(id, user),
        _ => return Some(Why::CantTell),
    };
    if !allows || inherited_only || !changes {
        return None;
    }
    match who {
        Some(true) => Some(Why::AccessList),
        Some(false) => None,
        None => Some(Why::CantTell),
    }
}

/// Reads the facts of files and folders, and follows links.
pub trait Reader {
    /// The facts of the file or folder at `path`, which holds no link.
    fn facts(&self, path: &Path) -> io::Result<Facts>;
    /// `path` with every link followed, as `realpath(3)` gives it.
    fn real(&self, path: &Path) -> io::Result<PathBuf>;
}

/// A file or folder that another user can change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changeable {
    /// The file or folder, after links are followed.
    pub path: PathBuf,
    pub why: Why,
}

/// The judge: the user, who belongs to which group, and how files are read.
pub struct Judge<'a> {
    pub user: u32,
    pub accounts: &'a dyn Accounts,
    pub reader: &'a dyn Reader,
}

impl Judge<'_> {
    /// Follows the links in `path`, then judges the file or folder it names and every folder from `/` down to it. Gives
    /// the real path when no other user can change any of them, and the first one that another user can change
    /// otherwise. A path that can't be followed or read counts as changeable.
    pub fn judge(&self, path: &Path) -> Result<PathBuf, Changeable> {
        let cant_tell = |path: &Path| Changeable {
            path: path.to_owned(),
            why: Why::CantTell,
        };
        let real = match self.reader.real(path) {
            Ok(real) if real.is_absolute() => real,
            _ => return Err(cant_tell(path)),
        };
        let mut above = PathBuf::new();
        for part in real.components() {
            if !matches!(part, Component::RootDir | Component::Normal(_)) {
                return Err(cant_tell(path));
            }
            above.push(part);
            let facts = self.reader.facts(&above).map_err(|_| cant_tell(&above))?;
            if let Some(why) = why(&facts, self.user, self.accounts) {
                return Err(Changeable { path: above, why });
            }
        }
        Ok(real)
    }
}

#[cfg(test)]
mod tests {
    use super::{Accounts, Acl, Changeable, Facts, Judge, Reader, Why, why};
    use std::collections::HashMap;
    use std::io;
    use std::path::{Path, PathBuf};

    const USER: u32 = 501;
    const OTHER: u32 = 502;
    const STAFF: u32 = 20;
    const ALONE: u32 = 600;
    const UNKNOWN: u32 = 700;
    const EVERYONE: u32 = 12;

    /// Staff and everyone have another member, the user's own group has none, and the members of `UNKNOWN` can't be
    /// told.
    struct Groups;

    impl Accounts for Groups {
        fn has_other_member(&self, group: u32, user: u32) -> Option<bool> {
            assert_eq!(user, USER);
            match group {
                STAFF | EVERYONE => Some(true),
                ALONE => Some(false),
                _ => None,
            }
        }
    }

    fn file(owner: u32, group: u32, mode: u32) -> Facts {
        Facts {
            owner,
            group,
            mode,
            acl: Acl::None,
        }
    }

    fn with_acl(lines: &[&str]) -> Facts {
        let mut text = String::from("!#acl 1\n");
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
        Facts {
            acl: Acl::Text(text),
            ..file(USER, ALONE, 0o755)
        }
    }

    fn judged(facts: &Facts) -> Option<Why> {
        why(facts, USER, &Groups)
    }

    #[test]
    fn a_file_of_the_user_or_root_that_only_its_owner_can_write_is_safe() {
        assert_eq!(judged(&file(USER, STAFF, 0o755)), None);
        assert_eq!(judged(&file(ROOT_ID, 0, 0o755)), None);
        assert_eq!(judged(&file(USER, STAFF, 0o700)), None);
    }

    const ROOT_ID: u32 = 0;

    #[test]
    fn a_file_another_user_owns_is_changeable() {
        assert_eq!(judged(&file(OTHER, STAFF, 0o755)), Some(Why::Owner));
        // macOS's own accounts count as other users (ruling on ENG-432).
        assert_eq!(judged(&file(248, 0, 0o755)), Some(Why::Owner));
    }

    #[test]
    fn a_world_writable_file_is_changeable() {
        assert_eq!(judged(&file(USER, ALONE, 0o757)), Some(Why::Everyone));
        // A sticky folder such as /tmp still lets everyone add entries.
        assert_eq!(judged(&file(ROOT_ID, 0, 0o1777)), Some(Why::Everyone));
    }

    #[test]
    fn a_groups_right_to_write_counts_only_when_another_user_is_in_the_group() {
        assert_eq!(judged(&file(USER, STAFF, 0o775)), Some(Why::Group));
        assert_eq!(judged(&file(USER, ALONE, 0o775)), None);
        assert_eq!(judged(&file(USER, UNKNOWN, 0o775)), Some(Why::CantTell));
        // A group that can only read doesn't count, whoever is in it.
        assert_eq!(judged(&file(USER, STAFF, 0o755)), None);
    }

    #[test]
    fn an_acl_entry_letting_another_user_or_a_shared_group_change_the_file_counts() {
        let everyone = "group:ABCDEFAB-CDEF-ABCD-EFAB-CDEF0000000C:everyone:12:allow:write";
        assert_eq!(judged(&with_acl(&[everyone])), Some(Why::AccessList));
        let other = "user:00000000-0000-0000-0000-000000000000:sam:502:allow:chown";
        assert_eq!(judged(&with_acl(&[other])), Some(Why::AccessList));
        for right in [
            "write",
            "append",
            "delete",
            "delete_child",
            "writesecurity",
            "chown",
        ] {
            let line =
                format!("user:00000000-0000-0000-0000-000000000000:sam:502:allow:read,{right}");
            assert_eq!(
                judged(&with_acl(&[&line])),
                Some(Why::AccessList),
                "{right}"
            );
        }
        let staff = "group:ABCDEFAB-CDEF-ABCD-EFAB-CDEF00000014:staff:20:allow,file_inherit:append";
        assert_eq!(judged(&with_acl(&[staff])), Some(Why::AccessList));
        let unknown = "group:00000000-0000-0000-0000-000000000000:team:700:allow:write";
        assert_eq!(judged(&with_acl(&[unknown])), Some(Why::CantTell));
    }

    #[test]
    fn acl_entries_that_deny_only_read_or_name_the_user_root_or_a_private_group_are_safe() {
        let lines = [
            "group:ABCDEFAB-CDEF-ABCD-EFAB-CDEF0000000C:everyone:12:deny:delete",
            "user:00000000-0000-0000-0000-000000000000:sam:502:allow:read,readattr,readextattr,readsecurity,execute",
            "user:FFFFEEEE-DDDD-CCCC-BBBB-AAAA00000000:root:0:allow:write,chown",
            "user:00000000-0000-0000-0000-000000000000:me:501:allow:write,delete",
            "group:00000000-0000-0000-0000-000000000000:mine:600:allow:write",
            // An entry only for what is made inside the folder, not for the folder itself.
            "group:ABCDEFAB-CDEF-ABCD-EFAB-CDEF0000000C:everyone:12:allow,file_inherit,only_inherit:write",
        ];
        assert_eq!(judged(&with_acl(&lines)), None);
    }

    #[test]
    fn an_acl_that_cant_be_read_or_understood_counts_as_changeable() {
        let unreadable = Facts {
            acl: Acl::Unreadable,
            ..file(USER, ALONE, 0o755)
        };
        assert_eq!(judged(&unreadable), Some(Why::CantTell));
        for line in [
            "not an entry",
            "user:00000000-0000-0000-0000-000000000000:sam:x:allow:write",
            "owner:00000000-0000-0000-0000-000000000000:sam:502:allow:write",
            "user:00000000-0000-0000-0000-000000000000:sam:502:maybe:write",
        ] {
            assert_eq!(judged(&with_acl(&[line])), Some(Why::CantTell), "{line}");
        }
        let no_header = Facts {
            acl: Acl::Text("user:x:sam:502:allow:write\n".to_owned()),
            ..file(USER, ALONE, 0o755)
        };
        assert_eq!(judged(&no_header), Some(Why::CantTell));
    }

    #[test]
    fn an_acl_name_holding_colons_is_read_from_both_ends() {
        let line = "user:00000000-0000-0000-0000-000000000000:a:b:c:502:allow:write";
        assert_eq!(judged(&with_acl(&[line])), Some(Why::AccessList));
        let line = "user:00000000-0000-0000-0000-000000000000:a:b:c:501:allow:write";
        assert_eq!(judged(&with_acl(&[line])), None);
    }

    /// Made-up files: each path's facts, and links from one path to another.
    #[derive(Default)]
    struct Disk {
        facts: HashMap<PathBuf, Facts>,
        links: HashMap<PathBuf, PathBuf>,
    }

    impl Disk {
        /// Every folder down to `path` is the user's or root's and safe, and so is `path`.
        fn with(mut self, path: &str, facts: Facts) -> Disk {
            let mut above = PathBuf::new();
            for part in Path::new(path).components() {
                above.push(part);
                self.facts
                    .entry(above.clone())
                    .or_insert_with(|| file(ROOT_ID, 0, 0o755));
            }
            self.facts.insert(PathBuf::from(path), facts);
            self
        }

        fn link(mut self, from: &str, to: &str) -> Disk {
            self.links.insert(PathBuf::from(from), PathBuf::from(to));
            self
        }
    }

    impl Reader for Disk {
        fn facts(&self, path: &Path) -> io::Result<Facts> {
            self.facts
                .get(path)
                .cloned()
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
        }

        fn real(&self, path: &Path) -> io::Result<PathBuf> {
            let real = self.links.get(path).cloned().unwrap_or(path.to_owned());
            self.facts(&real).map(|_| real)
        }
    }

    fn judge(disk: &Disk, path: &str) -> Result<PathBuf, Changeable> {
        Judge {
            user: USER,
            accounts: &Groups,
            reader: disk,
        }
        .judge(Path::new(path))
    }

    fn changeable(path: &str, why: Why) -> Result<PathBuf, Changeable> {
        Err(Changeable {
            path: PathBuf::from(path),
            why,
        })
    }

    #[test]
    fn a_program_is_safe_only_when_it_and_every_folder_from_the_top_down_are() {
        let safe = Disk::default().with("/opt/tools/bin/claude", file(USER, STAFF, 0o755));
        assert_eq!(
            judge(&safe, "/opt/tools/bin/claude"),
            Ok(PathBuf::from("/opt/tools/bin/claude"))
        );

        let shared = safe.with("/opt", file(ROOT_ID, 0, 0o777));
        assert_eq!(
            judge(&shared, "/opt/tools/bin/claude"),
            changeable("/opt", Why::Everyone)
        );

        let top = Disk::default()
            .with("/opt/tools/bin/claude", file(USER, STAFF, 0o755))
            .with("/", file(OTHER, 0, 0o755));
        assert_eq!(
            judge(&top, "/opt/tools/bin/claude"),
            changeable("/", Why::Owner)
        );

        let program = Disk::default().with("/opt/tools/bin/claude", file(USER, STAFF, 0o775));
        assert_eq!(
            judge(&program, "/opt/tools/bin/claude"),
            changeable("/opt/tools/bin/claude", Why::Group)
        );
    }

    #[test]
    fn a_link_is_judged_where_it_leads_and_its_own_folder_doesnt_count() {
        let disk = Disk::default()
            .with("/shared", file(ROOT_ID, 0, 0o1777))
            .with("/safe/claude", file(USER, STAFF, 0o755))
            .link("/shared/claude", "/safe/claude");
        assert_eq!(
            judge(&disk, "/shared/claude"),
            Ok(PathBuf::from("/safe/claude"))
        );

        let into_shared = Disk::default()
            .with("/shared/tools/claude", file(USER, STAFF, 0o755))
            .with("/shared", file(ROOT_ID, 0, 0o1777))
            .with("/safe", file(USER, STAFF, 0o755))
            .link("/safe/claude", "/shared/tools/claude");
        assert_eq!(
            judge(&into_shared, "/safe/claude"),
            changeable("/shared", Why::Everyone)
        );
    }

    #[test]
    fn a_path_that_cant_be_followed_or_read_counts_as_changeable() {
        let disk = Disk::default().with("/opt/bin", file(USER, STAFF, 0o755));
        assert_eq!(
            judge(&disk, "/opt/bin/missing"),
            changeable("/opt/bin/missing", Why::CantTell)
        );
        // A real path that isn't a full one.
        let odd = Disk::default()
            .with("tools/claude", file(USER, STAFF, 0o755))
            .link("/opt/claude", "tools/claude");
        assert_eq!(
            judge(&odd, "/opt/claude"),
            changeable("/opt/claude", Why::CantTell)
        );
    }
}
