/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:00.422435
+ Revised: 	2026/12/23 15:32:00.422435
*/

//! What the server answers with.

use kartres_workout::Record;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// An account.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Account {
    /// The name it signs in with.
    pub username: String,
    /// Its subscription.
    pub subscription: Subscription,
}

/// A subscription, or the lack of one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subscription {
    /// Whether it opens what is paid for, now.
    pub active: bool,
    /// Until when, as RFC 3339.
    pub until: Option<String>,
    /// Whether it goes on by itself after that.
    #[serde(default)]
    pub renews: bool,
    /// Where it comes from: `stripe` or `granted`.
    #[serde(default)]
    pub source: Option<String>,
}

/// A device just signed in.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Entered {
    /// What signs its requests.
    pub token: String,
    /// The account's recovery code, when this made a new one.
    #[serde(default)]
    pub recovery_code: Option<String>,
    /// The account.
    pub account: Account,
}

/// A device signed in to the account.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SignedSession {
    /// The name it gave.
    pub device_name: String,
    /// Whether it is this one.
    pub current: bool,
}

#[derive(Deserialize)]
pub(crate) struct Sessions {
    pub sessions: Vec<SignedSession>,
}

/// Some records, in the order the server got them.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Page {
    /// The records.
    pub records: Vec<Record>,
    /// What to ask after next time.
    pub next: i64,
    /// Whether there are more already.
    pub more: bool,
}

/// The settings the account's devices share.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Preferences {
    /// How many times they were saved.
    pub revision: i64,
    /// The settings; `None` before the first time.
    pub document: Option<Value>,
}

/// How saving the shared settings went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Saved {
    /// They are saved, at this revision.
    At(i64),
    /// Another device saved first, and this is what it left.
    Stale(Preferences),
}

#[derive(Deserialize)]
pub(crate) struct Revision {
    pub revision: i64,
}

/// What subscribing costs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Offer {
    /// Whether it can be done now.
    pub available: bool,
    /// The price, in cents.
    #[serde(default)]
    pub amount: u32,
    /// Its currency's code, in lower case.
    #[serde(default)]
    pub currency: String,
}

#[derive(Deserialize)]
pub(crate) struct Link {
    pub url: String,
}

#[derive(Deserialize)]
pub(crate) struct Refusal {
    pub error: Reason,
    #[serde(default)]
    pub current: Option<Preferences>,
}

#[derive(Deserialize)]
pub(crate) struct Reason {
    pub code: String,
}
