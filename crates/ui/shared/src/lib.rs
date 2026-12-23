/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.398659
+ Revised: 	2026/12/23 13:14:40.372814
*/

//! What every screen shares: the Forged look (tokens, fonts, controls), the settings, and [`App`], the state the
//! screens read and the one door through which they change it.

mod app;
mod bars;
mod controls;
mod fonts;
mod look;
mod prefs;
pub mod words;

pub use app::App;
pub use bars::use_bars;
pub use controls::{Notches, Rule, Step, Stepper};
pub use fonts::font_faces;
pub use look::Look;
pub use prefs::{MascotChoice, Prefs, Theme};
