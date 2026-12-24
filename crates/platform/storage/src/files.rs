/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.332485
+ Revised: 	2026/12/24 12:39:19.690685
*/

//! The store as files in the app's data folder: `journal.jsonl` for the records the server has, `outbox.jsonl` for the
//! ones it doesn't, `account.json` and `settings.json`.

use crate::{StoreError, parse_journal};
use kartres_workout::Record;
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

const JOURNAL: &str = "journal.jsonl";
const OUTBOX: &str = "outbox.jsonl";
const ACCOUNT: &str = "account.json";
const SETTINGS: &str = "settings.json";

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

    /// Every record kept, in no special order.
    ///
    /// # Errors
    /// [`StoreError::Io`] when they exist and can't be read.
    pub fn records(&self) -> Result<Vec<Record>, StoreError> {
        let mut records = self.parsed(JOURNAL)?;
        records.extend(self.parsed(OUTBOX)?);
        Ok(records)
    }

    /// The records the server doesn't have yet, oldest first.
    ///
    /// # Errors
    /// [`StoreError::Io`] when they exist and can't be read.
    pub fn outbox(&self) -> Result<Vec<Record>, StoreError> {
        self.parsed(OUTBOX)
    }

    /// Adds a record made here, on the disk when this returns.
    ///
    /// # Errors
    /// [`StoreError`] when it can't be written.
    pub fn append(&self, record: &Record) -> Result<(), StoreError> {
        let _lock = self.lock()?;
        add_lines(&self.dir.join(OUTBOX), std::slice::from_ref(record))
    }

    /// Adds records that came from the server.
    ///
    /// # Errors
    /// [`StoreError`] when they can't be written.
    pub fn receive(&self, records: &[Record]) -> Result<(), StoreError> {
        let _lock = self.lock()?;
        add_lines(&self.dir.join(JOURNAL), records)
    }

    /// Moves records the server now has out of the outbox. A stop half-way leaves some in both places, and a record
    /// kept twice counts once.
    ///
    /// # Errors
    /// [`StoreError`] when they can't be moved.
    pub fn sent(&self, records: &[Record]) -> Result<(), StoreError> {
        let _lock = self.lock()?;
        add_lines(&self.dir.join(JOURNAL), records)?;
        let ids: HashSet<&str> = records.iter().map(|r| r.id.as_str()).collect();
        let left = self
            .parsed(OUTBOX)?
            .into_iter()
            .filter(|r| !ids.contains(r.id.as_str()));
        let lines = left
            .map(|r| r.to_line().map(|line| line + "\n"))
            .collect::<Result<String, _>>()?;
        self.replace(OUTBOX, &lines)
    }

    /// The account signed in, as it was saved, or `None` without one.
    ///
    /// # Errors
    /// [`StoreError::Io`] when it exists and can't be read.
    pub fn account(&self) -> Result<Option<String>, StoreError> {
        Ok(read(&self.dir.join(ACCOUNT))?)
    }

    /// Saves the account signed in, whole or not at all.
    ///
    /// # Errors
    /// [`StoreError::Io`] when it can't be written.
    pub fn save_account(&self, text: &str) -> Result<(), StoreError> {
        self.replace(ACCOUNT, text)
    }

    /// Takes the account and every record off the device. The settings stay.
    ///
    /// # Errors
    /// [`StoreError::Io`] when something can't be removed.
    pub fn clear(&self) -> Result<(), StoreError> {
        let _lock = self.lock()?;
        // the account goes last: training left behind without it would go to whoever signs in next
        for name in [OUTBOX, JOURNAL, ACCOUNT] {
            match fs::remove_file(self.dir.join(name)) {
                Err(err) if err.kind() != ErrorKind::NotFound => return Err(err.into()),
                _ => {}
            }
        }
        Ok(())
    }

    /// The settings as they were saved, or `None` the first time.
    ///
    /// # Errors
    /// [`StoreError::Io`] when they exist and can't be read.
    pub fn settings(&self) -> Result<Option<String>, StoreError> {
        Ok(read(&self.dir.join(SETTINGS))?)
    }

    /// Saves the settings, whole or not at all.
    ///
    /// # Errors
    /// [`StoreError::Io`] when they can't be written.
    pub fn save_settings(&self, text: &str) -> Result<(), StoreError> {
        self.replace(SETTINGS, text)
    }

    fn parsed(&self, name: &str) -> Result<Vec<Record>, StoreError> {
        Ok(read(&self.dir.join(name))?.map_or_else(Vec::new, |text| parse_journal(&text)))
    }

    fn replace(&self, name: &str, text: &str) -> Result<(), StoreError> {
        let fresh = self.dir.join(format!("{name}.new"));
        let mut file = File::create(&fresh)?;
        file.write_all(text.as_bytes())?;
        file.sync_data()?;
        drop(file);
        fs::rename(fresh, self.dir.join(name))?;
        Ok(())
    }

    /// Keeps the rest of the app, and a second copy of it, out while the records are being written.
    fn lock(&self) -> Result<Lock, StoreError> {
        let here = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
        let file = File::create(self.dir.join("lock"))?;
        match file.lock() {
            // Rust has no file locks on Android, where only one copy of an app ever runs
            Err(err) if err.kind() != ErrorKind::Unsupported => Err(err.into()),
            _ => Ok(Lock {
                _file: file,
                _here: here,
            }),
        }
    }
}

