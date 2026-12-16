//! The two folder lists of a look (BD-009, "Finding a tool"). The searched list is where E6 Code looks for a tool:
//! the shell's list without the entries it skips. The cleaned list is the only one it hands on: the searched list
//! without the folders that another user can change, or whose entry, as written, passes through one.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use super::changeable::{Changeable, Judge, Reader};

/// The folders E6 Code searches for a tool, in order: each a full path after links are followed, each once. It keeps
/// each folder's entry as the list wrote it, and the skipped folders that it left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Searched {
    folders: Vec<PathBuf>,
    written: Vec<PathBuf>,
    skipped: Skipped,
}

/// The folders a tool gets as its `PATH`: the searched folders that no other user can change, judged from `/` down,
/// and whose entries no other user can point elsewhere. It keeps why each other searched folder was left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cleaned {
    folders: Vec<PathBuf>,
    left_out: Vec<(PathBuf, Changeable)>,
}

/// The folders that nothing E6 Code starts may come from: the added repositories, their worktrees, and E6 Code's own
/// folders, each by its path, its real path, and its device and file number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Skipped {
    paths: Vec<PathBuf>,
    same: Vec<(u64, u64)>,
}

impl Skipped {
    pub fn new(folders: &[PathBuf], reader: &dyn Reader) -> Skipped {
        let paths: Vec<PathBuf> = folders
            .iter()
            .flat_map(|folder| [Some(folder.clone()), reader.real(folder).ok()])
            .flatten()
            .collect();
        let same = paths.iter().filter_map(|folder| identity(folder)).collect();
        Skipped { paths, same }
    }

    /// Whether `path` is one of the folders or lies inside one, by path or by the device and file number of the path
    /// or of a folder above it.
    pub fn holds(&self, path: &Path) -> bool {
        self.paths.iter().any(|folder| inside(path, folder))
            || path
                .ancestors()
                .filter_map(identity)
                .any(|found| self.same.contains(&found))
    }
}

impl Searched {
    /// The folders of `list`, a `PATH`-style list, without the entries that are empty or not full paths, that can't be
    /// followed, that lie inside one of `skipped` (an added repository, a worktree, or a folder of E6 Code's own) by
    /// path or by device and file number, or whose path holds a colon, as the `PATH` that a tool gets would split it
    /// into two folders.
    pub fn new(list: &OsStr, skipped: &Skipped, reader: &dyn Reader) -> Searched {
        let mut folders: Vec<PathBuf> = Vec::new();
        let mut written = Vec::new();
        for entry in std::env::split_paths(list) {
            if !entry.is_absolute() || skipped.holds(&entry) {
                continue;
            }
            let Ok(real) = reader.real(&entry) else {
                continue;
            };
            if skipped.holds(&real) || holds_colon(&real) || folders.contains(&real) {
                continue;
            }
            folders.push(real);
            written.push(entry);
        }
        Searched {
            folders,
            written,
            skipped: skipped.clone(),
        }
    }

    pub fn folders(&self) -> &[PathBuf] {
        &self.folders
    }

    /// The skipped folders that the list was made without.
    pub fn skipped(&self) -> &Skipped {
        &self.skipped
    }

    /// The same folders without those that lie inside one of `skipped`, which replaces the skipped folders of the list,
    /// as the repositories may have changed since the list was made.
    pub fn without(&self, skipped: Skipped) -> Searched {
        let (folders, written) = self
            .folders
            .iter()
            .zip(&self.written)
            .filter(|(folder, _)| !skipped.holds(folder))
            .map(|(folder, entry)| (folder.clone(), entry.clone()))
            .unzip();
        Searched {
            folders,
            written,
            skipped,
        }
    }

    /// The searched folders that no other user can change, judged now, nor the folders of their entries as written: a
    /// link there could be pointed somewhere else (BD-009, "Programs that another user can change"). Each part of an
    /// entry is judged, link or not, as the real path of each is judged from `/` down.
    pub fn cleaned(&self, judge: &Judge) -> Cleaned {
        let mut cleaned = Cleaned::default();
        for (folder, entry) in self.folders.iter().zip(&self.written) {
            let found = entry
                .ancestors()
                .skip(1)
                .try_for_each(|above| judge.judge(above).map(drop))
                .and_then(|()| judge.judge(folder).map(drop));
            match found {
                Ok(()) => cleaned.folders.push(folder.clone()),
                Err(why) => cleaned.left_out.push((folder.clone(), why)),
            }
        }
        cleaned
    }
}

impl Cleaned {
    pub fn folders(&self) -> &[PathBuf] {
        &self.folders
    }

    /// Why the searched folder `folder` was left out, when it was.
    pub fn left_out(&self, folder: &Path) -> Option<&Changeable> {
        self.left_out
            .iter()
            .find(|(left, _)| left == folder)
            .map(|(_, why)| why)
    }

    /// The list as a `PATH` value.
    pub fn to_path(&self) -> OsString {
        let mut path = OsString::new();
        for (index, folder) in self.folders.iter().enumerate() {
            if index > 0 {
                path.push(":");
            }
            path.push(folder);
        }
        path
    }
}

/// The device and file number of the folder at `path`, which name it whatever path leads there: macOS shows the data
/// volume at `/System/Volumes/Data` too, without a link.
fn identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.dev(), meta.ino()))
}

fn holds_colon(path: &Path) -> bool {
    path.as_os_str().as_encoded_bytes().contains(&b':')
}

/// Whether `path` is `folder` or lies inside it, part by part.
pub fn inside(path: &Path, folder: &Path) -> bool {
    path.starts_with(folder)
}

