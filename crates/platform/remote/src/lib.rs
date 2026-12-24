/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:03.770510
+ Revised: 	2026/12/24 13:47:20.917550
*/

//! The account server, as the app talks to it: accounts, the training log, the settings and the subscription. Each
//! call is one request and says only what went wrong; when to call and what to do about it is the caller's business.

mod address;
mod answers;
mod error;

pub use answers::{Account, Entered, Offer, Page, Preferences, Saved, SignedSession, Subscription};
pub use error::RemoteError;

use kartres_workout::Record;
use reqwest::{Method, RequestBuilder, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::time::Duration;

/// The most records one request carries.
pub const MOST_RECORDS: usize = 500;
/// How long a request may take.
const PATIENCE: Duration = Duration::from_secs(20);
/// How long a whole account's download may take: years of training, on a phone far from the mast.
const DOWNLOAD: Duration = Duration::from_mins(10);

/// The server.
#[derive(Clone, Debug)]
pub struct Remote {
    http: reqwest::Client,
    base: String,
}

impl Default for Remote {
    fn default() -> Self {
        Self::at(address::base())
    }
}

/// A name and its password, to register or to sign in.
#[derive(Clone, Copy, Debug)]
pub struct Credentials<'a> {
    /// The username.
    pub username: &'a str,
    /// The password.
    pub password: &'a str,
}

impl Remote {
    /// The server at `base`, an address without a slash at its end.
    #[must_use]
    pub fn at(base: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            base,
        }
    }

    /// Makes an account, and signs this device in.
    ///
    /// # Errors
    /// [`RemoteError`], as every call here.
    pub async fn register(&self, who: Credentials<'_>, device_name: &str) -> Result<Entered, RemoteError> {
        let body = json!({"username": who.username, "password": who.password, "device_name": device_name});
        read(self.ask(Method::POST, "/v1/accounts").json(&body)).await
    }

    /// Signs this device in.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn sign_in(&self, who: Credentials<'_>, device_name: &str) -> Result<Entered, RemoteError> {
        let body = json!({"username": who.username, "password": who.password, "device_name": device_name});
        read(self.ask(Method::POST, "/v1/sessions").json(&body)).await
    }

    /// Gets back into an account with its recovery code; `who` carries the new password. The code is replaced.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn recover(&self, who: Credentials<'_>, code: &str, device_name: &str) -> Result<Entered, RemoteError> {
        let body = json!({
            "username": who.username,
            "recovery_code": code,
            "new_password": who.password,
            "device_name": device_name,
        });
        read(self.ask(Method::POST, "/v1/accounts/recover").json(&body)).await
    }

    /// What subscribing costs, and whether it is open. It needs no account, so it also tells whether the server can be
    /// reached.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn offer(&self) -> Result<Offer, RemoteError> {
        read(self.ask(Method::GET, "/v1/subscription/offer")).await
    }

    /// The server as the account `token` signs in to.
    #[must_use]
    pub fn signed(&self, token: &str) -> Signed<'_> {
        Signed {
            remote: self,
            token: token.into(),
        }
    }

    fn ask(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{}{path}", self.base))
            .timeout(PATIENCE)
    }
}

/// The server, signed in.
#[derive(Clone, Debug)]
pub struct Signed<'a> {
    remote: &'a Remote,
    token: String,
}

