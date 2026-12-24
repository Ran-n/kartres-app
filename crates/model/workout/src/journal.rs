/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:43.531357
+ Revised: 	2026/12/24 12:39:16.490934
*/

//! The records a device holds and the state they add up to, kept in step.
//!
//! Records may come late and from other devices. They are always replayed in the same order, by their moment and then
//! their id, so any two devices with the same records show the same training. An end counts only while nothing of its
//! session comes after it: a device that had not heard of the sets may have ended the session too early.

use crate::{Event, Record, Training};
use std::collections::{HashMap, HashSet};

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
        // one record made here goes on from the state; anything else is read again from the start
        let replays = !follows || count > 1 || self.reopens(first);
        if !replays {
            self.training.apply(first);
        }
        self.records.append(&mut fresh);
        if replays {
            self.records.sort_unstable_by(|a, b| a.order().cmp(&b.order()));
            self.training = self.replay();
        }
        count
    }

    /// Whether `record` changes what came before it: it takes something back, or goes on with a session that ended.
    fn reopens(&self, record: &Record) -> bool {
        match &record.event {
            Event::Removed { .. } => true,
            Event::Set { session, .. } | Event::Ended { session } => self.training.open(session).is_none(),
            _ => false,
        }
    }

    /// The moment to write on `event`, now. What is done in a session never comes before the last thing done in it, nor
    /// a new plan or known load before the last one, even when a device's clock is set back.
    #[must_use]
    pub fn moment(&self, event: &Event, now: i64) -> i64 {
        let last = match event {
            Event::Set { session, .. } | Event::Ended { session } => {
                self.training.open(session).map(|live| live.last_at)
            }
            Event::Planned { .. } | Event::Known { .. } => {
                let is_alike = |r: &&Record| matches!(r.event, Event::Planned { .. } | Event::Known { .. });
                self.records.iter().rev().find(is_alike).map(|r| r.at)
            }
            _ => None,
        };
        // a second later, not the same one: an id made by a clock set back sorts first
        last.filter(|last| *last > now).map_or(now, |last| last + 1)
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
        let kept = || self.records.iter().filter(|r| !removed.contains(r.id.as_str()));
        let last: HashMap<&str, &str> = kept()
            .filter_map(|r| match &r.event {
                Event::Set { session, .. } | Event::Ended { session } => Some((session.as_str(), r.id.as_str())),
                _ => None,
            })
            .collect();
        let is_early = |r: &Record| match &r.event {
            Event::Ended { session } => last.get(session.as_str()) != Some(&r.id.as_str()),
            _ => false,
        };
        let mut training = Training::default();
        kept()
            .filter(|r| !is_early(r))
            .for_each(|record| training.apply(record));
        training
    }
}