#[cfg(test)]
mod tests {
    use super::{Cleaned, Searched, Skipped};
    use crate::coding_tools::changeable::Judge;
    use crate::coding_tools::mac::Users;
    use crate::coding_tools::testing::{Below, Folder};
    use std::ffi::OsString;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::PathBuf;

    fn list(folders: &[&str]) -> OsString {
        OsString::from(folders.join(":"))
    }

    #[test]
    fn the_searched_list_skips_empty_partial_missing_repeated_and_skipped_entries() {
        let top = Folder::new("searched");
        let [bin, tools, repo, own] = ["bin", "tools", "repo", "own"].map(|name| top.folder(name));
        std::fs::create_dir(repo.join("bin")).unwrap();
        symlink(&tools, top.path().join("tools-link")).unwrap();
        let path = |folder: &PathBuf| folder.to_str().unwrap().to_owned();
        let entries = [
            String::new(),
            path(&bin),
            ".".to_owned(),
            "relative/bin".to_owned(),
            path(&repo.join("bin")),
            path(&repo),
            path(&own),
            path(&top.path().join("missing")),
            path(&top.path().join("tools-link")),
            path(&bin),
            path(&tools),
        ];
        let entries: Vec<&str> = entries.iter().map(String::as_str).collect();
        let searched = Searched::new(
            &list(&entries),
            &Skipped::new(&[repo.clone(), own.clone()], &Below::new(top.path())),
            &Below::new(top.path()),
        );
        assert_eq!(searched.folders(), [bin, tools]);
    }

    #[test]
    fn a_link_into_a_skipped_folder_is_skipped_too() {
        let top = Folder::new("searched-link");
        let repo = top.folder("repo");
        std::fs::create_dir(repo.join("bin")).unwrap();
        symlink(repo.join("bin"), top.path().join("innocent")).unwrap();
        let entry = top.path().join("innocent");
        let searched = Searched::new(
            &list(&[entry.to_str().unwrap()]),
            &Skipped::new(&[repo], &Below::new(top.path())),
            &Below::new(top.path()),
        );
        assert_eq!(searched.folders(), [] as [PathBuf; 0]);
    }

    #[test]
    fn a_skipped_folder_named_by_another_path_to_the_same_folder_is_skipped_too() {
        let top = Folder::new("searched-same");
        let repo = top.folder("repo");
        let bin = top.folder("repo/bin");
        // macOS shows the data volume at both paths, and neither is a link.
        let data = PathBuf::from(format!("/System/Volumes/Data{}", bin.display()));
        assert_eq!(std::fs::canonicalize(&data).unwrap(), data);
        let searched = Searched::new(
            &list(&[data.to_str().unwrap()]),
            &Skipped::new(&[repo], &Below::new(top.path())),
            &Below::new(top.path()),
        );
        assert_eq!(searched.folders(), [] as [PathBuf; 0]);
    }

    #[test]
    fn the_cleaned_list_leaves_out_folders_others_can_change_and_safe_folders_under_them() {
        let top = Folder::new("cleaned");
        let [safe, shared, under] = ["safe", "shared", "shared/under"].map(|name| top.folder(name));
        std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o777)).unwrap();
        let reader = Below::new(top.path());
        let entries = [&shared, &under, &safe].map(|folder| folder.to_str().unwrap().to_owned());
        let entries: Vec<&str> = entries.iter().map(String::as_str).collect();
        let searched = Searched::new(&list(&entries), &Skipped::default(), &reader);
        assert_eq!(
            searched.folders(),
            [shared.clone(), under.clone(), safe.clone()]
        );
        let users = Users::this_mac();
        // SAFETY: getuid can't fail.
        let user = unsafe { libc::getuid() };
        let judge = Judge {
            user,
            accounts: &users,
            reader: &reader,
        };
        let cleaned = searched.cleaned(&judge);
        assert_eq!(cleaned.folders(), std::slice::from_ref(&safe));
        assert_eq!(cleaned.to_path(), safe.as_os_str());

        // Judged again each time, without a new list.
        std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(searched.cleaned(&judge).folders(), [shared, under, safe]);
    }

    #[test]
    fn a_folder_whose_path_holds_a_colon_is_left_out_as_it_would_split_into_two_folders() {
        let top = Folder::new("colon");
        let [_, shared] = ["x", "shared"].map(|name| top.folder(name));
        std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o777)).unwrap();
        // ".../x:/.../shared" would split into ".../x", which is safe, and ".../shared", which isn't.
        let colon = top.folder(&format!("x:{}", shared.display()));
        let link = top.path().join("link");
        symlink(&colon, &link).unwrap();
        let reader = Below::new(top.path());
        let searched = Searched::new(
            &list(&[link.to_str().unwrap()]),
            &Skipped::default(),
            &reader,
        );
        let users = Users::this_mac();
        let judge = Judge {
            // SAFETY: getuid can't fail.
            user: unsafe { libc::getuid() },
            accounts: &users,
            reader: &reader,
        };
        assert_eq!(searched.folders(), [] as [PathBuf; 0]);
        assert_eq!(searched.cleaned(&judge).to_path(), "");
    }

    #[test]
    fn a_cleaned_list_joins_its_folders_with_colons() {
        let cleaned = Cleaned {
            folders: vec![PathBuf::from("/a/bin"), PathBuf::from("/b")],
            left_out: Vec::new(),
        };
        assert_eq!(cleaned.to_path(), "/a/bin:/b");
        assert_eq!(Cleaned::default().to_path(), "");
    }
}
