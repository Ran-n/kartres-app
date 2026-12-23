/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:39.811277
+ Revised: 	2026/12/23 16:42:56.512027
*/

//! Numbers as each language writes them.

use crate::Lang;

/// Grams as kilos, with only the decimals there are, two at most: `60`, `62.5`, `71.25`.
#[must_use]
pub fn kilos(lang: Lang, grams: u32) -> String {
    let (whole, hundredths) = (grams / 1_000, grams % 1_000 / 10);
    if hundredths == 0 {
        return whole.to_string();
    }
    let decimals = format!("{hundredths:02}");
    format!("{whole}{}{}", lang.decimal_mark(), decimals.trim_end_matches('0'))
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

/// The heaviest weight that is taken as meant, in grams.
pub const MOST_G: u32 = 500_000;

/// The grams in a weight typed in kilos, with a comma or a point; `None` when it isn't one up to
/// [`MOST_G`].
#[must_use]
pub fn grams(typed: &str) -> Option<u32> {
    let kilos: f64 = typed.trim().replace(',', ".").parse().ok()?;
    let grams = (kilos * 1_000.0).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked to be between one gram and the most"
    )]
    (1.0..=f64::from(MOST_G)).contains(&grams).then_some(grams as u32)
}
