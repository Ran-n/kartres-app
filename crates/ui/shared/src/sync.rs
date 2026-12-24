/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:36.777347
+ Revised: 	2026/12/24 13:47:23.398342
*/

//! Keeping the device and the account the same: what was done here goes up, what other devices did comes down.
//!
//! It runs after everything logged but the sets of a session under way, and every few minutes outside one. One round runs
//! at a time; one asked for meanwhile follows it.

use crate::account::Held;
use crate::{App, Prefs};
use dioxus::prelude::*;
use kartres_remote::{MOST_RECORDS, Preferences, Remote, RemoteError, Saved, Signed};
use kartres_storage::{Store, StoreError};
use kartres_workout::Record;

/// Seconds between two rounds nothing asked for.
const EVERY_S: i64 = 300;
/// A session nothing was done in for this long no longer holds a round back.
const PAUSED_S: i64 = 3_600;

/// Where syncing stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sync {
    /// Nothing is under way, and the last round went well.
    #[default]
    Done,
    /// A round is under way.
    Busy,
    /// A round is under way, and another was asked for.
    BusyAgain,
    /// The server couldn't be reached.
    Offline,
    /// The server or the device refused something.
    Failed,
}

/// The device could not keep this window's account, or can't be read: nobody can tell what another window did.
pub(crate) struct NoTelling;

impl App {
    /// Where syncing stands.
    #[must_use]
    pub fn syncing(&self) -> ReadSignal<Sync> {
        self.sync.into()
    }

