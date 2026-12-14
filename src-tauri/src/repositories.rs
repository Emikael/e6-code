//! The repositories the user added (BD-003): their folders in the order they were added, the colour each one got, and
//! which one is open. They are kept in `repositories.json` in the app's data folder (see `store`):
//!
//! ```json
//! {
//!   "dataVersion": 3,
//!   "data": {
//!     "repositories": [{ "path": "/Users/someone/code/factory-app", "colour": "ocean" }],
//!     "open": "/Users/someone/code/factory-app"
//!   }
//! }
//! ```
//!
//! The list never checks the folders: one that is gone stays listed, in place, with its colour.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::folder::position_among;
use crate::store::{Found, Store, Upgrade};
use crate::worktree::Filter;

/// The stored file that holds the repository list.
pub const REPOSITORIES_FILE: &str = "repositories.json";

/// How the list is upgraded from each older data version. The list is new in version 2, and version 3 keeps it as it
/// is.
const REPOSITORY_UPGRADES: &[Upgrade] = &[Upgrade {
    from: 2,
    step: Some,
}];

/// The 8 repository colours of design §5.2, in the order they are given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Colour {
    Ocean,
    Copper,
    Olive,
    Orchid,
    Bronze,
    Teal,
    Rose,
    Cobalt,
}

impl Colour {
    /// Every colour, in the order they are given.
    pub const ORDER: [Colour; 8] = [
        Colour::Ocean,
        Colour::Copper,
        Colour::Olive,
        Colour::Orchid,
        Colour::Bronze,
        Colour::Teal,
        Colour::Rose,
        Colour::Cobalt,
    ];

    /// The colour a repository gets when it is added beside repositories that use `used`: the least used colour, the
    /// first in order among those. While some colour is unused, that is the first unused one.
    pub fn next(used: impl IntoIterator<Item = Colour>) -> Colour {
        let mut uses = [0_usize; 8];
        for colour in used {
            uses[colour as usize] += 1;
        }
        let fewest = uses.iter().min().copied().unwrap_or(0);
        let first = uses.iter().position(|&count| count == fewest).unwrap_or(0);
        Colour::ORDER[first]
    }
}

/// One repository: its folder, as it was added, and its colour, which never changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Repository {
    pub path: PathBuf,
    pub colour: Colour,
}

impl Repository {
    /// The name it is shown under: its folder's name.
    pub fn name(&self) -> String {
        folder_name(&self.path)
    }
}

/// The name a folder is shown under: its last part, or the whole path for `/`.
pub fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// The stored list.
#[derive(Default, Serialize, Deserialize)]
struct Stored {
    repositories: Vec<Repository>,
    /// The folder of the open repository. Anything that names no repository counts as unknown.
    #[serde(default, deserialize_with = "any_path")]
    open: Option<PathBuf>,
}

/// Reads `open` as a path when it is a string, and as unknown otherwise, so a bad value there costs only the open one.
fn any_path<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<PathBuf>, D::Error> {
    Ok(match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::String(path) => Some(PathBuf::from(path)),
        _ => None,
    })
}

/// Why a repository wasn't added: its save failed, or the stored data must not be saved over.
#[derive(Debug)]
pub struct NotSaved(pub String);

impl fmt::Display for NotSaved {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for NotSaved {}

/// What adding a folder did, with where its repository is in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Added {
    /// The folder is added last, and open.
    New(usize),
    /// The list already holds the folder. Nothing changed.
    Held(usize),
}

/// The repository list of this run of the app.
#[derive(Debug)]
pub struct Repositories {
    store: Store,
    list: Vec<Repository>,
    open: Option<usize>,
}

impl Repositories {
    /// Reads the list kept in `folder`. With no list, or one that can't be used, there is no repository. With `fresh`,
    /// a stored list is set aside first.
    pub fn load(folder: &Path, fresh: bool) -> Repositories {
        let (store, found) = if fresh {
            Store::open_fresh::<Stored>(folder, REPOSITORIES_FILE, REPOSITORY_UPGRADES)
        } else {
            Store::open_upgrading::<Stored>(folder, REPOSITORIES_FILE, REPOSITORY_UPGRADES)
        };
        let stored = match found {
            Found::Data(stored) | Found::Upgraded { data: stored, .. } => stored,
            Found::Nothing
            | Found::SetAside { .. }
            | Found::Newer { .. }
            | Found::LeftAlone { .. } => Stored::default(),
        };
        let open = stored
            .open
            .and_then(|open| {
                stored
                    .repositories
                    .iter()
                    .position(|item| item.path == open)
            })
            .or(if stored.repositories.is_empty() {
                None
            } else {
                Some(0)
            });
        Repositories {
            store,
            list: stored.repositories,
            open,
        }
    }

