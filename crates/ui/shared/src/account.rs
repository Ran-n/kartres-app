/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:30.498495
+ Revised: 	2026/12/24 13:47:22.987519
*/

//! The account this device is signed in to, and what can be asked of it. Signing in puts what was trained here into
//! the account; signing out, or deleting it, takes everything off the device.

use crate::{App, Looks};
use dioxus::prelude::*;
use kartres_remote::{Credentials, Entered, Remote, RemoteError, Signed, Subscription};
use kartres_workout::Journal;
use serde::{Deserialize, Serialize};

/// How long a subscription goes on past its day without news of it: a week.
const GRACE_S: i64 = 7 * 86_400;
/// What the server calls this device.
const DEVICE: &str = if cfg!(target_arch = "wasm32") {
    "Kartres in a browser"
} else if cfg!(target_os = "android") {
    "Kartres on Android"
} else {
    "Kartres on a computer"
};

/// The account, as the device keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    /// Its name.
    pub username: String,
    /// What signs its requests; `None` once the server ended the session, until the person signs in again.
    pub token: Option<String>,
    /// A recovery code the person hasn't said they kept.
    #[serde(default)]
    pub recovery_code: Option<String>,
    /// How far into the server's records this device is.
    #[serde(default)]
    pub cursor: i64,
    /// Whether everything the account held when this device signed in has come down.
    #[serde(default)]
    pub fetched: bool,
    /// The subscription, as last heard of.
    #[serde(default)]
    pub subscription: Subscription,
    /// The revision of the shared settings last seen.
    #[serde(default)]
    pub revision: i64,
    /// Whether the settings changed here since.
    #[serde(default)]
    pub changed: bool,
}

/// How a device gets into an account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Door {
    /// It makes one.
    New,
    /// It signs in.
    Known,
    /// It uses the recovery code.
    Recovery(String),
}

impl App {
    /// The account; `None` before there is one.
    #[must_use]
    pub fn account(&self) -> ReadSignal<Option<Held>> {
        self.account.into()
    }

    /// Whether the subscription is on. Between two talks with the server the last answer holds until its day comes,
    /// and [`GRACE_S`] more, so a renewal while the device is offline takes nothing away.
    #[must_use]
    pub fn subscribed(&self) -> bool {
        let account = self.account.read();
        let Some(subscription) = account.as_ref().map(|held| &held.subscription) else {
            return false;
        };
        let until = subscription.until.as_deref().and_then(kartres_clock::parse_time);
        // the day is enough: a component must not be drawn again every second for this
        subscription.active && until.is_none_or(|until| kartres_clock::now_unix() < until + GRACE_S)
    }

    /// Whether the account may hold a plan this device hasn't got yet: asking for a new one would replace it everywhere.
    /// Asking this doesn't draw a component again; [`App::account`] changes when the answer does.
    #[must_use]
    pub fn is_fetching(&self) -> bool {
        let waits = self.account.peek().as_ref().is_some_and(|held| !held.fetched);
        waits && self.training().peek().profile.is_none()
    }

    /// How the mascot looks: as the person wants, as far as their subscription goes.
    #[must_use]
    pub fn looks(&self) -> Looks {
        let prefs = self.prefs.read();
        if self.subscribed() {
            prefs.looks()
        } else {
            prefs.free_looks()
        }
    }

    /// Makes an account, or gets into one, and fetches what it holds.
    ///
    /// # Errors
    /// [`RemoteError`] when the server can't be reached or says no; nothing has changed then.
    pub async fn enter(self, door: Door, username: String, password: String) -> Result<(), RemoteError> {
        to_its_end(self.go_in(door, username, password))
            .await
            .unwrap_or(Err(RemoteError::Strange))
    }

    async fn go_in(self, door: Door, username: String, password: String) -> Result<(), RemoteError> {
        let remote = Remote::default();
        let who = Credentials {
            username: username.trim(),
            password: &password,
        };
        let entered = match &door {
            Door::New => remote.register(who, DEVICE).await?,
            Door::Known => remote.sign_in(who, DEVICE).await?,
            Door::Recovery(code) => remote.recover(who, code, DEVICE).await?,
        };
        // another window may have signed in to another account meanwhile: what the device holds is that one's
        self.settle();
        let is_other = |held: &Held| held.username != entered.account.username;
        if self.account.peek().as_ref().is_some_and(is_other) {
            return Err(RemoteError::Strange);
        }
        self.hold(entered, &door);
        self.sync().await;
        Ok(())
    }

    fn hold(mut self, entered: Entered, door: &Door) {
        // the same person signing in again goes on from where the device was
        let before = self
            .account
            .peek()
            .clone()
            .filter(|h| h.username == entered.account.username);
        let before = before.unwrap_or_default();
        let is_new = *door == Door::New;
        let held = Held {
            username: entered.account.username,
            token: Some(entered.token),
            recovery_code: entered.recovery_code,
            subscription: entered.account.subscription,
            fetched: is_new || before.fetched,
            changed: is_new || before.changed,
            ..before
        };
        self.account.set(Some(held));
        self.save_account();
    }

    /// The person kept their recovery code: the device forgets it.
    pub fn code_kept(self) {
        self.change_account(|held| held.recovery_code = None);
    }

