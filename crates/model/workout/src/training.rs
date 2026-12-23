/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.514905
+ Revised: 	2026/12/23 07:49:41.514905
*/

//! Everything the log adds up to.

use crate::{Day, Event, Exercise, Record};
use kartres_training::strength::{change_bp, session_estimate_g};
use kartres_training::{Adapted, Cycle, Mark, Move, Outcome, SetRecord, Target, score, time_off};
use std::collections::{BTreeMap, BTreeSet};

/// The steps expected of the first cycle: each of the three days, at each of the three rep counts of its main lift.
const FIRST_CYCLE: u32 = 9;
const DAY_S: i64 = 86_400;

/// Where one exercise stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExerciseState {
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
    targets: BTreeMap<Exercise, Target>,
}

/// The set to do now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upcoming {
    /// Its exercise.
    pub exercise: Exercise,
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
        let fresh = |e: Exercise| ExerciseState {
            target: Target::unknown(&e.scheme()),
            mark: Mark::default(),
            last: None,
        };
        Self {
            cycle: Cycle::first(FIRST_CYCLE),
            sessions: 0,
            next_day: Day::Push,
            last_at: None,
            live: None,
            summary: None,
            exercises: Exercise::ALL.into_iter().map(|e| (e, fresh(e))).collect(),
            seen: BTreeSet::new(),
        }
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
        match record.event {
            Event::Started { day } => self.start(day, record.at),
            Event::Set { exercise, set } => {
                if let Some(live) = &mut self.live {
                    live.sets.push((exercise, set));
                }
            }
            Event::Ended => self.end(record.at),
        }
    }

    /// Where `exercise` stands.
    #[must_use]
    pub fn exercise(&self, exercise: Exercise) -> &ExerciseState {
        &self.exercises[&exercise]
    }

    /// Whole days since the last session, at `now`.
    #[must_use]
    pub fn days_away(&self, now: i64) -> Option<u32> {
        let last = self.last_at?;
        Some(u32::try_from((now - last).max(0) / DAY_S).unwrap_or(u32::MAX))
    }

    /// The target of `exercise` for a session begun at `now`: the one kept ready, adjusted for the time away.
    #[must_use]
    pub fn target_at(&self, exercise: Exercise, now: i64) -> Target {
        let target = self.exercise(exercise).target;
        time_off::after_time_off(&target, &exercise.scheme(), self.days_away(now).unwrap_or(0))
    }

    /// The set to do now, or `None` when every set of the day is done or no session is under way.
    #[must_use]
    pub fn upcoming(&self) -> Option<Upcoming> {
        let live = self.live.as_ref()?;
        live.day.exercises().into_iter().find_map(|exercise| {
            let done = live.sets_of(exercise);
            let (load_g, reps) = live.targets.get(&exercise)?.next_set(&exercise.scheme(), &done)?;
            Some(Upcoming {
                exercise,
                number: done.len() + 1,
                load_g,
                reps,
            })
        })
    }

    fn start(&mut self, day: Day, at: i64) {
        let targets = day
            .exercises()
            .into_iter()
            .map(|e| (e, self.target_at(e, at)))
            .collect();
        self.summary = None;
        self.live = Some(Live {
            day,
            started_at: at,
            sets: Vec::new(),
            targets,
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
        self.next_day = live.day.next();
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
        for (&exercise, target) in &live.targets {
            let sets = live.sets_of(exercise);
            let (Some(estimate), Some(state)) = (session_estimate_g(&sets), self.exercises.get_mut(&exercise)) else {
                continue;
            };
            let change = change_bp(state.mark.credited_g, estimate);
            if state.mark.credited_g > 0 && headline.is_none_or(|(_, most)| change.abs() > most.abs()) {
                headline = Some((exercise, change));
            }
            outcomes.push(state.mark.score(estimate));
            state.target = target.after(&exercise.scheme(), &sets);
            state.last = sets.iter().max_by_key(|s| (s.load_g, s.reps)).copied();
        }
        (outcomes, headline)
    }

    fn main_lifts_adapted(&self) -> Adapted {
        if Day::ALL
            .iter()
            .all(|day| self.exercise(day.main_lift()).target.adapted())
        {
            Adapted::Yes
        } else {
            Adapted::NotYet
        }
    }
}

impl Live {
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
