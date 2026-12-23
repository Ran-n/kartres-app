/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:38.933852
+ Revised: 	2026/12/23 18:23:46.548717
*/

//! Every text the app shows, in every launch language. A language is one [`Strings`], so a missing text does not
//! compile. `{}` marks where a value goes; [`fill`] puts it there.

mod accounts;
mod history;
mod lang;
mod locales;
mod numbers;
mod pro;
mod questions;
mod shop;
mod strings;
mod updates;

pub use accounts::Accounts;
pub use history::HistoryWords;
pub use lang::Lang;
pub use numbers::{MOST_G, clock, grams, kilos, percent};
pub use pro::ProWords;
pub use questions::Questions;
pub use shop::ShopWords;
pub use strings::Strings;
pub use updates::UpdateWords;

/// `text` with each `{}` replaced by the next value.
#[must_use]
pub fn fill(text: &str, values: &[&str]) -> String {
    let mut parts = text.split("{}");
    let mut out = parts.next().unwrap_or_default().to_string();
    let mut values = values.iter();
    for part in parts {
        out.push_str(values.next().unwrap_or(&""));
        out.push_str(part);
    }
    out
}
