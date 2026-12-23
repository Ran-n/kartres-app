/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.159993
+ Revised: 	2026/12/23 07:49:44.159993
*/

//! The session's loop: which of its screens shows, and what each answer leads to.

use crate::{felt::Felt, lift::Fewer, lift::Lift, rest::Rest};
use dioxus::prelude::*;
use kartres_training::{Feel, SetRecord};
use kartres_ui_shared::App;
use kartres_workout::{Event, Upcoming};

/// The step of the loop on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Lift,
    Fewer,
    Felt,
    Rest { until: i64 },
}

/// The set being done: what was planned, and what the person has set on the steppers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Draft {
    /// What was planned.
    pub plan: Upcoming,
    /// The load, in grams.
    pub load_g: u32,
    /// The reps.
    pub reps: u32,
    /// When the set came on screen, in Unix seconds.
    pub from: i64,
    /// How long it took, once answered.
    pub work_s: u32,
    /// The rest before it.
    pub rest_s: u32,
}

impl Draft {
    fn new(plan: Upcoming, now: i64, rest_s: u32) -> Self {
        Self {
            plan,
            load_g: plan.load_g,
            reps: plan.reps,
            from: now,
            work_s: 0,
            rest_s,
        }
    }

    fn record(&self, feel: Feel) -> SetRecord {
        SetRecord {
            load_g: self.load_g,
            reps: self.reps,
            target: self.plan.reps,
            feel,
            work_s: self.work_s,
            rest_s: self.rest_s,
        }
    }
}

/// Seconds between two moments, never negative.
pub fn seconds(from: i64, to: i64) -> u32 {
    u32::try_from((to - from).max(0)).unwrap_or(u32::MAX)
}

/// A session under way, from its next set to its end.
#[component]
pub fn Session(on_end: EventHandler) -> Element {
    let app = App::get();
    let mut phase = use_signal(|| Phase::Lift);
    let mut rested_from = use_signal(|| None::<i64>);
    let first = app.training().peek().upcoming();
    let mut draft = use_signal(|| first.map(|plan| Draft::new(plan, kartres_clock::now_unix(), 0)));
    let end = move |()| {
        app.log(Event::Ended);
        on_end.call(());
    };
    // every set was done before the app was closed: only the end is missing
    use_effect(move || {
        if draft.peek().is_none() {
            end(());
        }
    });
    let Some(current) = draft() else {
        return rsx! {};
    };
    let mut answer = move |reps: u32| {
        let work_s = seconds(current.from, kartres_clock::now_unix());
        draft.set(Some(Draft {
            reps,
            work_s,
            ..current
        }));
        phase.set(Phase::Felt);
    };
    let felt = move |feel: Feel| {
        let set = current.record(feel);
        app.log(Event::Set {
            exercise: current.plan.exercise,
            set,
        });
        if app.prefs().peek().sound {
            kartres_ui_mascot::reward_set(set.reward());
        }
        let now = kartres_clock::now_unix();
        rested_from.set(Some(now));
        if app.training().peek().upcoming().is_none() {
            return end(());
        }
        phase.set(Phase::Rest {
            until: now + i64::from(current.plan.exercise.scheme().rest_s),
        });
    };
    let lift_again = move |()| {
        let now = kartres_clock::now_unix();
        let rest_s = rested_from().map_or(0, |from| seconds(from, now));
        draft.set(
            app.training()
                .peek()
                .upcoming()
                .map(|plan| Draft::new(plan, now, rest_s)),
        );
        phase.set(Phase::Lift);
    };
    match phase() {
        Phase::Lift => rsx! {
            Lift { draft: current, on_change: move |next| draft.set(Some(next)), on_all: move |()| answer(current.reps), on_fewer: move |()| phase.set(Phase::Fewer), on_end: end }
        },
        Phase::Fewer => rsx! {
            Fewer { most: current.reps.saturating_sub(1), on_reps: answer, on_back: move |()| phase.set(Phase::Lift) }
        },
        Phase::Felt => rsx! {
            Felt { draft: current, on_feel: felt, on_back: move |()| phase.set(Phase::Lift) }
        },
        Phase::Rest { until } => rsx! {
            Rest { until, on_more: move |()| phase.set(Phase::Rest { until: until.max(kartres_clock::now_unix()) + 30 }), on_next: lift_again, on_end: end }
        },
    }
}