    /// Changes the password.
    ///
    /// # Errors
    /// [`RemoteError`] when the server can't be reached or says no.
    pub async fn change_password(self, current: String, new: String) -> Result<(), RemoteError> {
        let change = async move |signed: Signed<'_>| signed.change_password(&current, &new).await;
        to_its_end(self.asking(change))
            .await
            .unwrap_or(Err(RemoteError::Strange))
    }

    /// Signs out. What the account holds stays there and leaves the device; `lost` allows losing what it doesn't have.
    ///
    /// # Errors
    /// How many records would be lost, when that isn't allowed; nothing is done then.
    pub async fn sign_out(self, lost: Loss) -> Result<(), usize> {
        to_its_end(self.go_out(lost)).await.unwrap_or(Err(self.waiting()))
    }

    async fn go_out(self, lost: Loss) -> Result<(), usize> {
        let who = self.username();
        self.sync().await;
        // another window may have signed in to another account meanwhile, which nobody asked to leave
        if self.username() != who {
            return Ok(());
        }
        let waiting = self.waiting();
        if waiting > 0 && lost == Loss::Refused {
            return Err(waiting);
        }
        // a server out of reach ends the session by itself in time
        let ended = self.asking(async |signed: Signed<'_>| signed.sign_out().await).await;
        if let Err(err) = ended {
            tracing::warn!(%err, "the session goes on at the server");
        }
        self.forget(who.as_deref());
        Ok(())
    }

    /// Deletes the account, on the server and here.
    ///
    /// # Errors
    /// [`RemoteError`] when the server can't be reached or says no; nothing is deleted then.
    pub async fn delete_account(self, password: String) -> Result<(), RemoteError> {
        let who = self.username();
        let delete = async move {
            self.asking(async |signed: Signed<'_>| signed.delete(&password).await)
                .await?;
            self.forget(who.as_deref());
            Ok(())
        };
        to_its_end(delete).await.unwrap_or(Err(RemoteError::Strange))
    }

    /// Asks the server something as the account.
    ///
    /// # Errors
    /// What the call answers, or [`RemoteError::Strange`] when nobody is signed in.
    pub async fn asking<T>(
        self,
        call: impl AsyncFnOnce(Signed<'_>) -> Result<T, RemoteError>,
    ) -> Result<T, RemoteError> {
        let token = self.token().ok_or(RemoteError::Strange)?;
        let remote = Remote::default();
        let answer = call(remote.signed(&token)).await;
        if answer.as_ref().is_err_and(RemoteError::signed_out) {
            self.signed_out(&token);
        }
        answer
    }

    fn username(&self) -> Option<String> {
        self.account.peek().as_ref().map(|held| held.username.clone())
    }

    /// Takes the account of `who` and its training off the device.
    fn forget(mut self, who: Option<&str>) {
        // what the device holds may be another window's by now
        if self.settle() == Settled::Reopened || self.username().as_deref() != who {
            return;
        }
        self.account.set(None);
        self.journal.set(Journal::default());
        self.device.write().unkept.clear();
        let cleared = self.keep(kartres_storage::Store::clear);
        self.device.write().is_account_kept = cleared;
    }

    pub(crate) fn token(&self) -> Option<String> {
        self.account.peek().as_ref()?.token.clone()
    }

    pub(crate) fn signed_out(self, token: &str) {
        self.settle();
        if self.token().as_deref() == Some(token) {
            self.change_account(|held| held.token = None);
        }
    }

    pub(crate) fn change_account(mut self, change: impl FnOnce(&mut Held)) {
        if self.settle() == Settled::Reopened {
            return;
        }
        if let Some(held) = self.account.write().as_mut() {
            change(held);
        }
        self.save_account();
    }

    /// Makes up for what another tab or window did to the account: when it signed out or in to another one, everything is
    /// read again; when it signed in to the same one again, its token serves here too.
    pub(crate) fn settle(mut self) -> Settled {
        let Ok(kept) = self.kept_account() else {
            return Settled::Same;
        };
        if self.is_replaced() {
            self.reopen();
            return Settled::Reopened;
        }
        let token = kept.and_then(|held| held.token);
        if token.is_some()
            && token != self.token()
            && let Some(held) = self.account.write().as_mut()
        {
            held.token = token;
        }
        Settled::Same
    }

    fn save_account(mut self) {
        let text = serde_json::to_string(&*self.account.peek()).unwrap_or_default();
        let kept = self.keep(|store| store.save_account(&text));
        self.device.write().is_account_kept = kept;
    }
}

/// Runs `work` to its end even when the screen that asked for it is left: half a sign-in would keep syncing busy for ever,
/// and half a deletion would leave the training here.
async fn to_its_end<T: 'static>(work: impl Future<Output = T> + 'static) -> Option<T> {
    let (answer, answered) = futures_channel::oneshot::channel();
    dioxus::core::spawn_forever(async move {
        // nobody listens once the screen is left
        let _ = answer.send(work.await);
    });
    answered.await.ok()
}

/// What came of looking at what another window did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Settled {
    /// The account is the one it was.
    Same,
    /// It isn't: everything was read again.
    Reopened,
}

/// Whether signing out may lose what the account doesn't have yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loss {
    /// It may.
    Accepted,
    /// It may not.
    Refused,
}
