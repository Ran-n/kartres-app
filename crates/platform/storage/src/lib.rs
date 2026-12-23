/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.425324
+ Revised: 	2026/12/23 16:42:56.642278
*/

//! What the app keeps on the device: the journal (one workout record a line, only ever added to), the account signed
//! in and the settings. A record made here waits in the outbox until the server has it, and then moves to the journal.
//! Files on the desktop and on Android; the browser's own storage on the web. The records' meaning is
//! `kartres-workout`'s business.

use kartres_workout::{Event, Record, RecordError};

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod files;

#[cfg(target_arch = "wasm32")]
pub use browser::Store;
#[cfg(not(target_arch = "wasm32"))]
pub use files::Store;

/// Keeping or reading something failed.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// The disk refused.
    #[cfg(not(target_arch = "wasm32"))]
    #[error("the disk refused: {0}")]
    Io(#[from] std::io::Error),
    /// There is no folder for the data.
    #[cfg(not(target_arch = "wasm32"))]
    #[error(transparent)]
    Path(#[from] kartres_paths::PathError),
    /// The browser refused, or has no storage (a private window, a full quota).
    #[error("the browser refused to keep data")]
    Browser,
    /// A record could not be written as a line.
    #[error(transparent)]
    Record(#[from] RecordError),
}

/// A record of `event` at `at`, with a fresh id. Version 7 ids sort by the time they were made.
#[must_use]
pub fn new_record(at: i64, event: Event) -> Record {
    Record {
        id: uuid::Uuid::now_v7().to_string(),
        at,
        event,
    }
}

/// A number for something the person made, never the same twice. It fits in the 53 bits a JSON number keeps exactly.
#[must_use]
pub fn new_number() -> u64 {
    // the last 62 bits of a version 7 id are random
    uuid::Uuid::now_v7().as_u64_pair().1 & ((1 << 53) - 1)
}

/// The records in `text`, one a line. A line that is not a record (a write cut short) is skipped and logged: one bad
/// line must not take the rest of the history with it.
fn parse_journal(text: &str) -> Vec<Record> {
    let lines = text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty());
    lines
        .filter_map(|(i, line)| {
            Record::from_line(line)
                .inspect_err(|err| tracing::error!(line = i + 1, %err, "skipped an unreadable journal line"))
                .ok()
        })
        .collect()
}
