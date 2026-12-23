/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:42.799552
+ Revised: 	2026/12/23 13:28:35.825845
*/

//! Plans made from answers, and logs that hold them.

use crate::train;
use kartres_training::Feel;
use kartres_workout::{Area, Day, Equipment, Event, Exercise, Experience, Goal, Plan, Profile, Record, Training};

fn profile(days: u8, equipment: Equipment, sore: &[Area]) -> Profile {
    Profile {
        goal: Goal::Muscle,
        days,
        experience: Experience::New,
        equipment,
        sore: sore.to_vec(),
    }
}

fn planned(profile: Profile) -> Record {
    let plan = Plan::make(&profile);
    Record {
        id: "plan".into(),
        at: 0,
        event: Event::Planned { profile, plan },
    }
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
        let mut log = vec![planned(answers.clone())];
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
    let training = Training::replay([&record]);
    assert_eq!((training.next_day, training.cycle.length), (Day::UpperA, 12));
}

#[test]
fn a_known_weight_is_lifted_at_once() {
    let mut training = Training::default();
    let mut apply = |id: &str, event| {
        training.apply(&Record {
            id: id.into(),
            at: 0,
            event,
        });
    };
    apply("a", Event::Started { day: Day::Push });
    let bench = Exercise::BenchPress;
    apply(
        "b",
        Event::Known {
            exercise: bench,
            load_g: 70_000,
        },
    );
    let next = training.upcoming().expect("a set");
    assert_eq!(
        (next.exercise, next.load_g, next.reps, next.finding),
        (bench, 70_000, 8, false)
    );
}

#[test]
fn a_session_open_while_the_plan_changes_goes_on_as_it_began() {
    let mut training = Training::default();
    training.apply(&Record {
        id: "open".into(),
        at: 0,
        event: Event::Started { day: Day::Push },
    });
    let before = training.live.clone().expect("open");
    training.apply(&planned(profile(2, Equipment::Body, &[])));
    let live = training.live.as_ref().expect("still open");
    assert_eq!((live.minutes(), live), (before.minutes(), &before));
    assert!(live.minutes() > 0);
    assert_eq!(
        training.upcoming().map(|next| next.exercise),
        Some(Exercise::BenchPress)
    );
}

#[test]
fn a_new_plan_keeps_the_loads_already_won() {
    let mut log = Vec::new();
    let before = train(&mut log, 0, Feel::Hard);
    let won = before.exercise(Exercise::BenchPress).expect("trained").clone();
    let mut answers = profile(4, Equipment::Gym, &[]);
    answers.goal = Goal::Strength;
    let mut training = before;
    training.apply(&planned(answers));
    let state = training.exercise(Exercise::BenchPress).expect("still there");
    assert_eq!((state.target.load_g, &state.mark), (won.target.load_g, &won.mark));
    assert_eq!((state.target.reps, training.cycle.step), (6, 1));
}