    /// The records the account doesn't have yet. When the device can't tell, there is at least one.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.outbox().map_or(1, |outbox| outbox.len()) + self.device.peek().unkept.len()
    }

    /// Asks for a round of syncing, without waiting for it.
    pub fn send(self) {
        dioxus::core::spawn_forever(async move { self.sync().await });
    }

    /// Asks for a round when it is time for one.
    pub(crate) fn sync_in_time(self, now: i64) {
        // counted from the last one: a page asleep in the background misses any fixed second
        let since = now - self.device.peek().synced_at;
        let training = self.training();
        let is_training = training.peek().live().is_some_and(|live| now - live.last_at < PAUSED_S);
        if !(0..EVERY_S).contains(&since) && !is_training && self.token().is_some() {
            self.send();
        }
    }

    /// Runs a round of syncing, or asks for one more after the one under way.
    pub async fn sync(mut self) {
        if matches!(*self.sync.peek(), Sync::Busy | Sync::BusyAgain) {
            self.sync.set(Sync::BusyAgain);
            return;
        }
        while let Some(token) = self.token().filter(|token| self.is_still(token)) {
            self.sync.set(Sync::Busy);
            self.device.write().synced_at = kartres_clock::now_unix();
            let ended = self.round(&token).await;
            let again = *self.sync.peek() == Sync::BusyAgain;
            self.sync.set(match &ended {
                Ok(()) => Sync::Done,
                Err(RemoteError::Offline) => Sync::Offline,
                Err(_) => Sync::Failed,
            });
            match ended {
                Err(err) if err.signed_out() => self.signed_out(&token),
                Err(err) => tracing::warn!(%err, "syncing stopped"),
                Ok(()) if again => continue,
                Ok(()) => {}
            }
            return;
        }
    }

    async fn round(self, token: &str) -> Result<(), RemoteError> {
        let remote = Remote::default();
        let signed = remote.signed(token);
        self.push(&signed, token).await?;
        self.pull(&signed, token).await?;
        self.share_prefs(&signed, token).await?;
        let account = signed.account().await?;
        if self.is_still(token) {
            self.change_account(|held| held.subscription = account.subscription);
        }
        Ok(())
    }

    async fn push(mut self, signed: &Signed<'_>, token: &str) -> Result<(), RemoteError> {
        loop {
            let mut next = self.outbox().map_err(|err| {
                tracing::error!(%err, "what waits for the account could not be read");
                RemoteError::Strange
            })?;
            next.truncate(MOST_RECORDS);
            if next.is_empty() {
                return Ok(());
            }
            signed.push(&next).await?;
            if !self.is_still(token) || !self.keep(|store| store.sent(&next)) {
                return Ok(());
            }
        }
    }

    async fn pull(self, signed: &Signed<'_>, token: &str) -> Result<(), RemoteError> {
        loop {
            let cursor = self.account.peek().as_ref().map_or(0, |held| held.cursor);
            let page = signed.pull(cursor).await?;
            if !self.is_still(token) {
                return Ok(());
            }
            let fresh = self.journal.peek().unknown(page.records);
            if !self.receive(fresh) {
                return Err(RemoteError::Strange);
            }
            if page.next != cursor {
                self.change_account(|held| held.cursor = page.next);
            }
            if !page.more {
                self.all_fetched();
                return Ok(());
            }
        }
    }

    fn all_fetched(self) {
        if self.account.peek().as_ref().is_some_and(|held| !held.fetched) {
            self.change_account(|held| held.fetched = true);
        }
    }

    /// Keeps what other devices did; answers whether the device could.
    fn receive(mut self, fresh: Vec<Record>) -> bool {
        if fresh.is_empty() {
            return true;
        }
        let kept = self.keep(|store| store.receive(&fresh));
        if kept {
            self.journal.write().add(fresh);
        }
        kept
    }

    /// The settings follow the account. The last change wins, whichever device made it.
    async fn share_prefs(self, signed: &Signed<'_>, token: &str) -> Result<(), RemoteError> {
        let Some(held) = self.account.peek().clone() else {
            return Ok(());
        };
        let mine = self.prefs.peek().clone();
        let document = mine.document();
        let theirs = if held.changed {
            None
        } else {
            Some(signed.preferences().await?)
        };
        if let Some(theirs) = theirs.filter(|t| t.revision > 0) {
            if self.is_still(token) && *self.prefs.peek() == mine && theirs.revision != held.revision {
                self.adopt_prefs(theirs);
            }
            return Ok(());
        }
        let mut revision = held.revision;
        let saved = loop {
            match signed.save_preferences(revision, &document).await? {
                Saved::At(saved) => break saved,
                Saved::Stale(theirs) => revision = theirs.revision,
            }
        };
        if self.is_still(token) {
            let same = *self.prefs.peek() == mine;
            self.change_account(|held| {
                held.revision = saved;
                held.changed = !same;
            });
        }
        Ok(())
    }

    fn adopt_prefs(mut self, theirs: Preferences) {
        if let Some(document) = theirs.document {
            self.prefs.set(Prefs::parse(&document.to_string()));
            self.save_prefs();
        }
        self.change_account(|held| held.revision = theirs.revision);
    }

    /// Whether the account is still the one a round began with, here and on the device: another tab or window may have
    /// signed in to a different one.
    fn is_still(&self, token: &str) -> bool {
        self.token().as_deref() == Some(token) && !self.is_replaced()
    }

    /// Whether another tab or window has signed out or in to another account since: the device no longer holds what this one
    /// does.
    pub(crate) fn is_replaced(&self) -> bool {
        let name = |held: &Held| held.username.clone();
        self.kept_account()
            .is_ok_and(|kept| kept.as_ref().map(name) != self.account.peek().as_ref().map(name))
    }

    /// The account as the device holds it.
    pub(crate) fn kept_account(&self) -> Result<Option<Held>, NoTelling> {
        let device = self.device.peek();
        let store = device.store.as_ref().filter(|_| device.is_account_kept);
        let kept = store.ok_or(NoTelling)?.account().map_err(|_| NoTelling)?;
        kept.map_or(Ok(None), |text| serde_json::from_str(&text).map_err(|_| NoTelling))
    }

    fn outbox(&self) -> Result<Vec<Record>, StoreError> {
        self.device
            .peek()
            .store
            .as_ref()
            .map_or_else(|| Ok(Vec::new()), Store::outbox)
    }
}
