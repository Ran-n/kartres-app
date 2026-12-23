/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:22.972465
+ Revised: 	2026/12/23 15:32:22.972465
*/

//! What to say when the server can't be reached or says no.

use kartres_i18n::{Strings, fill};
use kartres_remote::RemoteError;

/// The sentence for `err`. `wrong` is the one for credentials that don't match, which depends on what was asked.
pub fn refusal(words: &Strings, err: &RemoteError, wrong: &'static str) -> String {
    let words = words.accounts;
    let (code, wait_s) = match err {
        RemoteError::Offline => return words.unreachable.into(),
        RemoteError::Strange => return words.failed.into(),
        RemoteError::Refused { code, wait_s, .. } => (code.as_str(), wait_s.unwrap_or(60)),
    };
    match code {
        "wrong_credentials" => wrong.into(),
        "username_taken" => words.taken.into(),
        "bad_username" => words.bad_username.into(),
        "weak_password" => words.weak.into(),
        "registration_closed" => words.closed.into(),
        "too_many_attempts" => fill(words.too_many, &[&wait_s.div_ceil(60).to_string()]),
        _ => words.failed.into(),
    }
}
