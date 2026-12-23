/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:43.531357
+ Revised: 	2026/12/23 18:24:03.612810
*/

//! The records a device holds and the state they add up to, kept in step.
//!
//! Records may come late and from other devices. They are always replayed in the same order, by their moment and then
//! their id, so any two devices with the same records show the same training.

use crate::{Event, Record, Training};
use std::collections::HashSet;

/// A log and its state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Journal {
    records: Vec<Record>,
    training: Training,
}

impl Journal {
    /// The journal of these records, in any order.
    #[must_use]
    pub fn new(records: impl IntoIterator<Item = Record>) -> Self {
        let mut journal = Self::default();
        journal.add(records);
        journal
    }

    /// What the records add up to.
    #[must_use]
    pub fn training(&self) -> &Training {
        &self.training
    }

    /// Every record, in the order they are replayed.
    #[must_use]
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// Whether a newer version of the app wrote some of them: this one keeps those and can't show them.
    #[must_use]
    pub fn newer(&self) -> bool {
        self.records.iter().any(|r| matches!(r.event, Event::Newer(_)))
    }

    /// The ones of `records` that aren't here.
    #[must_use]
    pub fn unknown(&self, records: Vec<Record>) -> Vec<Record> {
        let known: HashSet<&str> = self.records.iter().map(|r| r.id.as_str()).collect();
        let fresh = records.into_iter().filter(|r| !known.contains(r.id.as_str()));
        fresh.collect()
    }

    /// Adds records, in any order; one already there changes nothing. Answers how many were new.
    pub fn add(&mut self, records: impl IntoIterator<Item = Record>) -> usize {
        let mut known: HashSet<String> = self.records.iter().map(|r| r.id.clone()).collect();
        let mut fresh: Vec<Record> = records.into_iter().filter(|r| known.insert(r.id.clone())).collect();
        fresh.sort_unstable_by(|a, b| a.order().cmp(&b.order()));
        let count = fresh.len();
        let Some(first) = fresh.first() else { return 0 };
        let follows = self.records.last().is_none_or(|last| last.order() < first.order());
        let replays = !follows || fresh.iter().any(|r| matches!(r.event, Event::Removed { .. }));
        if !replays {
            for record in &fresh {
                self.training.apply(record);
            }
        }
        self.records.append(&mut fresh);
        if replays {
            self.records.sort_unstable_by(|a, b| a.order().cmp(&b.order()));
            self.training = self.replay();
        }
        count
    }

    /// The moment to write on `event`, now. What is done in a session never comes before the last thing done in it,
    /// even when the device's clock is set back.
    #[must_use]
    pub fn moment(&self, event: &Event, now: i64) -> i64 {
        let (Event::Set { session, .. } | Event::Ended { session }) = event else {
            return now;
        };
        self.training
            .open
            .iter()
            .find(|live| live.id == *session)
            .map_or(now, |live| now.max(live.last_at))
    }

    fn replay(&self) -> Training {
        let removed: HashSet<&str> = self
            .records
            .iter()
            .filter_map(|r| match &r.event {
                Event::Removed { record } => Some(record.as_str()),
                _ => None,
            })
            .collect();
        let mut training = Training::default();
        let kept = self.records.iter().filter(|r| !removed.contains(r.id.as_str()));
        kept.for_each(|record| training.apply(record));
        training
    }
}
