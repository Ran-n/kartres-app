/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.258189
+ Revised: 	2026/12/23 07:49:42.258189
*/

//! The store in the browser: one `localStorage` key a record, so adding one never rewrites the others.

use crate::{StoreError, parse_journal};
use kartres_workout::Record;
use web_sys::Storage;

const RECORD: &str = "kartres-record-";
const SETTINGS: &str = "kartres-settings";

/// The browser's store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store;

fn storage() -> Result<Storage, StoreError> {
    let window = web_sys::window().ok_or(StoreError::Browser)?;
    window.local_storage().ok().flatten().ok_or(StoreError::Browser)
}

impl Store {
    /// The store of this site.
    ///
    /// # Errors
    /// [`StoreError::Browser`] when the browser has none to give.
    pub fn open() -> Result<Self, StoreError> {
        storage().map(|_| Self)
    }

    /// Every record kept, oldest first: the ids sort by when they were made.
    ///
    /// # Errors
    /// [`StoreError::Browser`] when the browser refuses.
    pub fn records(&self) -> Result<Vec<Record>, StoreError> {
        let storage = storage()?;
        let count = storage.length().map_err(|_| StoreError::Browser)?;
        let mut keys: Vec<String> = (0..count)
            .filter_map(|i| storage.key(i).ok().flatten())
            .filter(|key| key.starts_with(RECORD))
            .collect();
        keys.sort_unstable();
        let lines: Vec<String> = keys
            .iter()
            .filter_map(|key| storage.get_item(key).ok().flatten())
            .collect();
        Ok(parse_journal(&lines.join("\n")))
    }

    /// Adds a record.
    ///
    /// # Errors
    /// [`StoreError`] when it can't be kept.
    pub fn append(&self, record: &Record) -> Result<(), StoreError> {
        let line = record.to_line()?;
        storage()?
            .set_item(&format!("{RECORD}{}", record.id), &line)
            .map_err(|_| StoreError::Browser)
    }

    /// The settings as they were saved, or `None` the first time.
    ///
    /// # Errors
    /// [`StoreError::Browser`] when the browser refuses.
    pub fn settings(&self) -> Result<Option<String>, StoreError> {
        storage()?.get_item(SETTINGS).map_err(|_| StoreError::Browser)
    }

    /// Saves the settings.
    ///
    /// # Errors
    /// [`StoreError::Browser`] when the browser refuses.
    pub fn save_settings(&self, text: &str) -> Result<(), StoreError> {
        storage()?.set_item(SETTINGS, text).map_err(|_| StoreError::Browser)
    }
}