    /// The repositories, in the order they were added.
    pub fn list(&self) -> &[Repository] {
        &self.list
    }

    /// Where the open repository is in the list. `None` only when there is no repository.
    pub fn open(&self) -> Option<usize> {
        self.open
    }

    /// Adds the folder `path` last, with the next colour, and opens it. The new list is saved first: when it can't be,
    /// nothing changes. A folder the list already holds isn't added again, and nothing changes.
    pub fn add(&mut self, path: PathBuf) -> Result<Added, NotSaved> {
        if let Some(index) = self.position_of(&path) {
            return Ok(Added::Held(index));
        }
        let colour = Colour::next(self.list.iter().map(|item| item.colour));
        let mut list = self.list.clone();
        list.push(Repository { path, colour });
        let index = list.len() - 1;
        self.save(&list, Some(index))?;
        self.list = list;
        self.open = Some(index);
        Ok(Added::New(index))
    }

    /// Opens the repository at `index`, and saves that it is open. Returns whether it wrote: not over stored data that
    /// must not be saved over. The repository is open in this run either way.
    pub fn open_at(&mut self, index: usize) -> io::Result<bool> {
        if index >= self.list.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "there is no repository there",
            ));
        }
        self.open = Some(index);
        self.store.save(&stored(&self.list, Some(index)))
    }

    /// Where the repository whose folder is `folder` is in the list: the same path, the same path once symbolic links
    /// are followed, or, while both exist, the same folder on the same disk, whatever letter case named it.
    pub fn position_of(&self, folder: &Path) -> Option<usize> {
        position_among(self.list.iter().map(|item| item.path.as_path()), folder)
    }

    /// Removes the repository of `path`, saved first: when the save fails nothing changes. Its colour is free again.
    /// When it was open, the one after it opens, or the one above when it was last; otherwise the open one stays open.
    /// False, with nothing saved, when the list doesn't hold `path`. Nothing in the folder is read or written.
    pub fn remove(&mut self, path: &Path) -> Result<bool, NotSaved> {
        let Some(index) = self.list.iter().position(|item| item.path == path) else {
            return Ok(false);
        };
        let mut list = self.list.clone();
        list.remove(index);
        let open = match self.open {
            _ if list.is_empty() => None,
            Some(open) if open > index => Some(open - 1),
            Some(open) if open == index => Some(index.min(list.len() - 1)),
            open => open,
        };
        self.save(&list, open)?;
        self.list = list;
        self.open = open;
        Ok(true)
    }

    /// The filters of the repository of `path` that the user said yes to, with their commands. None for a repository
    /// the list doesn't hold.
    pub fn agreed(&self, _path: &Path) -> Vec<Filter> {
        todo!()
    }

    /// Records a yes for `filters` in the repository of `path`, saved first: when the save fails nothing changes.
    /// False, with nothing saved, when the list doesn't hold `path`.
    pub fn agree(&mut self, _path: &Path, _filters: Vec<Filter>) -> Result<bool, NotSaved> {
        todo!()
    }

    fn save(&self, list: &[Repository], open: Option<usize>) -> Result<(), NotSaved> {
        match self.store.save(&stored(list, open)) {
            Ok(true) => Ok(()),
            Ok(false) => Err(NotSaved(
                "the stored repositories can't be saved over: they are from a newer version of E6 Code, or \
                 couldn't be read"
                    .to_owned(),
            )),
            Err(err) => Err(NotSaved(err.to_string())),
        }
    }
}

/// The stored list, borrowed for a save.
#[derive(Serialize)]
struct StoredRef<'a> {
    repositories: &'a [Repository],
    open: Option<&'a PathBuf>,
}

fn stored(list: &[Repository], open: Option<usize>) -> StoredRef<'_> {
    StoredRef {
        repositories: list,
        open: open
            .and_then(|index| list.get(index))
            .map(|item| &item.path),
    }
}
