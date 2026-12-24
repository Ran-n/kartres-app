/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:42:57.719971
+ Revised: 	2026/12/24 12:39:33.193630
*/

//! A routine being written.

use dioxus::prelude::ReadableExt;
use kartres_i18n::{Strings, fill};
use kartres_storage::new_number;
use kartres_training::{Kit, Scheme};
use kartres_ui_shared::App;
use kartres_ui_shared::words::{day_name, exercise_name};
use kartres_workout::{
    Craft, Day, DayPlan, Equipment, Event, Exercise, Experience, Goal, Lift, Plan, Profile, Training, WrittenDay,
    WrittenLift, plain_name,
};

/// The most days a routine has.
const MOST_DAYS: usize = 14;

/// The routine as it stands, with the exercises made for it and the loads a coach wrote.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    /// Its days, all the person's own.
    pub days: Vec<DayPlan>,
    /// The sessions won in a cycle; `None` lets the results decide.
    pub cycle: Option<u32>,
    /// The exercises made while writing it.
    pub crafts: Vec<Craft>,
    loads: Vec<(Exercise, u32)>,
}

impl Draft {
    /// The plan in use, to change. The app's own days become the person's, under the names they had.
    pub fn new(words: &Strings, training: &Training) -> Self {
        let own = |day: &DayPlan| {
            let named = matches!(day.day, Day::Own(_));
            DayPlan {
                day: if named { day.day } else { Day::Own(new_number()) },
                name: Some(day_name(words, training, day.day)),
                lifts: day.lifts.clone(),
            }
        };
        Self {
            days: training.plan.days.iter().map(own).collect(),
            cycle: training.plan.cycle,
            ..Self::default()
        }
    }

    /// A coach's text. An exercise the app or the person already has is taken by its name, in the language shown or in
    /// any other; the rest are made.
    pub fn read(written: Vec<WrittenDay>, day_words: &str, training: &Training) -> Self {
        let mut draft = Self::default();
        for day in written.into_iter().take(MOST_DAYS) {
            draft.add_day(day_words);
            let at = draft.days.len() - 1;
            if !day.name.is_empty() {
                draft.days[at].name = Some(day.name);
            }
            for lift in day.lifts {
                draft.add_written(at, &lift, training);
            }
        }
        draft
    }

    fn add_written(&mut self, day: usize, lift: &WrittenLift, training: &Training) {
        let exercise = self.find(&lift.name, training).unwrap_or_else(|| self.make(&lift.name));
        self.add(day, exercise, training);
        let Some(added) = self.days[day].lifts.iter_mut().find(|l| l.exercise == exercise) else {
            return;
        };
        added.scheme.sets = lift.sets;
        added.scheme.reps = lift.reps.unwrap_or(added.scheme.reps);
        added.scheme.rest_s = lift.rest_s.unwrap_or(added.scheme.rest_s);
        self.loads.extend(lift.load_g.map(|load_g| (exercise, load_g)));
    }

    fn find(&self, name: &str, training: &Training) -> Option<Exercise> {
        let name = plain_name(name);
        let own = self.crafts.iter().chain(training.crafts.values());
        let own = own.map(|craft| (craft.name.as_str(), Exercise::Own(craft.id)));
        let texts = kartres_i18n::Lang::ALL.into_iter().map(|lang| lang.strings().exercises);
        let known = texts.flat_map(|names| names.into_iter().zip(Exercise::ALL.iter().copied()));
        own.chain(known).find(|(n, _)| plain_name(n) == name).map(|(_, e)| e)
    }

    /// An exercise nobody knows: on a machine until the person says otherwise.
    fn make(&mut self, name: &str) -> Exercise {
        let craft = Craft {
            id: new_number(),
            name: name.into(),
            kit: Kit::Machine,
            strains: Vec::new(),
        };
        let exercise = Exercise::Own(craft.id);
        self.crafts.push(craft);
        exercise
    }

    /// The name of `exercise`, of those made here too.
    pub fn name(&self, words: &Strings, training: &Training, exercise: Exercise) -> String {
        let made = self.crafts.iter().find(|craft| Exercise::Own(craft.id) == exercise);
        made.map_or_else(|| exercise_name(words, training, exercise), |craft| craft.name.clone())
    }

    /// Adds a day, named by its number.
    pub fn add_day(&mut self, words: &str) {
        if self.days.len() < MOST_DAYS {
            self.days.push(DayPlan {
                day: Day::Own(new_number()),
                name: Some(fill(words, &[&(self.days.len() + 1).to_string()])),
                lifts: Vec::new(),
            });
        }
    }

