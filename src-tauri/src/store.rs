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

use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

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
        let _ = (folder, name);
        todo!("read the stored file")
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
        let _ = data;
        todo!("save the data")
    }
}