/// Held by whoever in this copy of the app is writing records.
static WRITING: Mutex<()> = Mutex::new(());

/// The right to write records, given back when dropped.
struct Lock {
    _file: File,
    _here: MutexGuard<'static, ()>,
}

/// Adds `records` to a journal, on the disk when this returns. They start on a line of their own even after a write cut
/// short.
fn add_lines(path: &Path, records: &[Record]) -> Result<(), StoreError> {
    let torn = fs::read(path).is_ok_and(|bytes| bytes.last().is_some_and(|&b| b != b'\n'));
    let mut lines = String::from(if torn { "\n" } else { "" });
    for record in records {
        lines += &record.to_line()?;
        lines.push('\n');
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(lines.as_bytes())?;
    file.sync_data()?;
    Ok(())
}

fn read(path: &Path) -> std::io::Result<Option<String>> {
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
    use kartres_workout::Event;

    fn weighed(at: i64) -> Record {
        new_record(at, Event::Weighed { grams: 80_000 })
    }

    fn store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().expect("a folder");
        let store = Store::open_in(dir.path().join("data")).expect("a store");
        (dir, store)
    }

    #[test]
    fn records_settings_and_the_account_come_back() {
        let (_dir, store) = store();
        assert!(store.records().expect("no journal yet").is_empty());
        assert_eq!(store.settings().expect("no settings yet"), None);
        assert_eq!(store.account().expect("no account yet"), None);
        let kept = [weighed(1), weighed(2)];
        for record in &kept {
            store.append(record).expect("kept");
        }
        store.save_settings("{}").expect("saved");
        store.save_settings("{\"a\":1}").expect("saved again");
        store.save_account("{\"b\":1}").expect("saved");
        assert_eq!(store.records().expect("a journal"), kept);
        assert_eq!(store.settings().expect("settings").as_deref(), Some("{\"a\":1}"));
        assert_eq!(store.account().expect("account").as_deref(), Some("{\"b\":1}"));
    }

    #[test]
    fn the_outbox_holds_only_what_the_server_lacks() {
        let (_dir, store) = store();
        let made = [weighed(1), weighed(2), weighed(3)];
        for record in &made {
            store.append(record).expect("kept");
        }
        let theirs = weighed(4);
        store.receive(std::slice::from_ref(&theirs)).expect("kept");
        assert_eq!(store.outbox().expect("an outbox"), made);
        store.sent(&made[..2]).expect("moved");
        assert_eq!(store.outbox().expect("an outbox"), made[2..]);
        let mut all = store.records().expect("records");
        all.sort_by_key(|r| r.at);
        assert_eq!(all, [made.to_vec(), vec![theirs]].concat());
    }

    #[test]
    fn clearing_leaves_only_the_settings() {
        let (_dir, store) = store();
        store.append(&weighed(1)).expect("kept");
        store.save_account("{}").expect("saved");
        store.save_settings("{}").expect("saved");
        store.clear().expect("cleared");
        store.clear().expect("nothing left to clear");
        assert!(store.records().expect("records").is_empty());
        assert_eq!(store.account().expect("account"), None);
        assert!(store.settings().expect("settings").is_some());
    }

    #[test]
    fn a_write_cut_short_costs_only_its_own_line() {
        let (dir, store) = store();
        let first = weighed(1);
        store.append(&first).expect("kept");
        let mut file = OpenOptions::new()
            .append(true)
            .open(dir.path().join("data").join(OUTBOX))
            .expect("the outbox");
        file.write_all(b"{\"id\":\"torn").expect("half a line");
        let second = weighed(2);
        store.append(&second).expect("kept");
        assert_eq!(store.records().expect("a journal"), [first, second]);
    }

    #[test]
    fn writers_at_the_same_time_lose_nothing() {
        let (_dir, store) = store();
        let write = |writer: i64| {
            for record in (0..10).map(|i| weighed(writer * 10 + i)) {
                store.append(&record).expect("kept");
                store.sent(&[record]).expect("moved");
            }
        };
        std::thread::scope(|scope| {
            for writer in 0..4 {
                let write = &write;
                scope.spawn(move || write(writer));
            }
        });
        assert!(store.outbox().expect("an outbox").is_empty());
        assert_eq!(store.records().expect("records").len(), 40);
    }

    #[test]
    fn ids_are_unique() {
        assert_ne!(weighed(1).id, weighed(1).id);
    }
}
