/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:42.799552
+ Revised: 	2026/12/24 13:47:20.772627
*/

//! Plans made from answers, and logs that hold them.

use crate::{record, train};
use kartres_training::Feel;
use kartres_workout::{
    Area, Condition, Day, Equipment, Event, Exercise, Experience, Goal, Journal, Plan, Profile, Record,
};

pub(crate) fn profile(days: u8, equipment: Equipment, sore: &[Area]) -> Profile {
    Profile {
        goal: Goal::Muscle,
        days,
        experience: Experience::New,
        equipment,
        sore: sore.to_vec(),
    }
}

pub(crate) fn planned(profile: Profile) -> Record {
    let plan = Plan::make(&profile);
    record("plan", 0, Event::Planned { profile, plan })
}

/// Every answer that changes a plan: each number of days, each equipment and each set of sore parts.
fn every_profile() -> impl Iterator<Item = Profile> {
    let parts_of = |mask: u32| {
        let parts = Area::ALL.into_iter().enumerate();
        parts
            .filter(move |(i, _)| mask >> i & 1 == 1)
            .map(|(_, area)| area)
            .collect::<Vec<_>>()
    };
    let sore = (0..1_u32 << Area::ALL.len()).map(parts_of);
    let equipped = sore.flat_map(|sore| Equipment::ALL.map(|equipment| (sore.clone(), equipment)));
    equipped.flat_map(|(sore, equipment)| Profile::DAYS.map(move |days| profile(days, equipment, &sore)))
}

#[test]
fn every_answer_gives_a_plan_that_spares_what_hurts() {
    for answers in every_profile() {
        let plan = Plan::make(&answers);
        assert!(!plan.days.is_empty(), "{answers:?}");
        assert!(plan.days.iter().all(|d| !d.lifts.is_empty()), "{answers:?}");
        let strains = |l: kartres_workout::Lift| l.exercise.strains().iter().any(|a| answers.sore.contains(a));
        assert!(!plan.lifts().any(strains), "{answers:?}");
    }
}

#[test]
fn the_days_give_the_split() {
    let days = |n| {
        Plan::make(&profile(n, Equipment::Gym, &[]))
            .days
            .iter()
            .map(|d| d.day)
            .collect::<Vec<_>>()
    };
    assert_eq!(days(2), [Day::FullA, Day::FullB]);
    assert_eq!(days(4), [Day::UpperA, Day::LowerA, Day::UpperB, Day::LowerB]);
    assert_eq!(days(6), [Day::Push, Day::Pull, Day::Legs]);
}

#[test]
fn a_sore_knee_swaps_the_squat_and_says_so_once() {
    let plan = Plan::make(&profile(3, Equipment::Gym, &[Area::Knees]));
    assert_eq!(plan.days[0].main_lift(), Some(Exercise::HipThrust));
    let squats: Vec<_> = plan.swaps.iter().filter(|s| s.from == Exercise::Squat).collect();
    assert_eq!(squats.len(), 1);
    assert_eq!((squats[0].to, squats[0].area), (Some(Exercise::HipThrust), Area::Knees));
}

#[test]
fn every_plan_can_be_trained_and_adapts() {
    for answers in every_profile().filter(|p| p.sore.is_empty()) {
        let mut log = Journal::new([planned(answers.clone())]);
        let feel = |i| if i < 6 { Feel::Hard } else { Feel::Solid };
        let last = (0..45).map(|i| train(&mut log, i * 2 * crate::DAY_S, feel(i))).last();
        assert!(last.expect("sessions").cycle.level > 1, "{answers:?}");
    }
}

#[test]
fn a_record_keeps_the_whole_plan() {
    let record = planned(profile(4, Equipment::Dumbbells, &[Area::Wrists]));
    let line = record.to_line().expect("json");
    assert_eq!(Record::from_line(&line).expect("a record"), record);
    let log = Journal::new([record]);
    let training = log.training();
    assert_eq!((training.next_day, training.cycle.length), (Day::UpperA, 12));
}

#[test]
fn a_known_weight_is_lifted_at_once() {
    let bench = Exercise::BenchPress;
    let known = Event::Known {
        exercise: bench,
        load_g: 70_000,
    };
    let log = Journal::new([
        record(
            "a",
            0,
            Event::Started {
                day: Day::Push,
                condition: Condition::Usual,
            },
        ),
        record("b", 0, known),
    ]);
    let next = log.training().upcoming().expect("a set");
    assert_eq!(
        (next.exercise, next.load_g, next.reps, next.finding),
        (bench, 70_000, 8, false)
    );
}

#[test]
fn a_new_plan_keeps_the_strength_already_won() {
    let mut log = Journal::default();
    let before = train(&mut log, 0, Feel::Hard);
    let won = before.exercise(Exercise::BenchPress).expect("trained");
    let mut answers = profile(4, Equipment::Gym, &[]);
    answers.goal = Goal::Strength;
    let plan = Plan::make(&answers);
    log.add([record("s", 9_000, Event::Planned { profile: answers, plan })]);
    let training = log.training();
    let state = training.exercise(Exercise::BenchPress).expect("still there");
    // fewer reps take a heavier load for the same strength
    assert!(state.target.load_g > won.target.load_g);
    assert_eq!(state.mark, won.mark);
    assert_eq!((state.target.reps, training.cycle.step), (4, 1));

    // and the first range goes on from where it was left
    let first = profile(4, Equipment::Gym, &[]);
    let plan = Plan::make(&first);
    log.add([record("t", 9_001, Event::Planned { profile: first, plan })]);
    let back = log
        .training()
        .exercise(Exercise::BenchPress)
        .expect("still there")
        .target;
    assert_eq!(back.load_g, won.target.load_g);
}

#[test]
fn an_adaptation_moves_the_main_lifts_on_and_spares_what_hurts() {
    let well = profile(3, Equipment::Gym, &[]);
    let plan = Plan::make(&well);
    let harder = plan.harder(&well).expect("a harder plan");
    assert_eq!(harder.harder[0], (Exercise::Squat, Exercise::FrontSquat));
    assert_eq!(harder.days[0].main_lift(), Some(Exercise::FrontSquat));
    assert_eq!(harder.days[0].lifts[1..], plan.days[0].lifts[1..]);

    let sore = profile(3, Equipment::Gym, &Area::ALL);
    let spared = Plan::make(&sore);
    let strains = |plan: &Plan| plan.lifts().any(|l| !l.exercise.strains().is_empty());
    assert!(!spared.harder(&sore).is_some_and(|plan| strains(&plan)));

    let own = Plan { own: true, ..plan };
    assert_eq!(own.harder(&well), None);
}

#[test]
fn harder_plans_come_to_an_end() {
    for answers in every_profile() {
        let mut plan = Plan::make(&answers);
        let mut steps = 0;
        while let Some(next) = plan.harder(&answers) {
            plan = next;
            steps += 1;
            assert!(steps < 10, "{answers:?}");
        }
    }
}
