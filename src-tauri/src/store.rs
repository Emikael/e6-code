//! Stored data: one JSON file for each kind of data, in a folder the caller names (the app's own data folder).
//!
//! A file holds the data version that wrote it and the data:
//!
//! ```json
//! {
//!   "dataVersion": 1,
//!   "data": { ... }
//! }
//! ```
//!
//! Reading never changes data it can't use. Unreadable data is moved, bytes unchanged, to a `set-aside` folder beside
//! the file, under a name no earlier copy has. Data from a newer data version, and a file that can't be opened, are
//! left where they are, and nothing is saved over them.
//!
//! Data from an older data version is upgraded when it is read, by the steps the caller gives for that file, one data
//! version at a time. A copy of the file as it was goes into the `set-aside` folder first, then the upgraded data is
//! saved under this data version. When that save fails, the older file stays, and the next start upgrades it again
//! with the same copy. Older data that can't be copied is left where it is; older data the steps can't upgrade is
//! unreadable.
//!
//! The data version is read on its own, before the data. A file is from a newer data version when it is one JSON
//! object whose `dataVersion` gives a version above this one (see `VersionNumber`), whatever its other values hold:
//! they are skipped, not read. A file that isn't JSON, cut short for example, is unreadable.
//!
//! A save is all or nothing: it writes the new bytes to a file of its own beside the stored one, syncs them to the
//! disk, and renames that file over the stored one. A save stopped at any point leaves the old file or the new one,
//! whole. Two saves at once, even from two copies of the app, write two files: the last rename wins, and the stored
//! file always holds one whole save. A file that a stopped save left is removed at a later start, once the process
//! that wrote it has ended.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use serde::de::{DeserializeOwned, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Serialize};

use crate::one_copy::Pid;

#[cfg(test)]
mod tests;

/// The data version this app writes. A later slice that changes stored data raises it, and gives each stored file a
/// step from the version before.
///
/// - 1: BD-001, the window's place.
/// - 2: BD-003, the repository list. The window's place is unchanged.
/// - 3: BD-005, the theme choice. The window's place and the repository list are unchanged.
/// - 4: BD-010, the agents. The window's place, the repository list and the theme choice are unchanged.
pub const DATA_VERSION: u64 = 4;

/// The folder, beside the stored files, that holds the copies set aside.
pub const SET_ASIDE_FOLDER: &str = "set-aside";

/// What reading a stored file found.
#[derive(Debug, PartialEq)]
pub enum Found<T> {
    /// No file.
    Nothing,
    /// Data of this data version.
    Data(T),
    /// Data of an older data version, upgraded to this one, and saved when the save works. `copy` holds the file as it
    /// was.
    Upgraded { data: T, from: u64, copy: PathBuf },
    /// The file was moved, bytes unchanged, to `copy`: it wasn't data of this data version, or the run started fresh.
    SetAside { copy: PathBuf },
    /// The file was written by a newer data version. It stays as it is.
    Newer { version: u64 },
    /// The file couldn't be opened or read, or couldn't be set aside. It stays as it is.
    LeftAlone { error: String },
}

/// One step of an upgrade: it turns the data of data version `from` into the data of the next version, or finds that
/// it can't.
#[derive(Clone, Copy, Debug)]
pub struct Upgrade {
    pub from: u64,
    pub step: fn(serde_json::Value) -> Option<serde_json::Value>,
}

/// One stored file, opened for this run of the app.
#[derive(Debug)]
pub struct Store {
    folder: PathBuf,
    name: String,
    can_save: bool,
    /// Held during a save, so saves through one store take turns and the last one called wins.
    saving: Mutex<()>,
}

impl Store {
    /// Reads the file `name` in `folder`, a file with no older data version to upgrade. Writes nothing, unless the
    /// file must be set aside or a stopped save left a file to remove.
    pub fn open<T: DeserializeOwned + Serialize>(folder: &Path, name: &str) -> (Store, Found<T>) {
        Store::open_upgrading(folder, name, &[])
    }

    /// Reads the file `name` in `folder`, upgrading older data with `upgrades`. Writes nothing, unless the data is
    /// upgraded, the file must be set aside, or a stopped save left a file to remove.
    pub fn open_upgrading<T: DeserializeOwned + Serialize>(
        folder: &Path,
        name: &str,
        upgrades: &[Upgrade],
    ) -> (Store, Found<T>) {
        let mut store = Store {
            folder: folder.to_path_buf(),
            name: name.to_owned(),
            can_save: true,
            saving: Mutex::new(()),
        };
        let found = store.read(upgrades);
        if matches!(found, Found::Newer { .. } | Found::LeftAlone { .. }) {
            store.can_save = false;
        } else {
            store.remove_ended_saves();
        }
        (store, found)
    }

