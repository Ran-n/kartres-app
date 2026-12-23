/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.352731
+ Revised: 	2026/12/23 16:27:03.520630
*/

//! The names of days, exercises, feels and sore parts, and the lines built from them.

use kartres_i18n::{Lang, Strings, fill, kilos};
use kartres_training::{Feel, Move, SetRecord};
use kartres_workout::{Activity, Area, Day, Exercise, Training};

/// A training day; the person's own by the name they gave it.
#[must_use]
pub fn day_name(words: &Strings, training: &Training, day: Day) -> String {
    if let Some(i) = day.index() {
        return words.days[i].into();
    }
    let own = match day {
        Day::Own(id) => training.day_names.get(&id).cloned(),
        _ => None,
    };
    own.unwrap_or_else(|| "?".into())
}

/// An exercise; the person's own by the name they gave it.
#[must_use]
pub fn exercise_name(words: &Strings, training: &Training, exercise: Exercise) -> String {
    if let Some(i) = exercise.index() {
        return words.exercises[i].into();
    }
    let own = match exercise {
        Exercise::Own(id) => training.crafts.get(&id).map(|craft| craft.name.clone()),
        _ => None,
    };
    own.unwrap_or_else(|| "?".into())
}

/// How a set felt.
#[must_use]
pub fn feel_name(words: &Strings, feel: Feel) -> &'static str {
    words.feels[feel as usize]
}

/// What the mascot did.
#[must_use]
pub fn move_name(words: &Strings, movement: Move) -> &'static str {
    match movement {
        Move::Charged => words.charged,
        Move::Adapted => words.adapted,
        Move::Held => words.held,
        Move::Slipped => words.slipped,
        Move::Regressed => words.regressed,
    }
}

/// A day of the past, short: `12 Dec`, with its year when it isn't this one.
#[must_use]
pub fn short_date(lang: Lang, at: i64) -> String {
    let words = lang.strings();
    let (day, month, year) = kartres_clock::day_of(at);
    let short = fill(words.short_date, &[&day.to_string(), words.months[month - 1]]);
    if year == kartres_clock::day_of(kartres_clock::now_unix()).2 {
        short
    } else {
        format!("{short} {year}")
    }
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
    assert!(texts.days.len() == Day::ALL.len() && texts.exercises.len() == Exercise::ALL.len());
    assert!(texts.questions.areas.len() == Area::ALL.len());
    assert!(texts.history.activities.len() == Activity::ALL.len());
};
