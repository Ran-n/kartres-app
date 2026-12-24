/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:30.498495
+ Revised: 	2026/12/24 12:39:38.663348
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
        let held = Held {
            username: entered.account.username,
            token: Some(entered.token),
            recovery_code: entered.recovery_code,
            subscription: entered.account.subscription,
            changed: *door == Door::New,
            ..before.unwrap_or_default()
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
    pub async fn change_password(self, current: &str, new: &str) -> Result<(), RemoteError> {
        self.asking(async |signed: Signed<'_>| signed.change_password(current, new).await)
            .await
    }

    /// Signs out. What the account holds stays there and leaves the device; `lost` allows losing what it doesn't have.
    ///
    /// # Errors
    /// How many records would be lost, when that isn't allowed; nothing is done then.
    pub async fn sign_out(self, lost: Loss) -> Result<(), usize> {
        self.sync().await;
        let waiting = self.waiting();
        if waiting > 0 && lost == Loss::Refused {
            return Err(waiting);
        }
        // a server out of reach ends the session by itself in time
        let ended = self.asking(async |signed: Signed<'_>| signed.sign_out().await).await;
        if let Err(err) = ended {
            tracing::warn!(%err, "the session goes on at the server");
        }
        self.forget();
        Ok(())
    }

    /// Deletes the account, on the server and here.
    ///
    /// # Errors
    /// [`RemoteError`] when the server can't be reached or says no; nothing is deleted then.
    pub async fn delete_account(self, password: &str) -> Result<(), RemoteError> {
        self.asking(async |signed: Signed<'_>| signed.delete(password).await)
            .await?;
        self.forget();
        Ok(())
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

    /// Takes the account and its training off the device.
    fn forget(mut self) {
        self.account.set(None);
        self.journal.set(Journal::default());
        self.device.write().unkept.clear();
        self.keep(kartres_storage::Store::clear);
    }

    pub(crate) fn token(&self) -> Option<String> {
        self.account.peek().as_ref()?.token.clone()
    }

    pub(crate) fn signed_out(self, token: &str) {
        if self.token().as_deref() == Some(token) {
            self.change_account(|held| held.token = None);
        }
    }

    pub(crate) fn change_account(mut self, change: impl FnOnce(&mut Held)) {
        if let Some(held) = self.account.write().as_mut() {
            change(held);
        }
        self.save_account();
    }

    fn save_account(mut self) {
        let text = serde_json::to_string(&*self.account.peek()).unwrap_or_default();
        self.keep(|store| store.save_account(&text));
    }
}

/// Whether signing out may lose what the account doesn't have yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loss {
    /// It may.
    Accepted,
    /// It may not.
    Refused,
}
