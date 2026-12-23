/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.514905
+ Revised: 	2026/12/23 13:28:35.800190
*/

//! Everything the log adds up to.

use crate::plan::minutes;
use crate::{Day, DayPlan, Event, Exercise, Lift, Plan, Profile, Record};
use kartres_training::strength::{change_bp, session_estimate_g};
use kartres_training::{Adapted, Cycle, Mark, Move, Outcome, Scheme, SetRecord, Target, score, time_off};
use std::collections::{BTreeMap, BTreeSet};

/// The steps expected of the first cycle for each training day: about the rep counts its main lift climbs through.
const FIRST_CYCLE_PER_DAY: usize = 3;
const DAY_S: i64 = 86_400;

/// Where one exercise stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExerciseState {
    /// How it is trained.
    pub scheme: Scheme,
    /// What to lift next time.
    pub target: Target,
    /// What its results are measured against.
    pub mark: Mark,
    /// Its heaviest set of the last session that had it.
    pub last: Option<SetRecord>,
}

/// A session under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Live {
    /// The day trained.
    pub day: Day,
    /// When it began, in Unix seconds.
    pub started_at: i64,
    /// The sets done, in order.
    pub sets: Vec<(Exercise, SetRecord)>,
    lifts: Vec<(Lift, Target)>,
}

/// The set to do now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upcoming {
    /// Its exercise.
    pub exercise: Exercise,
    /// How it is trained.
    pub scheme: Scheme,
    /// Whether its load is still being found.
    pub finding: bool,
    /// Which set of the exercise it is, from 1.
    pub number: usize,
    /// The load, in grams.
    pub load_g: u32,
    /// The reps.
    pub reps: u32,
}

/// How a finished session went, for the screen that ends it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// The day trained.
    pub day: Day,
    /// How long it took, in minutes.
    pub minutes: u32,
    /// The sets done.
    pub sets: usize,
    /// What the mascot does.
    pub movement: Move,
    /// Where the mascot stood.
    pub before: Cycle,
    /// Where it stands now.
    pub after: Cycle,
    /// The exercise that changed most against its mark, with the change in basis points; `None` on a first session.
    pub headline: Option<(Exercise, i64)>,
}

/// The state the log adds up to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Training {
    /// The answers behind the plan; `None` before onboarding.
    pub profile: Option<Profile>,
    /// What is trained.
    pub plan: Plan,
    /// Where the mascot stands.
    pub cycle: Cycle,
    /// Sessions finished, ever.
    pub sessions: u32,
    /// The day to train next.
    pub next_day: Day,
    /// When the last session ended, in Unix seconds.
    pub last_at: Option<i64>,
    /// The session under way.
    pub live: Option<Live>,
    /// How the last session went.
    pub summary: Option<Summary>,
    exercises: BTreeMap<Exercise, ExerciseState>,
    seen: BTreeSet<String>,
}

impl Default for Training {
    fn default() -> Self {
        let mut training = Self {
            profile: None,
            plan: Plan::starter(),
            cycle: Cycle::first(1),
            sessions: 0,
            next_day: Day::Push,
            last_at: None,
            live: None,
            summary: None,
            exercises: BTreeMap::new(),
            seen: BTreeSet::new(),
        };
        training.adopt(None, Plan::starter());
        training
    }
}