    /// Reads like `open_upgrading`, then sets the data aside, so the run starts with none. Data from a newer data
    /// version, and a file that can't be read, stay where they are, and nothing is saved over them.
    pub fn open_fresh<T: DeserializeOwned + Serialize>(
        folder: &Path,
        name: &str,
        upgrades: &[Upgrade],
    ) -> (Store, Found<T>) {
        let (mut store, found) = Store::open_upgrading(folder, name, upgrades);
        let found = match found {
            Found::Data(_) | Found::Upgraded { .. } => match store.set_aside("fresh-start") {
                Ok(copy) => Found::SetAside { copy },
                Err(err) => {
                    store.can_save = false;
                    Found::LeftAlone {
                        error: format!("could not set the file aside: {err}"),
                    }
                }
            },
            other => other,
        };
        (store, found)
    }

    fn read<T: DeserializeOwned + Serialize>(&self, upgrades: &[Upgrade]) -> Found<T> {
        let path = self.path();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Found::Nothing,
            Err(err) => {
                return Found::LeftAlone {
                    error: err.to_string(),
                };
            }
        };
        // The version first, on its own: newer data is left alone whatever its data holds.
        match data_version(&bytes) {
            Some(version) if version > DATA_VERSION => return Found::Newer { version },
            Some(DATA_VERSION) => {
                if let Ok(stored) = serde_json::from_slice::<Stored<T>>(&bytes) {
                    return Found::Data(stored.data);
                }
            }
            Some(from) => {
                if let Some(data) = upgrade(&bytes, from, upgrades) {
                    return self.keep_upgraded(data, from);
                }
            }
            None => {}
        }
        match self.set_aside("unreadable") {
            Ok(copy) => Found::SetAside { copy },
            Err(err) => Found::LeftAlone {
                error: format!("could not set the file aside: {err}"),
            },
        }
    }

    /// Keeps a copy of the older file as it was, then saves `data`, its upgrade, under this data version. Without a
    /// copy the file is left alone. A save that fails is not an error: this run still has the upgraded data, and the
    /// older file stays, so the next start upgrades it again and keeps the same copy (see `copy_aside`).
    fn keep_upgraded<T: Serialize>(&self, data: T, from: u64) -> Found<T> {
        match self.copy_aside(&format!("version-{from}")) {
            Ok(copy) => {
                if let Err(err) = self.save(&data) {
                    eprintln!("E6 Code could not save the upgraded {}: {err}", self.name);
                }
                Found::Upgraded { data, from, copy }
            }
            Err(err) => Found::LeftAlone {
                error: format!("could not keep a copy of the data to upgrade: {err}"),
            },
        }
    }

    /// Moves the file, bytes unchanged, into the set-aside folder (see `copy_aside`).
    fn set_aside(&self, label: &str) -> io::Result<PathBuf> {
        let copy = self.copy_aside(label)?;
        fs::remove_file(self.path())?;
        Ok(copy)
    }

    /// Links the file, bytes unchanged, into the set-aside folder, under the first name `<stem>-<label>-<n><ext>` that
    /// no earlier copy has. A hard link refuses a name that exists, so no copy is ever overwritten. A save replaces the
    /// stored file with a new one, so it never changes the copy. An earlier copy under such a name that is still this
    /// very file, the same file number on the same disk, is the copy: the file hasn't changed since it was made.
    fn copy_aside(&self, label: &str) -> io::Result<PathBuf> {
        let folder = self.folder.join(SET_ASIDE_FOLDER);
        fs::create_dir_all(&folder)?;
        let (stem, extension) = match self.name.rfind('.') {
            Some(dot) if dot > 0 => self.name.split_at(dot),
            _ => (self.name.as_str(), ""),
        };
        for number in 1.. {
            let copy = folder.join(format!("{stem}-{label}-{number}{extension}"));
            match fs::hard_link(self.path(), &copy) {
                Ok(()) => return Ok(copy),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
                    if same_file(&self.path(), &copy) {
                        return Ok(copy);
                    }
                }
                Err(err) => return Err(err),
            }
        }
        unreachable!("the numbers ran out")
    }

    /// Removes the files that saves stopped part way left, `.<name>.<process id>-<n>.saving`, once the process that
    /// wrote each has ended. A file of a process still running may be in use, so it stays, and so does any other name.
    /// Errors are ignored: a file left here takes only space.
    fn remove_ended_saves(&self) {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let writer = file_name
                .to_str()
                .and_then(|file_name| saving_process(&self.name, file_name));
            if writer.is_some_and(Pid::has_ended) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    /// Whether `save` writes. It doesn't when the file holds newer data, or when it was left alone.
    pub fn can_save(&self) -> bool {
        self.can_save
    }

    /// The path of the stored file.
    pub fn path(&self) -> PathBuf {
        self.folder.join(&self.name)
    }

    /// Saves `data` with this data version, creating the folder if needed. Returns whether it wrote.
    pub fn save<T: Serialize>(&self, data: &T) -> io::Result<bool> {
        self.save_with(data, &mut |_| {})
    }

    /// Saves like `save`, calling `at` at each step of the save.
    fn save_with<T: Serialize>(&self, data: &T, at: &mut dyn FnMut(Step)) -> io::Result<bool> {
        if !self.can_save {
            return Ok(false);
        }
        let mut bytes = serde_json::to_vec_pretty(&Stored {
            data_version: DATA_VERSION,
            data,
        })?;
        bytes.push(b'\n');
        let _saving = self.saving.lock().unwrap_or_else(PoisonError::into_inner);
        fs::create_dir_all(&self.folder)?;
        if let Synced::FolderSyncFailed(err) = write_file(&self.folder, &self.name, &bytes, at)? {
            eprintln!(
                "E6 Code saved {} but could not sync its folder: {err}",
                self.name
            );
        }
        Ok(true)
    }
}

