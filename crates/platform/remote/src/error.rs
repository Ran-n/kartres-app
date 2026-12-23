/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:01.741107
+ Revised: 	2026/12/23 15:32:01.741107
*/

//! What can go wrong with a call.

use crate::{Preferences, answers};
use reqwest::Response;

/// A call that failed.
#[derive(Debug, thiserror::Error)]
pub enum RemoteError {
    /// The server could not be reached, or didn't answer in time.
    #[error("the server could not be reached")]
    Offline,
    /// The server said no.
    #[error("the server refused: {code}")]
    Refused {
        /// Its code for why.
        code: String,
        /// The seconds to wait before asking again, when it asks too much was asked.
        wait_s: Option<u32>,
        /// The settings as another device left them, when it is they that changed.
        current: Option<Preferences>,
    },
    /// The server's answer makes no sense: something else answers at its address, or this version is too old.
    #[error("the server's answer could not be read")]
    Strange,
}

impl RemoteError {
    /// Whether the server refused with `code`.
    #[must_use]
    pub fn is(&self, code: &str) -> bool {
        matches!(self, Self::Refused { code: c, .. } if c == code)
    }

    /// Whether the device is no longer signed in.
    #[must_use]
    pub fn signed_out(&self) -> bool {
        self.is("invalid_token") || self.is("missing_token")
    }

    pub(crate) async fn refused(answer: Response) -> Self {
        let status = answer.status();
        let wait_s = answer
            .headers()
            .get("Retry-After")
            .and_then(|value| value.to_str().ok()?.parse().ok());
        let text = answer.text().await.unwrap_or_default();
        match serde_json::from_str::<answers::Refusal>(&text) {
            Ok(refusal) => Self::Refused {
                code: refusal.error.code,
                wait_s,
                current: refusal.current,
            },
            // a gateway's own page: the server behind it is down
            Err(_) if status.is_server_error() => Self::Offline,
            Err(err) => {
                tracing::error!(%status, %err, "the server's refusal could not be read");
                Self::Strange
            }
        }
    }
}
