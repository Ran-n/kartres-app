/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.258189
+ Revised: 	2026/12/24 12:39:19.467251
*/

//! The store in the browser: one `localStorage` key a record, so adding one never rewrites the others. The records the
//! server doesn't have yet are under keys of their own.

use crate::{StoreError, parse_journal};
use kartres_workout::Record;
use web_sys::Storage;

const RECORD: &str = "kartres-record-";
const OUTBOX: &str = "kartres-outbox-";
const ACCOUNT: &str = "kartres-account";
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

    /// Every record kept, in no special order.
    ///
    /// # Errors
    /// [`StoreError::Browser`] when the browser refuses.
    pub fn records(&self) -> Result<Vec<Record>, StoreError> {
        let mut records = parsed(RECORD)?;
        records.extend(parsed(OUTBOX)?);
        Ok(records)
    }

    /// The records the server doesn't have yet, oldest first.
    ///
    /// # Errors
    /// [`StoreError::Browser`] when the browser refuses.
    pub fn outbox(&self) -> Result<Vec<Record>, StoreError> {
        parsed(OUTBOX)
    }

    /// Adds a record made here.
    ///
    /// # Errors
    /// [`StoreError`] when it can't be kept.
    pub fn append(&self, record: &Record) -> Result<(), StoreError> {
        put(OUTBOX, record)
    }

    /// Adds records that came from the server.
    ///
    /// # Errors
    /// [`StoreError`] when they can't be kept.
    pub fn receive(&self, records: &[Record]) -> Result<(), StoreError> {
        records.iter().try_for_each(|record| put(RECORD, record))
    }

    /// Moves records the server now has out of the outbox. A stop half-way leaves one in both places, and a record
    /// kept twice counts once.
    ///
    /// # Errors
    /// [`StoreError`] when they can't be moved.
    pub fn sent(&self, records: &[Record]) -> Result<(), StoreError> {
        for record in records {
            put(RECORD, record)?;
            remove(&format!("{OUTBOX}{}", record.id))?;
        }
        Ok(())
    }

    /// The account signed in, as it was saved, or `None` without one.
    ///
    /// # Errors
    /// [`StoreError::Browser`] when the browser refuses.
    pub fn account(&self) -> Result<Option<String>, StoreError> {
        storage()?.get_item(ACCOUNT).map_err(|_| StoreError::Browser)
    }

    /// Saves the account signed in.
    ///
    /// # Errors
    /// [`StoreError::Browser`] when the browser refuses.
    pub fn save_account(&self, text: &str) -> Result<(), StoreError> {
        storage()?.set_item(ACCOUNT, text).map_err(|_| StoreError::Browser)
    }

    /// Takes the account and every record off the browser. The settings stay.
    ///
    /// # Errors
    /// [`StoreError::Browser`] when the browser refuses.
    pub fn clear(&self) -> Result<(), StoreError> {
        let held = [keys(OUTBOX)?, keys(RECORD)?].concat();
        held.iter().try_for_each(|key| remove(key))?;
        // last: training left behind without it would go to whoever signs in next
        remove(ACCOUNT)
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

/// The keys that begin with `prefix`, sorted: the ids sort by when they were made.
fn keys(prefix: &str) -> Result<Vec<String>, StoreError> {
    let storage = storage()?;
    let count = storage.length().map_err(|_| StoreError::Browser)?;
    let mut keys: Vec<String> = (0..count)
        .filter_map(|i| storage.key(i).ok().flatten())
        .filter(|key| key.starts_with(prefix))
        .collect();
    keys.sort_unstable();
    Ok(keys)
}

fn parsed(prefix: &str) -> Result<Vec<Record>, StoreError> {
    let storage = storage()?;
    let lines: Vec<String> = keys(prefix)?
        .iter()
        .filter_map(|key| storage.get_item(key).ok().flatten())
        .collect();
    Ok(parse_journal(&lines.join("\n")))
}

fn put(prefix: &str, record: &Record) -> Result<(), StoreError> {
    let line = record.to_line()?;
    storage()?
        .set_item(&format!("{prefix}{}", record.id), &line)
        .map_err(|_| StoreError::Browser)
}

fn remove(key: &str) -> Result<(), StoreError> {
    storage()?.remove_item(key).map_err(|_| StoreError::Browser)
}
