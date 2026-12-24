/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:42:57.394212
+ Revised: 	2026/12/24 12:39:13.723509
*/

//! Pro mode: the person's own exercises and routines, and a coach's plan.

/// Pro mode: the person's own exercises and routines, and a coach's plan. `{}` marks a value.
#[derive(Clone, Copy, Debug)]
pub struct ProWords {
    /// The line in Settings and the screen.
    pub title: &'static str,
    /// What the first exercise of a day does.
    pub hint: &'static str,
    /// Asked first when the routine changed and wasn't saved.
    pub leave_sure: &'static str,
    /// Goes to pasting a plan.
    pub paste: &'static str,
    /// How a plan is written.
    pub paste_hint: &'static str,
    /// Reads the pasted plan.
    pub read: &'static str,
    /// Nothing in the text could be read.
    pub unread: &'static str,
    /// The plan was read: check it.
    pub read_ok: &'static str,
    /// A day's name.
    pub day_name: &'static str,
    /// A new day: its number.
    pub new_day: &'static str,
    /// Adds a day.
    pub add_day: &'static str,
    /// Removes a day.
    pub remove_day: &'static str,
    /// Adds an exercise.
    pub add_exercise: &'static str,
    /// Makes an exercise of one's own.
    pub new_exercise: &'static str,
    /// The new exercise's name.
    pub exercise_name: &'static str,
    /// What it is loaded with.
    pub kit: &'static str,
    /// The kinds of load, in the order of `KITS`.
    pub kits: [&'static str; 4],
    /// The parts of the body it strains.
    pub strains: &'static str,
    /// Moves an exercise up.
    pub up: &'static str,
    /// A number: the sets.
    pub sets: &'static str,
    /// A number: the fewest reps.
    pub from: &'static str,
    /// A number: the most reps.
    pub to: &'static str,
    /// A number: the rest, in seconds.
    pub rest: &'static str,
    /// A number: how much load is added at a time.
    pub step: &'static str,
    /// A number: the times at the top of the range that count as adapted.
    pub tops: &'static str,
    /// A number: the failed sessions before a deload.
    pub fails: &'static str,
    /// A number: the sessions won in a cycle.
    pub cycle: &'static str,
    /// What an empty cycle length means.
    pub cycle_hint: &'static str,
    /// Saves the routine.
    pub save: &'static str,
    /// Over the reps left, beside each answer.
    pub reserve: &'static str,
    /// The reps left, easiest first.
    pub reserves: [&'static str; 5],
}