impl Training {
    /// The state a whole log adds up to.
    #[must_use]
    pub fn replay<'a>(records: impl IntoIterator<Item = &'a Record>) -> Self {
        let mut training = Self::default();
        for record in records {
            training.apply(record);
        }
        training
    }

    /// Adds one record. The same record twice changes nothing, and neither does a set or an end without a session.
    pub fn apply(&mut self, record: &Record) {
        if !self.seen.insert(record.id.clone()) {
            return;
        }
        match &record.event {
            Event::Planned { profile, plan } => self.adopt(Some(profile.clone()), plan.clone()),
            Event::Known { exercise, load_g } => self.know(*exercise, *load_g),
            Event::Started { day } => self.start(*day, record.at),
            Event::Set { exercise, set } => {
                if let Some(live) = &mut self.live {
                    live.sets.push((*exercise, *set));
                }
            }
            Event::Ended => self.end(record.at),
        }
    }

    /// Where `exercise` stands; `None` when no plan has held it.
    #[must_use]
    pub fn exercise(&self, exercise: Exercise) -> Option<&ExerciseState> {
        self.exercises.get(&exercise)
    }

    /// What the next session holds.
    #[must_use]
    pub fn next_plan(&self) -> Option<&DayPlan> {
        self.plan.day(self.next_day)
    }

    /// The set the next session opens with, begun at `now`.
    #[must_use]
    pub fn opening(&self, now: i64) -> Option<Upcoming> {
        let lift = self.next_plan()?.lifts.first()?;
        upcoming(lift, &self.target_at(lift, now), &[])
    }

    /// Whole days since the last session, at `now`.
    #[must_use]
    pub fn days_away(&self, now: i64) -> Option<u32> {
        let last = self.last_at?;
        Some(u32::try_from((now - last).max(0) / DAY_S).unwrap_or(u32::MAX))
    }

    /// The target of `lift` for a session begun at `now`: the one kept ready, adjusted for the time away.
    fn target_at(&self, lift: &Lift, now: i64) -> Target {
        let target = self
            .exercise(lift.exercise)
            .map_or_else(|| Target::unknown(&lift.scheme), |state| state.target);
        time_off::after_time_off(&target, &lift.scheme, self.days_away(now).unwrap_or(0))
    }

    /// The set to do now, or `None` when every set of the day is done or no session is under way.
    #[must_use]
    pub fn upcoming(&self) -> Option<Upcoming> {
        let live = self.live.as_ref()?;
        live.lifts
            .iter()
            .find_map(|(lift, target)| upcoming(lift, target, &live.sets_of(lift.exercise)))
    }

    /// Takes up `plan`. An exercise already trained keeps its load and its mark, with its reps brought into the new
    /// range. An untouched first cycle is measured again for the new days.
    fn adopt(&mut self, profile: Option<Profile>, plan: Plan) {
        for Lift { exercise, scheme } in plan.lifts() {
            let state = self.exercises.entry(exercise).or_insert_with(|| ExerciseState {
                scheme,
                target: Target::unknown(&scheme),
                mark: Mark::default(),
                last: None,
            });
            if state.scheme.reps != scheme.reps {
                state.target.reps = state.target.reps.clamp(scheme.reps.0, scheme.reps.1);
            }
            state.scheme = scheme;
        }
        if self.cycle.level == 1 && self.cycle.step == 0 {
            self.cycle = Cycle::first(u32::try_from(plan.days.len() * FIRST_CYCLE_PER_DAY).unwrap_or(1));
        }
        self.next_day = plan.days.first().map_or(self.next_day, |d| d.day);
        self.profile = profile;
        self.plan = plan;
    }

    /// Starts `exercise` from the load the person usually lifts, in the session under way too.
    fn know(&mut self, exercise: Exercise, load_g: u32) {
        let Some(state) = self.exercises.get_mut(&exercise) else {
            return;
        };
        state.target = Target::known(&state.scheme, load_g);
        let live = self.live.iter_mut().flat_map(|live| &mut live.lifts);
        for (_, target) in live.filter(|(lift, _)| lift.exercise == exercise) {
            *target = state.target;
        }
    }

    fn start(&mut self, day: Day, at: i64) {
        let Some(plan) = self.plan.day(day) else {
            return;
        };
        let lifts = plan
            .lifts
            .iter()
            .map(|lift| (*lift, self.target_at(lift, at)))
            .collect();
        self.summary = None;
        self.live = Some(Live {
            day,
            started_at: at,
            sets: Vec::new(),
            lifts,
        });
    }

    fn end(&mut self, at: i64) {
        let Some(live) = self.live.take().filter(|live| !live.sets.is_empty()) else {
            return;
        };
        let (outcomes, headline) = self.credit(&live);
        let before = self.cycle;
        let (after, movement) = before.advance(score::session_outcome(&outcomes), self.main_lifts_adapted());
        if movement == Move::Adapted {
            self.exercises.values_mut().for_each(|state| state.target.tops = 0);
        }
        self.cycle = after;
        self.sessions += 1;
        self.next_day = self.plan.after(live.day).unwrap_or(live.day);
        self.last_at = Some(at);
        let minutes = u32::try_from((at - live.started_at).max(0) / 60).unwrap_or(u32::MAX);
        self.summary = Some(Summary {
            day: live.day,
            minutes,
            sets: live.sets.len(),
            movement,
            before,
            after,
            headline,
        });
    }

    /// Scores each exercise done and sets its next target; answers their outcomes and the biggest change.
    fn credit(&mut self, live: &Live) -> (Vec<Outcome>, Option<(Exercise, i64)>) {
        let mut outcomes = Vec::new();
        let mut headline: Option<(Exercise, i64)> = None;
        for (Lift { exercise, scheme }, target) in live.lifts.iter().copied() {
            let sets = live.sets_of(exercise);
            let (Some(estimate), Some(state)) = (session_estimate_g(&sets), self.exercises.get_mut(&exercise)) else {
                continue;
            };
            let change = change_bp(state.mark.credited_g, estimate);
            if state.mark.credited_g > 0 && headline.is_none_or(|(_, most)| change.abs() > most.abs()) {
                headline = Some((exercise, change));
            }
            outcomes.push(state.mark.score(estimate));
            state.target = target.after(&scheme, &sets);
            state.last = sets.iter().max_by_key(|s| (s.load_g, s.reps)).copied();
        }
        (outcomes, headline)
    }

    fn main_lifts_adapted(&self) -> Adapted {
        let adapted = |e| self.exercise(e).is_some_and(|state| state.target.adapted());
        if self.plan.main_lifts().all(adapted) {
            Adapted::Yes
        } else {
            Adapted::NotYet
        }
    }
}

/// The next set of `lift`, after the ones `done`; `None` when it is over.
fn upcoming(lift: &Lift, target: &Target, done: &[SetRecord]) -> Option<Upcoming> {
    let (load_g, reps) = target.next_set(&lift.scheme, done)?;
    Some(Upcoming {
        exercise: lift.exercise,
        scheme: lift.scheme,
        finding: target.finding,
        number: done.len() + 1,
        load_g,
        reps,
    })
}

impl Live {
    /// About how long the whole session takes, in minutes. The plan may have changed since it began.
    #[must_use]
    pub fn minutes(&self) -> u32 {
        minutes(self.lifts.iter().map(|(lift, _)| lift))
    }

    /// The sets of `exercise` done so far.
    #[must_use]
    pub fn sets_of(&self, exercise: Exercise) -> Vec<SetRecord> {
        self.sets
            .iter()
            .filter(|(e, _)| *e == exercise)
            .map(|(_, s)| *s)
            .collect()
    }
}
