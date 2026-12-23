/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.352731
+ Revised: 	2026/12/23 07:49:44.352731
*/

//! The names of days, exercises and feels, and the lines built from them.

use kartres_i18n::{Lang, Strings, fill, kilos};
use kartres_training::{Feel, SetRecord};
use kartres_workout::{Day, Exercise};

pub fn day_name(words: &Strings, day: Day) -> &'static str {
    words.days[day as usize]
}

pub fn exercise_name(words: &Strings, exercise: Exercise) -> &'static str {
    words.exercises[exercise as usize]
}

pub fn feel_name(words: &Strings, feel: Feel) -> &'static str {
    words.feels[feel as usize]
}

pub fn load_reps(lang: Lang, load_g: u32, reps: u32) -> String {
    fill(lang.strings().load_reps, &[&kilos(lang, load_g), &reps.to_string()])
}

pub fn last_time(lang: Lang, last: &SetRecord) -> String {
    let words = lang.strings();
    let felt = feel_name(words, last.feel).to_lowercase();
    fill(
        words.last_time,
        &[&kilos(lang, last.load_g), &last.reps.to_string(), &felt],
    )
}