/// A stored file: the data version that wrote it, then the data.
#[derive(Serialize, Deserialize)]
struct Stored<T> {
    #[serde(rename = "dataVersion")]
    data_version: u64,
    data: T,
}

/// The data of an older file, `bytes` of data version `from`, upgraded one data version at a time to this one. `None`
/// when a step is missing or refuses, or when the result isn't data of this version.
fn upgrade<T: DeserializeOwned>(bytes: &[u8], from: u64, upgrades: &[Upgrade]) -> Option<T> {
    let mut data = serde_json::from_slice::<Stored<serde_json::Value>>(bytes)
        .ok()?
        .data;
    for version in from..DATA_VERSION {
        let upgrade = upgrades.iter().find(|upgrade| upgrade.from == version)?;
        data = (upgrade.step)(data)?;
    }
    serde_json::from_value(data).ok()
}

/// The data version a stored file gives, read on its own. `None` when the bytes aren't one JSON object, when a
/// `dataVersion` value can't be read, or when none gives a version (see `VersionNumber`).
fn data_version(bytes: &[u8]) -> Option<u64> {
    serde_json::from_slice::<TopLevel>(bytes).ok()?.version
}

/// The top level of a stored file, as far as the version goes: the other values are skipped, not read, so numbers
/// out of range and deep nesting there don't matter. When `dataVersion` is given more than once, the largest version
/// among the values counts, and a value that gives no version is passed over; a value that can't be read fails the
/// whole file.
struct TopLevel {
    version: Option<u64>,
}

impl<'de> Deserialize<'de> for TopLevel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<TopLevel, D::Error> {
        deserializer.deserialize_map(TopLevelVisitor)
    }
}

struct TopLevelVisitor;

impl<'de> Visitor<'de> for TopLevelVisitor {
    type Value = TopLevel;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<TopLevel, A::Error> {
        let mut version = None;
        while let Some(key) = map.next_key::<String>()? {
            if key == "dataVersion" {
                let VersionNumber(this) = map.next_value()?;
                version = version.max(this);
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(TopLevel { version })
    }
}

/// One `dataVersion` value. A whole number written without a fraction or an exponent, up to `u64::MAX`, arrives as an
/// integer: `Some` from 0 up, `None` below 0. Any other number arrives as a float: `Some(u64::MAX)` when it is a whole
/// number of 2^64 or more, `None` otherwise, `2.0` included. A value that isn't a number, or a number beyond a float's
/// range, fails to read.
struct VersionNumber(Option<u64>);

/// 2 to the 64th, the first whole number a `u64` can't hold.
const BEYOND_U64: f64 = 18_446_744_073_709_551_616.0;

impl<'de> Deserialize<'de> for VersionNumber {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<VersionNumber, D::Error> {
        deserializer.deserialize_any(VersionNumberVisitor)
    }
}

struct VersionNumberVisitor;

impl Visitor<'_> for VersionNumberVisitor {
    type Value = VersionNumber;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a number")
    }

