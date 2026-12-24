/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:39.956890
+ Revised: 	2026/12/24 12:39:14.343727
*/

//! One language's texts.

use crate::{Accounts, HistoryWords, ProWords, Questions, ShopWords, UpdateWords};

/// Every text, by where it shows. `{}` marks a value.
#[derive(Debug)]
pub struct Strings {
    /// The weekdays from Monday, as a date line shows them.
    pub weekdays: [&'static str; 7],
    /// The months, as a date line shows them.
    pub months: [&'static str; 12],
    /// A date: weekday, day, month.
    pub date: &'static str,
    /// A date in a list: day, month.
    pub short_date: &'static str,
    /// The level: its number.
    pub level: &'static str,
    /// The word on the mascot's plaque.
    pub level_word: &'static str,
    /// Over the day's name.
    pub todays_trial: &'static str,
    /// The kinds of training day, in the order of `kartres-workout`'s `Day`.
    pub days: [&'static str; 10],
    /// The exercises, in the order of `kartres-workout`'s `Exercise`.
    pub exercises: [&'static str; 48],
    /// Which session of the cycle this is: its number.
    pub cycle_step: &'static str,
    /// Over the first exercise.
    pub first_up: &'static str,
    /// A load and its reps.
    pub load_reps: &'static str,
    /// The load gained on last time.
    pub more_than_last: &'static str,
    /// The load lost since last time.
    pub less_than_last: &'static str,
    /// The same load as last time, more reps or not.
    pub same_as_last: &'static str,
    /// Last time: load, reps, how it felt.
    pub last_time: &'static str,
    /// A first load still being found.
    pub finding: &'static str,
    /// Reps with the body alone.
    pub reps_only: &'static str,
    /// More reps than last time, with the body alone.
    pub more_reps_than_last: &'static str,
    /// Fewer reps than last time, with the body alone.
    pub fewer_reps_than_last: &'static str,
    /// The same reps as last time, with the body alone.
    pub same_reps_as_last: &'static str,
    /// Last time with the body alone: reps, how it felt.
    pub last_time_reps: &'static str,
    /// The reps still being found, with the body alone.
    pub finding_reps: &'static str,
    /// The session is lighter after time away: the days.
    pub comeback: &'static str,
    /// How long the session takes.
    pub about_minutes: &'static str,
    /// No session yet.
    pub never_trained: &'static str,
    /// The last session was today.
    pub trained_today: &'static str,
    /// The last session was yesterday.
    pub trained_yesterday: &'static str,
    /// Days since the last session.
    pub trained_days_ago: &'static str,
    /// The switch that says today is a bad day.
    pub rough: &'static str,
    /// What that switch does.
    pub rough_hint: &'static str,
    /// The button that starts the session.
    pub begin: &'static str,
    /// The button that goes back to an open session.
    pub resume: &'static str,
    /// The set's heading.
    pub set_number: &'static str,
    /// The sets done, for a screen reader.
    pub sets_done: &'static str,
    /// The unit of load.
    pub kg: &'static str,
    /// The unit of reps.
    pub reps: &'static str,
    /// The button that lowers the load.
    pub less_load: &'static str,
    /// The button that raises the load.
    pub more_load: &'static str,
    /// The button that lowers the reps.
    pub fewer_reps: &'static str,
    /// The button that raises the reps.
    pub more_reps: &'static str,
    /// Every rep done: the reps.
    pub all_done: &'static str,
    /// Fewer reps were done.
    pub fewer: &'static str,
    /// Asks how many reps were managed.
    pub how_many: &'static str,
    /// Goes back.
    pub back: &'static str,
    /// Asks how the set felt.
    pub how_felt: &'static str,
    /// The five steps, easiest first.
    pub feels: [&'static str; 5],
    /// Under the five steps.
    pub feel_hint: &'static str,
    /// The rest screen's name.
    pub rest: &'static str,
    /// The rest screen's heading.
    pub breathe: &'static str,
    /// The heading once the rest is over.
    pub rest_over: &'static str,
    /// Thirty more seconds.
    pub more_rest: &'static str,
    /// Ends the rest.
    pub skip: &'static str,
    /// Over the set to come.
    pub next: &'static str,
    /// The set to come: exercise, number.
    pub next_set: &'static str,
    /// Ends the session early.
    pub end_session: &'static str,
    /// Asks before ending early.
    pub end_question: &'static str,
    /// Doesn't end it.
    pub keep_going: &'static str,
    /// One step won.
    pub charged: &'static str,
    /// The cycle filled.
    pub adapted: &'static str,
    /// No step won or lost.
    pub held: &'static str,
    /// One step lost.
    pub slipped: &'static str,
    /// A level lost.
    pub regressed: &'static str,
    /// After a first session, with nothing to compare.
    pub first_mark: &'static str,
    /// An exercise that went up: its name, the percentage.
    pub up_by: &'static str,
    /// An exercise that went down.
    pub down_by: &'static str,
    /// An exercise that stayed the same.
    pub steady: &'static str,
    /// After an adaptation, a harder exercise takes a main one's place: the new one, the old one.
    pub harder: &'static str,
    /// Closes the finished session.
    pub done: &'static str,
    /// The settings.
    pub settings: &'static str,
    /// The language setting.
    pub language: &'static str,
    /// The theme setting.
    pub theme: &'static str,
    /// As the system, night, day.
    pub themes: [&'static str; 3],
    /// The mascot setting.
    pub mascot: &'static str,
    /// The free mascots: wheel, triskele.
    pub mascots: [&'static str; 2],
    /// The mascot, for a screen reader: it can be tapped.
    pub poke: &'static str,
    /// The sound and vibration setting.
    pub sound: &'static str,
    /// Switched on.
    pub on: &'static str,
    /// Switched off.
    pub off: &'static str,
    /// The About section.
    pub about: &'static str,
    /// What the app is, in a line.
    pub tagline: &'static str,
    /// The version: its number.
    pub version: &'static str,
    /// The author and the publisher.
    pub made_by: &'static str,
    /// The licence's name and version.
    pub licence: &'static str,
    /// The fonts and their licence.
    pub fonts: &'static str,
    /// Opens the source code.
    pub source_code: &'static str,
    /// Opens the releases.
    pub releases: &'static str,
    /// Opens the changelog.
    pub changelog: &'static str,
    /// Opens the place to report a problem.
    pub report: &'static str,
    /// Saves the licences of what others made.
    pub third_party: &'static str,
    /// A copy no release made, beside its version.
    pub from_source: &'static str,
    /// Something could not be kept on the device.
    pub not_saved: &'static str,
    /// Onboarding and the plan it makes.
    pub questions: Questions,
    /// The account: making one, getting in, and what can be done with it.
    pub accounts: Accounts,
    /// What was done: sessions, strength, levels, body weight and cardio.
    pub history: HistoryWords,
    /// The subscription, and the looks it opens.
    pub shop: ShopWords,
    /// Pro mode: the person's own exercises and routines, and a coach's plan.
    pub pro: ProWords,
    /// The updater: what the check found and the way to the new version.
    pub updates: UpdateWords,
}
