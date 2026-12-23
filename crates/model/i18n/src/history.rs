/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:27:04.165305
+ Revised: 	2026/12/23 16:27:04.165305
*/

//! What was done: sessions, strength, levels, body weight and cardio.

/// What was done: sessions, strength, levels, body weight and cardio. `{}` marks a value.
#[derive(Clone, Copy, Debug)]
pub struct HistoryWords {
    /// The screen and the button that opens it.
    pub title: &'static str,
    /// The finished sessions.
    pub sessions: &'static str,
    /// How strong each exercise shows them.
    pub strength: &'static str,
    /// The levels won and lost.
    pub levels: &'static str,
    /// Body weight.
    pub weight: &'static str,
    /// Cardio.
    pub cardio: &'static str,
    /// Nothing yet in one of them.
    pub empty: &'static str,
    /// Shows older sessions.
    pub more: &'static str,
    /// A length: the minutes.
    pub minutes: &'static str,
    /// Takes an entry away.
    pub remove: &'static str,
    /// Asks before taking it away.
    pub remove_sure: &'static str,
    /// An estimate of the most lifted once: the weight.
    pub one_rep: &'static str,
    /// The most reps in a set, with the body alone: the reps.
    pub best_set: &'static str,
    /// A level won: its number.
    pub level_up: &'static str,
    /// A level lost: the number it went back to.
    pub level_down: &'static str,
    /// Before the first level.
    pub no_levels: &'static str,
    /// Plays the mascot's moment again.
    pub replay: &'static str,
    /// The field for today's weight.
    pub weigh: &'static str,
    /// Saves an entry.
    pub save: &'static str,
    /// The field for the kind of cardio.
    pub activity: &'static str,
    /// The kinds of cardio, in the order of `Activity`.
    pub activities: [&'static str; 7],
    /// The field for the minutes.
    pub how_long: &'static str,
    /// The field for the distance, which may be empty.
    pub how_far: &'static str,
    /// A distance: the kilometres.
    pub km: &'static str,
    /// Beside a session trained on a bad day.
    pub rough: &'static str,
}
