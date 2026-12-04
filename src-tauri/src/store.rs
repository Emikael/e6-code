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

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// The data version this app writes. A later slice that changes stored data raises it.
pub const DATA_VERSION: u64 = 1;

/// The folder, beside the stored files, that holds the copies set aside.
pub const SET_ASIDE_FOLDER: &str = "set-aside";

/// What reading a stored file found.
#[derive(Debug, PartialEq)]
pub enum Found<T> {
    /// No file.
    Nothing,
    /// Data of this data version.
    Data(T),
    /// The file wasn't data of this data version, so it was moved, bytes unchanged, to `copy`.
    SetAside { copy: PathBuf },
    /// The file was written by a newer data version. It stays as it is.
    Newer { version: u64 },
    /// The file couldn't be opened or read, or couldn't be set aside. It stays as it is.
    LeftAlone { error: String },
}

/// One stored file, opened for this run of the app.
#[derive(Debug)]
pub struct Store {
    folder: PathBuf,
    name: String,
    can_save: bool,
}

impl Store {
    /// Reads the file `name` in `folder`. Writes nothing, unless the file must be set aside.
    pub fn open<T: DeserializeOwned>(folder: &Path, name: &str) -> (Store, Found<T>) {
        let mut store = Store {
            folder: folder.to_path_buf(),
            name: name.to_owned(),
            can_save: true,
        };
        let found = store.read();
        if matches!(found, Found::Newer { .. } | Found::LeftAlone { .. }) {
            store.can_save = false;
        }
        (store, found)
    }

    fn read<T: DeserializeOwned>(&self) -> Found<T> {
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
        // The version first, read loosely: newer data is left alone whatever else it holds.
        match data_version(&bytes) {
            Some(version) if version > DATA_VERSION => return Found::Newer { version },
            Some(DATA_VERSION) => {
                if let Ok(stored) = serde_json::from_slice::<Stored<T>>(&bytes) {
                    return Found::Data(stored.data);
                }
            }
            _ => {}
        }
        match self.set_aside("unreadable") {
            Ok(copy) => Found::SetAside { copy },
            Err(err) => Found::LeftAlone {
                error: format!("could not set the file aside: {err}"),
            },
        }
    }

    /// Moves the file, bytes unchanged, into the set-aside folder, under the first name `<stem>-<label>-<n><ext>`
    /// that no earlier copy has. A hard link refuses a name that exists, so no copy is ever overwritten.
    fn set_aside(&self, label: &str) -> io::Result<PathBuf> {
        let folder = self.folder.join(SET_ASIDE_FOLDER);
        fs::create_dir_all(&folder)?;
        let (stem, extension) = match self.name.rfind('.') {
            Some(dot) if dot > 0 => self.name.split_at(dot),
            _ => (self.name.as_str(), ""),
        };
        for number in 1.. {
            let copy = folder.join(format!("{stem}-{label}-{number}{extension}"));
            match fs::hard_link(self.path(), &copy) {
                Ok(()) => {
                    fs::remove_file(self.path())?;
                    return Ok(copy);
                }
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        }
        unreachable!("the numbers ran out")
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
        fs::create_dir_all(&self.folder)?;
        write_file(&self.path(), &bytes, at)?;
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

/// The data version in a stored file, if it is a JSON object with a whole number there.
fn data_version(bytes: &[u8]) -> Option<u64> {
    serde_json::from_slice::<serde_json::Value>(bytes)
        .ok()?
        .get("dataVersion")?
        .as_u64()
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

/// Writes `bytes` to the file at `path`, calling `at` at each step.
fn write_file(path: &Path, bytes: &[u8], at: &mut dyn FnMut(Step)) -> io::Result<()> {
    let (first, rest) = bytes.split_at(bytes.len() / 2);
    let mut file = File::create(path)?;
    file.write_all(first)?;
    at(Step::PartWritten);
    file.write_all(rest)?;
    at(Step::Written);
    file.sync_all()?;
    at(Step::Synced);
    at(Step::Replaced);
    Ok(())
}
