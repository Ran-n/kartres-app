/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.398659
+ Revised: 	2026/12/27 11:41:55.297097
*/

//! What every screen shares: the Forged look (tokens, fonts, controls), the settings, and [`App`], the state the
//! screens read and the one door through which they change it.

mod account;
mod app;
mod bars;
mod controls;
mod fonts;
mod languages;
mod look;
mod outside;
mod prefs;
mod sync;
mod typed;
pub mod words;

pub use account::{Door, Held, Loss};
pub use app::{App, last_prefs};
pub use bars::use_bars;
pub use controls::{Fold, Notches, Rule, Step, Stepper, use_heading, use_top};
pub use fonts::font_faces;
pub use languages::Languages;
pub use look::Look;
pub use outside::{copy, open_page, privacy_page, save_file};
pub use prefs::{Accent, LevelShown, Looks, MascotChoice, Prefs, Theme};
pub use sync::Sync;
pub use typed::{TextLine, Typed, use_typed};