impl Signed<'_> {
    /// The account.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn account(&self) -> Result<Account, RemoteError> {
        read(self.ask(Method::GET, "/v1/account")).await
    }

    /// Signs this device out.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn sign_out(&self) -> Result<(), RemoteError> {
        send(self.ask(Method::DELETE, "/v1/sessions/current")).await.map(drop)
    }

    /// The devices signed in.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn sessions(&self) -> Result<Vec<SignedSession>, RemoteError> {
        let sessions: answers::Sessions = read(self.ask(Method::GET, "/v1/sessions")).await?;
        Ok(sessions.sessions)
    }

    /// Signs every other device out.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn sign_out_others(&self) -> Result<(), RemoteError> {
        send(self.ask(Method::DELETE, "/v1/sessions")).await.map(drop)
    }

    /// Changes the password, which signs every other device out.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn change_password(&self, current: &str, new: &str) -> Result<(), RemoteError> {
        let body = json!({"current_password": current, "new_password": new});
        self.tell(Method::PUT, "/v1/account/password", &body).await
    }

    /// Deletes the account and everything the server holds about it.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn delete(&self, password: &str) -> Result<(), RemoteError> {
        self.tell(Method::DELETE, "/v1/account", &json!({"password": password}))
            .await
    }

    /// Everything the server holds about the account, as one JSON text.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn export(&self) -> Result<String, RemoteError> {
        let answer = send(self.ask(Method::GET, "/v1/account/export").timeout(DOWNLOAD)).await?;
        answer.text().await.map_err(|_| RemoteError::Offline)
    }

    /// Gives the server records, at most [`MOST_RECORDS`]. One it already has changes nothing.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn push(&self, records: &[Record]) -> Result<(), RemoteError> {
        self.tell(Method::POST, "/v1/records", &json!({"records": records}))
            .await
    }

    /// The records the server got after `cursor`.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn pull(&self, cursor: i64) -> Result<Page, RemoteError> {
        read(self.ask(Method::GET, &format!("/v1/records?after={cursor}&limit={MOST_RECORDS}"))).await
    }

    /// The settings the account's devices share.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn preferences(&self) -> Result<Preferences, RemoteError> {
        read(self.ask(Method::GET, "/v1/preferences")).await
    }

    /// Saves the shared settings over `revision`, the last one seen.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn save_preferences(&self, revision: i64, document: &Value) -> Result<Saved, RemoteError> {
        let request = self
            .ask(Method::PUT, "/v1/preferences")
            .header("If-Match", revision.to_string());
        match send(request.json(document)).await {
            Ok(answer) => Ok(Saved::At(parse::<answers::Revision>(answer).await?.revision)),
            Err(RemoteError::Refused { code, current, .. }) if code == "preferences_changed" => {
                current.map(Saved::Stale).ok_or(RemoteError::Strange)
            }
            Err(err) => Err(err),
        }
    }

    /// The address where the subscription is paid.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn checkout(&self, lang: &str) -> Result<String, RemoteError> {
        let request = self
            .ask(Method::POST, "/v1/subscription/checkout")
            .json(&json!({"lang": lang}));
        Ok(read::<answers::Link>(request).await?.url)
    }

    /// The address where the subscription is changed or cancelled.
    ///
    /// # Errors
    /// [`RemoteError`].
    pub async fn portal(&self) -> Result<String, RemoteError> {
        Ok(read::<answers::Link>(self.ask(Method::POST, "/v1/subscription/portal"))
            .await?
            .url)
    }

    fn ask(&self, method: Method, path: &str) -> RequestBuilder {
        self.remote.ask(method, path).bearer_auth(&self.token)
    }

    async fn tell(&self, method: Method, path: &str, body: &(impl Serialize + ?Sized)) -> Result<(), RemoteError> {
        send(self.ask(method, path).json(body)).await.map(drop)
    }
}

/// Sends a request; anything but a success is an error.
async fn send(request: RequestBuilder) -> Result<Response, RemoteError> {
    let answer = request.send().await.map_err(|err| {
        tracing::info!(%err, "the server could not be reached");
        RemoteError::Offline
    })?;
    if answer.status().is_success() {
        return Ok(answer);
    }
    Err(RemoteError::refused(answer).await)
}

async fn read<T: DeserializeOwned>(request: RequestBuilder) -> Result<T, RemoteError> {
    parse(send(request).await?).await
}

async fn parse<T: DeserializeOwned>(answer: Response) -> Result<T, RemoteError> {
    let text = answer.text().await.map_err(|_| RemoteError::Offline)?;
    serde_json::from_str(&text).map_err(|err| {
        tracing::error!(%err, "the server's answer could not be read");
        RemoteError::Strange
    })
}
