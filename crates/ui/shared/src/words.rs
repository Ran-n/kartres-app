/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.352731
+ Revised: 	2026/12/23 13:14:40.581564
*/

//! The names of days, exercises, feels and sore parts, and the lines built from them.

use kartres_i18n::{Lang, Strings, fill, kilos};
use kartres_training::{Feel, SetRecord};
use kartres_workout::{Area, Day, Exercise};

/// A training day.
#[must_use]
pub fn day_name(words: &Strings, day: Day) -> &'static str {
    words.days[day as usize]
}

/// An exercise.
#[must_use]
pub fn exercise_name(words: &Strings, exercise: Exercise) -> &'static str {
    words.exercises[exercise as usize]
}

/// How a set felt.
#[must_use]
pub fn feel_name(words: &Strings, feel: Feel) -> &'static str {
    words.feels[feel as usize]
}

/// A part of the body that hurts.
#[must_use]
pub fn area_name(words: &Strings, area: Area) -> &'static str {
    words.questions.areas[area as usize]
}

/// A load and its reps; the reps alone when the body is all the load.
#[must_use]
pub fn load_reps(lang: Lang, load_g: u32, reps: u32) -> String {
    if load_g == 0 {
        return fill(lang.strings().reps_only, &[&reps.to_string()]);
    }
    fill(lang.strings().load_reps, &[&kilos(lang, load_g), &reps.to_string()])
}

/// What was done last time, and how it felt.
#[must_use]
pub fn last_time(lang: Lang, last: &SetRecord) -> String {
    let words = lang.strings();
    let felt = feel_name(words, last.feel).to_lowercase();
    if last.load_g == 0 {
        return fill(words.last_time_reps, &[&last.reps.to_string(), &felt]);
    }
    fill(
        words.last_time,
        &[&kilos(lang, last.load_g), &last.reps.to_string(), &felt],
    )
}

const _: () = {
    // a day or an exercise without a name in the texts would stop the app where it is shown
    let texts = Lang::En.strings();
    assert!(texts.days.len() == Day::COUNT && texts.exercises.len() == Exercise::COUNT);
    assert!(texts.questions.areas.len() == Area::ALL.len());
};
