/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:39.811277
+ Revised: 	2026/12/23 07:49:39.811277
*/

//! Numbers as each language writes them.

use crate::Lang;

/// Grams as kilos, with a decimal only when there is one: `62.5`, `60`.
#[must_use]
pub fn kilos(lang: Lang, grams: u32) -> String {
    let (whole, tenths) = (grams / 1_000, grams % 1_000 / 100);
    if tenths == 0 {
        whole.to_string()
    } else {
        format!("{whole}{}{tenths}", lang.decimal_mark())
    }
}

/// Basis points as a percentage without its sign: 312 is `3.1`.
#[must_use]
pub fn percent(lang: Lang, basis_points: i64) -> String {
    let tenths = (basis_points.unsigned_abs() + 5) / 10;
    let (whole, rest) = (tenths / 10, tenths % 10);
    if rest == 0 {
        whole.to_string()
    } else {
        format!("{whole}{}{rest}", lang.decimal_mark())
    }
}

/// Seconds as a running clock: `0:41`, `72:05`.
#[must_use]
pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