    /// Adds `exercise` to the day at `day`, trained as the person's goal asks; nothing when it is there already.
    pub fn add(&mut self, day: usize, exercise: Exercise, training: &Training) {
        let kit = self
            .crafts
            .iter()
            .find(|craft| Exercise::Own(craft.id) == exercise)
            .map_or_else(|| training.kit(exercise), |craft| craft.kit);
        let scheme = scheme(exercise, kit, training.profile.as_ref());
        let Some(day) = self.days.get_mut(day) else { return };
        if day.lifts.iter().all(|lift| lift.exercise != exercise) {
            day.lifts.push(Lift { exercise, scheme });
        }
    }

    /// Whether there is something to train.
    pub fn ready(&self) -> bool {
        self.days.iter().any(|day| !day.lifts.is_empty())
    }

    /// Logs the new exercises, the routine and the coach's loads. A day without exercises is left out.
    pub fn save(&self, app: App) {
        let kept = app.training().read().profile.clone();
        let profile = kept.unwrap_or(Profile {
            goal: Goal::Muscle,
            days: 3,
            experience: Experience::Some,
            equipment: Equipment::Gym,
            sore: Vec::new(),
        });
        let used: Vec<Exercise> = self
            .days
            .iter()
            .flat_map(|d| d.lifts.iter().map(|l| l.exercise))
            .collect();
        for craft in self
            .crafts
            .iter()
            .filter(|craft| used.contains(&Exercise::Own(craft.id)))
        {
            app.log(Event::Crafted(craft.clone()));
        }
        let plan = Plan {
            days: self
                .days
                .iter()
                .filter(|day| !day.lifts.is_empty())
                .map(in_order)
                .collect(),
            cycle: self.cycle,
            own: true,
            ..Plan::default()
        };
        app.log(Event::Planned { profile, plan });
        for &(exercise, load_g) in self.loads.iter().filter(|(exercise, _)| used.contains(exercise)) {
            app.log(Event::Known { exercise, load_g });
        }
    }
}

/// The day with every range from its fewest reps to its most, however it was typed.
fn in_order(day: &DayPlan) -> DayPlan {
    let mut day = day.clone();
    for Lift { scheme, .. } in &mut day.lifts {
        let (from, to) = scheme.reps;
        scheme.reps = (from.min(to), from.max(to));
    }
    day
}

fn scheme(exercise: Exercise, kit: Kit, profile: Option<&Profile>) -> Scheme {
    let (goal, experience) = profile.map_or((Goal::Muscle, Experience::Some), |p| (p.goal, p.experience));
    exercise.scheme(kit, goal, experience)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kartres_workout::read_plan;

    #[test]
    fn a_coachs_text_finds_what_is_known_and_makes_the_rest() {
        let text = "Push\nSupino 4x8-10 60 kg\nSled push 3x20 45s\nPull\nDominadas 3xAMRAP\nsled push 2x10";
        let draft = Draft::read(read_plan(text), "Day {}", &Training::default());
        let names: Vec<_> = draft.days.iter().map(|d| d.name.as_deref()).collect();
        assert_eq!(names, [Some("Push"), Some("Pull")]);
        let bench = draft.days[0].lifts[0];
        assert_eq!(
            (bench.exercise, bench.scheme.sets, bench.scheme.reps),
            (Exercise::BenchPress, 4, (8, 10))
        );
        assert_eq!(draft.loads, [(Exercise::BenchPress, 60_000)]);
        assert_eq!(draft.crafts.len(), 1);
        let sled = Exercise::Own(draft.crafts[0].id);
        assert_eq!(
            (draft.days[0].lifts[1].exercise, draft.days[1].lifts[1].exercise),
            (sled, sled)
        );
        assert_eq!(
            (draft.days[0].lifts[1].scheme.rest_s, draft.days[1].lifts[0].exercise),
            (45, Exercise::PullUp)
        );
    }

    #[test]
    fn a_range_typed_backwards_is_saved_as_a_range() {
        let mut day = Training::default().plan.days[0].clone();
        day.lifts[0].scheme.reps = (15, 12);
        assert_eq!(in_order(&day).lifts[0].scheme.reps, (12, 15));
    }

    #[test]
    fn the_plan_in_use_is_what_there_is_to_change() {
        let words = kartres_i18n::Lang::En.strings();
        let training = Training::default();
        let draft = Draft::new(words, &training);
        assert_eq!(draft.days.len(), training.plan.days.len());
        assert_eq!(draft.days[0].name.as_deref(), Some("Push day"));
        assert!(draft.ready() && !Draft::default().ready());
    }
}
