/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:42.153549
+ Revised: 	2026/12/24 12:39:14.152023
*/

//! The texts of onboarding, of the plan it makes, and of the question before an exercise's first set.

/// One language's, by where they show. `{}` marks a value.
#[derive(Clone, Copy, Debug)]
pub struct Questions {
    /// Asks what they train for.
    pub goal: &'static str,
    /// Muscle, strength, fat loss, fitness.
    pub goals: [&'static str; 4],
    /// Asks how many days a week they can train.
    pub days: &'static str,
    /// The days a week: their number.
    pub days_a_week: &'static str,
    /// Asks how long they have trained.
    pub experience: &'static str,
    /// New to it, some months, years.
    pub experiences: [&'static str; 3],
    /// Asks what they train with.
    pub equipment: &'static str,
    /// A gym, dumbbells at home, the body alone.
    pub equipments: [&'static str; 3],
    /// Asks where it hurts.
    pub sore: &'static str,
    /// Under that question.
    pub sore_hint: &'static str,
    /// Shoulders, elbows, wrists, lower back, knees.
    pub areas: [&'static str; 5],
    /// Nothing hurts.
    pub none_sore: &'static str,
    /// Asks which mascot goes with them.
    pub mascot: &'static str,
    /// Under the mascot as it wakes.
    pub ready: &'static str,
    /// Over the plan just made.
    pub week: &'static str,
    /// Over the exercises changed for a part that hurts.
    pub swapped: &'static str,
    /// An exercise with nothing to take its place: its name.
    pub left_out: &'static str,
    /// Leaves the plan ready for another moment.
    pub later: &'static str,
    /// The plan, in Settings.
    pub plan: &'static str,
    /// Answers the questions again.
    pub replan: &'static str,
    /// Asked first when the plan is one the person wrote.
    pub replan_sure: &'static str,
    /// Asks whether they know the weight they lift, before an exercise's first set.
    pub know_weight: &'static str,
    /// Under that question.
    pub know_hint: &'static str,
    /// They don't: it is found set by set.
    pub find_it: &'static str,
    /// They do.
    pub know_it: &'static str,
    /// Asks for that weight.
    pub usual: &'static str,
}
