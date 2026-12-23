/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.514905
+ Revised: 	2026/12/23 15:31:05.095193
*/

//! Everything the log adds up to.

use crate::session::upcoming;
use crate::{
    Cardio, Condition, Craft, Day, DayPlan, Event, Exercise, Lift, Live, Plan, Profile, Record, Session, Upcoming,
    Weight,
};
use kartres_training::strength::{change_bp, session_estimate_g};
use kartres_training::{
    Adapted, Cycle, Ground, Kit, Mark, Move, Outcome, Scheme, SetRecord, Strictness, Target, score, time_off,
};
use std::collections::BTreeMap;

/// The steps expected of the first cycle for each training day: about the rep counts its main lift climbs through.
const FIRST_CYCLE_PER_DAY: usize = 3;
const DAY_S: i64 = 86_400;
/// A session nothing was done in for this long is over: its person forgot to end it.
const FORGOTTEN_S: i64 = 6 * 3_600;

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
    /// The sessions under way, in the order they began. There is more than one only when two devices train at once.
    pub open: Vec<Live>,
    /// Every finished session, in the order they ended.
    pub past: Vec<Session>,
    /// The body weights logged, oldest first.
    pub weights: Vec<Weight>,
    /// The cardio logged, oldest first.
    pub cardio: Vec<Cardio>,
    /// The person's own exercises, by their number.
    pub crafts: BTreeMap<u64, Craft>,
    /// The names of the person's own days, from every plan there was.
    pub day_names: BTreeMap<u64, String>,
    exercises: BTreeMap<Exercise, ExerciseState>,
    /// What earned each level gained, the latest last: the marks of the main lifts of its cycle.
    earned: Vec<BTreeMap<Exercise, u32>>,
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
            open: Vec::new(),
            past: Vec::new(),
            weights: Vec::new(),
            cardio: Vec::new(),
            crafts: BTreeMap::new(),
            day_names: BTreeMap::new(),
            exercises: BTreeMap::new(),
            earned: Vec::new(),
        };
        training.adopt(None, Plan::starter());
        training
    }
}

impl Training {
    /// Moves the state on by one record. The records come in their order, each once: [`Journal`](crate::Journal) sees
    /// to it. A set or an end whose session isn't open changes nothing.
    pub(crate) fn apply(&mut self, record: &Record) {
        let (id, at) = (&record.id, record.at);
        match &record.event {
            Event::Planned { profile, plan } => self.adopt(Some(profile.clone()), plan.clone()),
            Event::Known { exercise, load_g } => self.know(*exercise, *load_g),
            Event::Started { day, condition } => {
                if let Some(live) = self.start(record, *day, *condition) {
                    self.open.push(live);
                }
            }
            Event::Set { session, exercise, set } => self.did(session, (*exercise, *set), at),
            Event::Ended { session } => self.end(session, at),
            Event::Crafted(craft) => {
                self.crafts.insert(craft.id, craft.clone());
            }
            Event::Weighed { grams } => self.weights.push(Weight {
                id: id.clone(),
                at,
                grams: *grams,
            }),
            Event::Cardio {
                activity,
                minutes,
                metres,
            } => self.cardio.push(Cardio {
                id: id.clone(),
                at,
                activity: *activity,
                minutes: *minutes,
                metres: *metres,
            }),
            // the journal leaves out what was taken back, and a later version's records wait for it
            Event::Removed { .. } | Event::Newer(_) => {}
        }
    }

    /// The session under way: the last one begun.
    #[must_use]
    pub fn live(&self) -> Option<&Live> {
        self.open.last()
    }

    /// The session under way with this id.
    #[must_use]
    pub fn open(&self, id: &str) -> Option<&Live> {
        self.open.iter().find(|live| live.id == id)
    }

    /// The finished session with this id.
    #[must_use]
    pub fn session(&self, id: &str) -> Option<&Session> {
        self.past.iter().rev().find(|session| session.id == id)
    }

    /// The sessions still open at `now` that their person forgot to end, with the moment each really ended.
    #[must_use]
    pub fn forgotten(&self, now: i64) -> Vec<(String, i64)> {
        let over = self.open.iter().filter(|live| now - live.last_at > FORGOTTEN_S);
        over.map(|live| (live.id.clone(), live.last_at)).collect()
    }

    /// What `exercise` is loaded with, the person's own ones too.
    #[must_use]
    pub fn kit(&self, exercise: Exercise) -> Kit {
        let own = || match exercise {
            Exercise::Own(id) => self.crafts.get(&id).map(|craft| craft.kit),
            _ => None,
        };
        exercise.kit().or_else(own).unwrap_or(Kit::Machine)
    }

    /// The strength each session showed in `exercise`: its moment and its estimate in grams, oldest first.
    #[must_use]
    pub fn strength(&self, exercise: Exercise) -> Vec<(i64, u32)> {
        let shown = |s: &Session| Some((s.ended_at, session_estimate_g(&s.sets_of(exercise))?));
        self.past.iter().filter_map(shown).collect()
    }

    /// Every exercise ever trained, the ones done most first.
    #[must_use]
    pub fn trained(&self) -> Vec<Exercise> {
        let mut times: BTreeMap<Exercise, usize> = BTreeMap::new();
        for exercise in self.past.iter().flat_map(Session::exercises) {
            *times.entry(exercise).or_default() += 1;
        }
        let mut trained: Vec<_> = times.into_iter().collect();
        trained.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        trained.into_iter().map(|(exercise, _)| exercise).collect()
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
        self.live()?.upcoming()
    }

