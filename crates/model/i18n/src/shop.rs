/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:33:50.611235
+ Revised: 	2026/12/24 20:30:03.609685
*/

//! The subscription, and the looks it opens.

/// The subscription, and the looks it opens. `{}` marks a value.
#[derive(Clone, Copy, Debug)]
pub struct ShopWords {
    /// The subscription's screen and its line in Settings.
    pub title: &'static str,
    /// What it gives, a line each.
    pub pitch: [&'static str; 3],
    /// What stays free.
    pub free: &'static str,
    /// What it costs: the price.
    pub price: &'static str,
    /// Goes to the payment page.
    pub subscribe: &'static str,
    /// Subscribing isn't possible yet.
    pub closed: &'static str,
    /// It needs an account.
    pub account_first: &'static str,
    /// The payment page is open.
    pub finish: &'static str,
    /// The button that opens that page when the browser held it back.
    pub reopen: &'static str,
    /// The account is subscribed.
    pub active: &'static str,
    /// When it renews: the date.
    pub renews: &'static str,
    /// When it ends: the date.
    pub ends: &'static str,
    /// Goes to Stripe's page to change or cancel it.
    pub manage: &'static str,
    /// Over what the subscription opens.
    pub with_it: &'static str,
    /// The subscription's mascots, in the order of `MascotChoice::PAID`.
    pub mascots: [&'static str; 9],
    /// The mascot's colour.
    pub accent: &'static str,
    /// The colours, in the order of `Accent`.
    pub accents: [&'static str; 7],
    /// How the level is shown.
    pub shown: &'static str,
    /// The ways, in the order of `LevelShown`.
    pub showings: [&'static str; 4],
    /// Which numerals the level has.
    pub numerals: &'static str,
    /// Arabic and Roman.
    pub numeral_kinds: [&'static str; 2],
}
