/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.514905
+ Revised: 	2026/12/24 13:47:20.565521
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
    /// The targets of the other rep ranges the plan trains it in, once trained in them.
    others: Vec<(Scheme, Target)>,
    /// The days of the longest break since it was last trained; 0 when there was none long enough to matter.
    away: u32,
    /// Whether it hasn't been trained since a long break: the next result sets its mark again, whatever its load.
    is_back: bool,
    /// When the person last gave the load they lift.
    known_at: Option<i64>,
}

impl ExerciseState {
    fn new(scheme: Scheme) -> Self {
        Self {
            scheme,
            target: Target::unknown(&scheme),
            mark: Mark::default(),
            last: None,
            others: Vec::new(),
            away: 0,
            is_back: false,
            known_at: None,
        }
    }

    /// What to lift next time in `scheme`'s range. One not trained yet takes the load its strength suggests.
    #[must_use]
    pub fn target_in(&self, scheme: &Scheme) -> Target {
        if self.scheme.reps == scheme.reps {
            return self.target;
        }
        let trained = self.others.iter().find(|(other, _)| other.reps == scheme.reps);
        trained.map_or_else(|| self.target.moved_to(scheme), |(_, target)| *target)
    }

    fn set_target(&mut self, scheme: &Scheme, target: Target) {
        if self.scheme.reps == scheme.reps {
            self.target = target;
            return;
        }
        self.others.retain(|(other, _)| other.reps != scheme.reps);
        self.others.push((*scheme, target));
    }

    /// Takes up `scheme` as its first range in a new plan. In a range it was trained in before it goes on from there; in
    /// a new one it takes the load its strength suggests. The range it leaves is kept, once trained in.
    fn take_up(&mut self, scheme: Scheme) {
        if self.scheme.reps != scheme.reps {
            let next = self.target_in(&scheme);
            if self.last.is_some() && !self.target.finding {
                self.others.push((self.scheme, self.target));
            }
            self.target = next;
        }
        self.scheme = scheme;
        self.others.retain(|(other, _)| other.reps != scheme.reps);
    }

    /// Scores the `sets` done of `lift`, its scheme and its target, and sets the next target. `None` when there is nothing
    /// to measure.
    fn credit(&mut self, live: &Live, sets: &[SetRecord], lift: (&Scheme, &Target)) -> Option<Scored> {
        let (scheme, target) = lift;
        let rough = live.condition == Condition::Rough;
        self.last = sets.iter().max_by_key(|s| (s.load_g, s.reps)).copied().or(self.last);
        let is_comeback = self.is_back;
        if !sets.is_empty() {
            self.ease();
            let next = if rough {
                target.after_rough(scheme, sets)
            } else {
                target.after(scheme, sets)
            };
            self.set_target(scheme, next);
        }
        let estimate = session_estimate_g(sets)?;
        let is_clean = target.finding || sets.iter().all(SetRecord::met);
        if is_comeback && is_clean && self.mark.come_back(estimate) {
            return Some(Scored {
                outcome: Outcome::Held,
                change: None,
            });
        }
        let change = (self.mark.credited_g > 0).then(|| change_bp(self.mark.credited_g, estimate));
        let lenient = rough || target.eased;
        let strictness = if lenient { Strictness::Lenient } else { Strictness::Full };
        Some(Scored {
            outcome: self.mark.score(estimate, strictness),
            change,
        })
    }

    /// Brings every range's target down for the break this session ends, so the ones not trained today don't ask for the
    /// loads from before it.
    fn ease(&mut self) {
        self.is_back = false;
        let away = std::mem::take(&mut self.away);
        let first = std::iter::once((&self.scheme, &mut self.target));
        for (scheme, target) in first.chain(self.others.iter_mut().map(|(scheme, target)| (&*scheme, target))) {
            *target = time_off::after_time_off(target, scheme, away);
            // brought down by the app: it never counts as a decline
            target.eased |= is_long(away) && !target.finding;
        }
    }

    fn adapted(&mut self) {
        self.target.tops = 0;
        self.others.iter_mut().for_each(|(_, target)| target.tops = 0);
    }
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
    /// Every day any plan ever held, as it was last: a session may have begun on a device that knew only an older plan.
    held_days: Vec<DayPlan>,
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
            held_days: Vec::new(),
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
            Event::Known { exercise, load_g } => self.know(*exercise, *load_g, at),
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

    /// The target of `lift` for a session begun at `now`: the one kept ready, adjusted for the time away. A long break
    /// lightens the first session of every exercise, not only the first day back.
    fn target_at(&self, lift: &Lift, now: i64) -> Target {
        let Some(state) = self.exercise(lift.exercise) else {
            return Target::unknown(&lift.scheme);
        };
        // a load given since the break is the one they lift now
        let is_told = state.known_at > self.last_at;
        let away = if is_told {
            0
        } else {
            self.days_away(now).unwrap_or(0).max(state.away)
        };
        time_off::after_time_off(&state.target_in(&lift.scheme), &lift.scheme, away)
    }