    /// Takes up `plan`. An exercise already trained keeps its load and its mark, with its reps brought into the new
    /// range. An untouched first cycle is measured again for the new days, and the day that was next stays next when
    /// the plan still has it.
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
        if let Some(length) = plan.cycle {
            self.cycle.length = length.max(self.cycle.step + 1);
        }
        let stays = self.sessions > 0 && plan.day(self.next_day).is_some();
        if let Some(first) = plan.days.first().filter(|_| !stays) {
            self.next_day = first.day;
        }
        for day in &plan.days {
            if let (Day::Own(id), Some(name)) = (day.day, &day.name) {
                self.day_names.insert(id, name.clone());
            }
        }
        self.profile = profile;
        self.plan = plan;
    }

    /// Starts `exercise` from the load the person usually lifts, in the session under way too.
    fn know(&mut self, exercise: Exercise, load_g: u32) {
        let Some(state) = self.exercises.get_mut(&exercise) else {
            return;
        };
        state.target = Target::known(&state.scheme, load_g);
        let live = self.open.iter_mut().flat_map(|live| &mut live.lifts);
        for (_, target) in live.filter(|(lift, _)| lift.exercise == exercise) {
            *target = state.target;
        }
    }

    /// The session `record` begins; `None` when the plan doesn't have its day.
    fn start(&self, record: &Record, day: Day, condition: Condition) -> Option<Live> {
        let ready = |lift: &Lift| (*lift, self.target_at(lift, record.at));
        Some(Live {
            id: record.id.clone(),
            day,
            condition,
            started_at: record.at,
            last_at: record.at,
            sets: Vec::new(),
            lifts: self.plan.day(day)?.lifts.iter().map(ready).collect(),
        })
    }

    fn did(&mut self, session: &str, set: (Exercise, SetRecord), at: i64) {
        if let Some(live) = self.open.iter_mut().find(|live| live.id == session) {
            live.sets.push(set);
            live.last_at = at;
        }
    }

    fn end(&mut self, session: &str, at: i64) {
        let Some(i) = self.open.iter().position(|live| live.id == session) else {
            return;
        };
        let live = self.open.remove(i);
        if live.sets.is_empty() {
            return;
        }
        let credit = self.credit(&live);
        let before = self.cycle;
        let (after, movement) = before.advance(score::session_outcome(&credit.outcomes), self.adapted(), credit.ground);
        match movement {
            Move::Adapted => {
                self.exercises.values_mut().for_each(|state| state.target.tops = 0);
                let mark = |e| Some((e, self.exercise(e)?.mark.credited_g));
                self.earned.push(self.plan.main_lifts().filter_map(mark).collect());
            }
            Move::Regressed => {
                self.earned.pop();
            }
            _ => {}
        }
        self.cycle = after;
        self.sessions += 1;
        self.next_day = self.plan.after(live.day).unwrap_or(live.day);
        self.last_at = Some(at);
        self.past.push(Session {
            id: live.id,
            day: live.day,
            condition: live.condition,
            started_at: live.started_at,
            ended_at: at,
            sets: live.sets,
            movement,
            before,
            after,
            headline: credit.headline,
        });
    }

    /// Scores each exercise done and sets its next target.
    fn credit(&mut self, live: &Live) -> Credit {
        let main: Vec<Exercise> = self.plan.main_lifts().collect();
        let earned = self.earned.last();
        let mut credit = Credit {
            outcomes: Vec::new(),
            headline: None,
            ground: Ground::Kept,
        };
        for (Lift { exercise, scheme }, target) in live.lifts.iter().copied() {
            let sets = live.sets_of(exercise);
            let (Some(estimate), Some(state)) = (session_estimate_g(&sets), self.exercises.get_mut(&exercise)) else {
                continue;
            };
            let change = change_bp(state.mark.credited_g, estimate);
            let most = |(_, most): (Exercise, i64)| change.abs() > most.abs();
            if state.mark.credited_g > 0 && credit.headline.is_none_or(most) {
                credit.headline = Some((exercise, change));
            }
            let rough = live.condition == Condition::Rough;
            let lenient = rough || target.eased;
            let strictness = if lenient { Strictness::Lenient } else { Strictness::Full };
            let outcome = state.mark.score(estimate, strictness);
            credit.outcomes.push(outcome);
            let under = |mark: &u32| state.mark.credited_g < *mark;
            let lost = earned.and_then(|marks| marks.get(&exercise)).is_none_or(under);
            if outcome == Outcome::Declined && main.contains(&exercise) && lost {
                credit.ground = Ground::Lost;
            }
            state.target = if rough {
                target.after_rough(&scheme, &sets)
            } else {
                target.after(&scheme, &sets)
            };
            state.last = sets.iter().max_by_key(|s| (s.load_g, s.reps)).copied();
        }
        credit
    }

    /// Whether the next session won fills the cycle: the person's own length does when they set one, and otherwise
    /// every main lift having adapted.
    fn adapted(&self) -> Adapted {
        let ready = |e| {
            self.exercise(e)
                .is_some_and(|state| state.target.adapted(&state.scheme))
        };
        let full = match self.plan.cycle {
            Some(length) => self.cycle.step + 1 >= length,
            None => self.plan.main_lifts().all(ready),
        };
        if full { Adapted::Yes } else { Adapted::NotYet }
    }
}

/// What a session's exercises came to.
struct Credit {
    outcomes: Vec<Outcome>,
    headline: Option<(Exercise, i64)>,
    ground: Ground,
}
