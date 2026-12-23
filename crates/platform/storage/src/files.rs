/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.332485
+ Revised: 	2026/12/23 07:49:42.332485
*/

//! The store as files: `journal.jsonl` and `settings.json` in the app's data folder.

use crate::{StoreError, parse_journal};
use kartres_workout::Record;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

/// The device's store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// The store in the app's own data folder.
    ///
    /// # Errors
    /// [`StoreError`] when there is no such folder or it can't be made.
    pub fn open() -> Result<Self, StoreError> {
        Self::open_in(kartres_paths::data_dir()?)
    }

    /// The store in `dir`, made when missing.
    ///
    /// # Errors
    /// [`StoreError::Io`] when the folder can't be made.
    pub fn open_in(dir: PathBuf) -> Result<Self, StoreError> {
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    /// Every record kept, oldest first.
    ///
    /// # Errors
    /// [`StoreError::Io`] when the journal exists and can't be read.
    pub fn records(&self) -> Result<Vec<Record>, StoreError> {
        Ok(read(self.dir.join("journal.jsonl"))?.map_or_else(Vec::new, |text| parse_journal(&text)))
    }

    /// Adds a record, on the disk when this returns. It starts on a line of its own even after a write cut short.
    ///
    /// # Errors
    /// [`StoreError`] when it can't be written.
    pub fn append(&self, record: &Record) -> Result<(), StoreError> {
        let path = self.dir.join("journal.jsonl");
        let torn = fs::read(&path).is_ok_and(|bytes| bytes.last().is_some_and(|&b| b != b'\n'));
        let line = format!("{}{}\n", if torn { "\n" } else { "" }, record.to_line()?);
        let mut file = OpenOptions::new().create(true).append(true).open(path)?;
        file.write_all(line.as_bytes())?;
        file.sync_data()?;
        Ok(())
    }

    /// The settings as they were saved, or `None` the first time.
    ///
    /// # Errors
    /// [`StoreError::Io`] when they exist and can't be read.
    pub fn settings(&self) -> Result<Option<String>, StoreError> {
        Ok(read(self.dir.join("settings.json"))?)
    }

    /// Saves the settings, whole or not at all.
    ///
    /// # Errors
    /// [`StoreError::Io`] when they can't be written.
    pub fn save_settings(&self, text: &str) -> Result<(), StoreError> {
        let fresh = self.dir.join("settings.json.new");
        fs::write(&fresh, text)?;
        fs::rename(fresh, self.dir.join("settings.json"))?;
        Ok(())
    }
}

fn read(path: PathBuf) -> std::io::Result<Option<String>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::new_record;
    use kartres_workout::{Day, Event};

    #[test]
    fn records_and_settings_come_back() {
        let dir = tempfile::tempdir().expect("a folder");
        let store = Store::open_in(dir.path().join("data")).expect("a store");
        assert!(store.records().expect("no journal yet").is_empty());
        assert_eq!(store.settings().expect("no settings yet"), None);
        let kept = [
            new_record(1, Event::Started { day: Day::Push }),
            new_record(2, Event::Ended),
        ];
        for record in &kept {
            store.append(record).expect("kept");
        }
        store.save_settings("{}").expect("saved");
        store.save_settings("{\"a\":1}").expect("saved again");
        assert_eq!(store.records().expect("a journal"), kept);
        assert_eq!(store.settings().expect("settings").as_deref(), Some("{\"a\":1}"));
    }

    #[test]
    fn a_write_cut_short_costs_only_its_own_line() {
        let dir = tempfile::tempdir().expect("a folder");
        let store = Store::open_in(dir.path().into()).expect("a store");
        let first = new_record(1, Event::Started { day: Day::Legs });
        store.append(&first).expect("kept");
        let mut file = OpenOptions::new()
            .append(true)
            .open(dir.path().join("journal.jsonl"))
            .expect("the journal");
        file.write_all(b"{\"id\":\"torn").expect("half a line");
        let second = new_record(2, Event::Ended);
        store.append(&second).expect("kept");
        assert_eq!(store.records().expect("a journal"), [first, second]);
    }

    #[test]
    fn ids_are_unique() {
        assert_ne!(new_record(1, Event::Ended).id, new_record(1, Event::Ended).id);
    }
}