    /// Notes for every exercise the break that ends with a session begun at `now`.
    fn come_back(&mut self, now: i64) {
        let away = self.days_away(now).unwrap_or(0);
        if !is_long(away) {
            return;
        }
        let last_at = self.last_at;
        for state in self.exercises.values_mut().filter(|state| state.last.is_some()) {
            state.is_back = true;
            if state.known_at <= last_at {
                state.away = state.away.max(away);
            }
        }
    }

    /// The set to do now, or `None` when every set of the day is done or no session is under way.
    #[must_use]
    pub fn upcoming(&self) -> Option<Upcoming> {
        self.live()?.upcoming()
    }

    /// Takes up `plan`. An exercise already trained keeps its mark, and its load too unless its rep range changes. An untouched first cycle is measured again for the new days, and the day that was next stays next when
    /// the plan still has it.
    fn adopt(&mut self, profile: Option<Profile>, plan: Plan) {
        let mut first: BTreeMap<Exercise, Scheme> = BTreeMap::new();
        for Lift { exercise, scheme } in plan.lifts() {
            first.entry(exercise).or_insert(scheme);
        }
        for (exercise, scheme) in first {
            let state = self.exercises.entry(exercise);
            state.or_insert_with(|| ExerciseState::new(scheme)).take_up(scheme);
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
            self.held_days.retain(|held| held.day != day.day);
            self.held_days.push(day.clone());
            if let (Day::Own(id), Some(name)) = (day.day, &day.name) {
                self.day_names.insert(id, name.clone());
            }
        }
        self.profile = profile;
        self.plan = plan;
    }

    /// Starts `exercise` from the load the person usually lifts, in the session under way too.
    fn know(&mut self, exercise: Exercise, load_g: u32, at: i64) {
        let Some(state) = self.exercises.get_mut(&exercise) else {
            return;
        };
        state.target = Target::known(&state.scheme, load_g);
        state.others.clear();
        state.away = 0;
        state.known_at = Some(at);
        let live = self.open.iter_mut().flat_map(|live| &mut live.lifts);
        for (lift, target) in live.filter(|(lift, _)| lift.exercise == exercise) {
            *target = state.target_in(&lift.scheme);
        }
    }

    /// The session `record` begins; `None` when no plan ever had its day.
    fn start(&self, record: &Record, day: Day, condition: Condition) -> Option<Live> {
        let ready = |lift: &Lift| (*lift, self.target_at(lift, record.at));
        let held = || self.held_days.iter().find(|held| held.day == day);
        Some(Live {
            id: record.id.clone(),
            day,
            condition,
            started_at: record.at,
            last_at: record.at,
            sets: Vec::new(),
            lifts: self.plan.day(day).or_else(held)?.lifts.iter().map(ready).collect(),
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
        self.come_back(live.started_at);
        let credit = self.credit(&live);
        let before = self.cycle;
        let (after, movement) = before.advance(score::session_outcome(&credit.outcomes), self.adapted(), credit.ground);
        match movement {
            Move::Adapted => {
                self.exercises.values_mut().for_each(ExerciseState::adapted);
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
            let Some(state) = self.exercises.get_mut(&exercise) else {
                continue;
            };
            let Some(scored) = state.credit(live, &live.sets_of(exercise), (&scheme, &target)) else {
                continue;
            };
            credit.outcomes.push(scored.outcome);
            let most = |change: &i64| credit.headline.is_none_or(|(_, most)| change.abs() > most.abs());
            if let Some(change) = scored.change.filter(most) {
                credit.headline = Some((exercise, change));
            }
            let under = |mark: &u32| state.mark.credited_g < *mark;
            let lost = earned.and_then(|marks| marks.get(&exercise)).is_none_or(under);
            if scored.outcome == Outcome::Declined && main.contains(&exercise) && lost {
                credit.ground = Ground::Lost;
            }
        }
        credit
    }

    /// Whether the next session won fills the cycle: the person's own length does when they set one, and otherwise
    /// every main lift having adapted.
    fn adapted(&self) -> Adapted {
        // in the range it has where it is the main lift: another day may train it in another one
        let ready = |lift: &Lift| {
            self.exercise(lift.exercise)
                .is_some_and(|state| state.target_in(&lift.scheme).adapted(&lift.scheme))
        };
        let full = match self.plan.cycle {
            Some(length) => self.cycle.step + 1 >= length,
            None => self.plan.days.iter().filter_map(|day| day.lifts.first()).all(ready),
        };
        if full { Adapted::Yes } else { Adapted::NotYet }
    }
}

/// Whether a break of `days` is long enough to come back lighter.
fn is_long(days: u32) -> bool {
    time_off::comeback_percent(days) != Some(100)
}

/// What one exercise came to, and how far from its mark, in basis points; no change on a first or a lighter one.
struct Scored {
    outcome: Outcome,
    change: Option<i64>,
}

/// What a session's exercises came to.
struct Credit {
    outcomes: Vec<Outcome>,
    headline: Option<(Exercise, i64)>,
    ground: Ground,
}
