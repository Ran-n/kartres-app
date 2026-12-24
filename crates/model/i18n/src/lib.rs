/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:38.933852
+ Revised: 	2026/12/24 12:39:11.982151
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

/// `text` for `count` of something: the part before its `|` for one, the part after it for any other number. The count
/// fills the first `{}`, and `rest` the others.
#[must_use]
pub fn count(text: &str, count: u32, rest: &[&str]) -> String {
    let (one, many) = text.split_once('|').unwrap_or((text, text));
    let number = count.to_string();
    let values: Vec<&str> = std::iter::once(number.as_str()).chain(rest.iter().copied()).collect();
    fill(if count == 1 { one } else { many }, &values)
}