    fn visit_u64<E>(self, number: u64) -> Result<VersionNumber, E> {
        Ok(VersionNumber(Some(number)))
    }

    fn visit_i64<E>(self, number: i64) -> Result<VersionNumber, E> {
        Ok(VersionNumber(u64::try_from(number).ok()))
    }

    /// Numbers written with a fraction or an exponent, and whole numbers no integer type holds, arrive as floats.
    fn visit_f64<E>(self, number: f64) -> Result<VersionNumber, E> {
        let too_large = number.fract() == 0.0 && number >= BEYOND_U64;
        Ok(VersionNumber(too_large.then_some(u64::MAX)))
    }
}

/// The points a save passes, in order. Tests stop a save at each one.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Part of the bytes is written.
    PartWritten,
    /// All the bytes are written.
    Written,
    /// The bytes are on disk.
    Synced,
    /// The file holds the new data.
    Replaced,
}

/// Whether `one` and `other` are the same file: the same file number on the same disk.
fn same_file(one: &Path, other: &Path) -> bool {
    let identity = |path: &Path| {
        fs::symlink_metadata(path)
            .ok()
            .map(|metadata| (metadata.dev(), metadata.ino()))
    };
    identity(one).is_some_and(|found| identity(other) == Some(found))
}

/// Makes the file `name` in `folder` hold `bytes`, all or nothing, calling `at` at each step.
///
/// The bytes go first to a new file in the same folder, named for this process and this save, and are synced to the
/// disk. A rename then puts that file in place of the old one in a single step, and syncing the folder records the
/// rename on the disk. If the save fails before the rename, its file is removed.
///
/// The folder is opened before anything is written, so a folder that takes new files but can't be read fails the
/// save with the old file in place. Once the rename is done the file holds the new data: a failed sync of the folder
/// after it is told, not returned as an error.
fn write_file(
    folder: &Path,
    name: &str,
    bytes: &[u8],
    at: &mut dyn FnMut(Step),
) -> io::Result<Synced> {
    let folder_file = File::open(folder)?;
    let (saving, file) = create_saving_file(folder, name)?;
    let replaced = fill(file, bytes, at).and_then(|()| fs::rename(&saving, folder.join(name)));
    if let Err(err) = replaced {
        let _ = fs::remove_file(&saving);
        return Err(err);
    }
    at(Step::Replaced);
    Ok(match folder_file.sync_all() {
        Ok(()) => Synced::Yes,
        Err(err) => Synced::FolderSyncFailed(err),
    })
}

/// Whether a save that replaced the file also recorded the rename on the disk.
enum Synced {
    Yes,
    FolderSyncFailed(io::Error),
}

/// Writes `bytes` to `file` and syncs them to the disk.
fn fill(mut file: File, bytes: &[u8], at: &mut dyn FnMut(Step)) -> io::Result<()> {
    let (first, rest) = bytes.split_at(bytes.len() / 2);
    file.write_all(first)?;
    at(Step::PartWritten);
    file.write_all(rest)?;
    at(Step::Written);
    file.sync_all()?;
    drop(file);
    at(Step::Synced);
    Ok(())
}

/// Counts this process's saves, so each one names its file differently.
static SAVES: AtomicU64 = AtomicU64::new(0);

/// Creates the file one save writes, `.<name>.<process id>-<n>.saving`, under a name no file has.
fn create_saving_file(folder: &Path, name: &str) -> io::Result<(PathBuf, File)> {
    loop {
        let number = SAVES.fetch_add(1, Ordering::Relaxed);
        let path = folder.join(format!(".{name}.{}-{number}.saving", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
}

/// The process that wrote `file_name`, if it is the name of a file a save of `name` writes.
fn saving_process(name: &str, file_name: &str) -> Option<Pid> {
    let middle = file_name
        .strip_prefix('.')?
        .strip_prefix(name)?
        .strip_prefix('.')?
        .strip_suffix(".saving")?;
    let (id, number) = middle.split_once('-')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(id) || !digits(number) {
        return None;
    }
    Pid::new(id.parse().ok()?)
}
