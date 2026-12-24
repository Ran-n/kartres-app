/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:44.357701
+ Revised: 	2026/12/24 13:48:02.399739
*/

//! Levels won and lost, rough days and a cycle of the person's own length.

use crate::{DAY_S, done, plans, record, train, train_with};
use kartres_training::{Feel, Move, SetRecord};
use kartres_workout::{Condition, Day, DayPlan, Equipment, Event, Exercise, Journal, Plan, Upcoming};

/// A set far under what was asked, as after losing a lot of strength.
fn weak(next: &Upcoming) -> SetRecord {
    SetRecord {
        load_g: next.load_g / 2,
        ..done(next, Feel::Limit)
    }
}

/// A log that has just adapted, and the day after it.
fn adapted() -> (Journal, i64) {
    let mut log = Journal::default();
    for i in 0..60 {
        let training = train(&mut log, i * DAY_S, if i < 3 { Feel::Hard } else { Feel::Solid });
        if training.past.last().is_some_and(|s| s.movement == Move::Adapted) {
            return (log, (i + 1) * DAY_S);
        }
    }
    panic!("never adapted");
}

fn moves(log: &Journal) -> Vec<Move> {
    log.training().past.iter().map(|s| s.movement).collect()
}

#[test]
fn a_level_is_lost_when_the_lifts_that_earned_it_fall_back() {
    let (mut log, from) = adapted();
    assert_eq!(log.training().cycle.level, 2);
    let length = log.training().cycle.length;
    for i in 0..6 {
        train_with(&mut log, from + i * DAY_S, Condition::Usual, weak);
        if moves(&log).ends_with(&[Move::Regressed]) {
            break;
        }
    }
    let cycle = log.training().cycle;
    assert_eq!((cycle.level, cycle.step), (1, length - 1), "{:?}", moves(&log));
}

#[test]
fn coming_back_lighter_is_no_decline() {
    let (mut log, from) = adapted();
    let level = log.training().cycle.level;
    let back = from + 60 * DAY_S;
    for i in 0..20 {
        train(&mut log, back + i * DAY_S, Feel::Solid);
    }
    let since: Vec<Move> = moves(&log).split_off(moves(&log).len() - 20);
    assert!(
        !since.contains(&Move::Slipped) && !since.contains(&Move::Regressed),
        "{since:?}"
    );
    assert!(log.training().cycle.level >= level);
}

#[test]
fn every_exercise_comes_back_lighter_not_only_the_first_day() {
    let (mut log, from) = adapted();
    let back = from + 60 * DAY_S;
    for i in 0..3 {
        let training = log.training();
        let lift = training.next_plan().expect("a day").lifts[0];
        let kept = training
            .exercise(lift.exercise)
            .expect("trained")
            .target_in(&lift.scheme);
        let asked = training.opening(back + i * DAY_S).expect("a set");
        assert!(asked.load_g < kept.load_g, "day {i}: {asked:?} after {kept:?}");
        train(&mut log, back + i * DAY_S, Feel::Solid);
    }
    let again = log.training();
    let lift = again.next_plan().expect("a day").lifts[0];
    let kept = again.exercise(lift.exercise).expect("trained").target_in(&lift.scheme);
    let asked = again.opening(back + 3 * DAY_S).expect("a set");
    assert_eq!(asked.load_g, kept.load_g, "the second time it is no longer a comeback");
}

#[test]
fn a_weight_given_after_a_break_is_the_one_asked_for() {
    let (mut log, from) = adapted();
    let back = from + 120 * DAY_S;
    let second = log.training().plan.days[1].lifts[0].exercise;
    let first = log.training().next_plan().expect("a day").lifts[0].exercise;
    for (id, exercise) in [("k1", first), ("k2", second)] {
        let load_g = 100_000;
        log.add([record(id, back - 60, Event::Known { exercise, load_g })]);
    }
    for i in 0..3 {
        let next = log.training().opening(back + i * DAY_S).expect("a set");
        if [first, second].contains(&next.exercise) {
            assert_eq!((next.load_g, next.finding), (100_000, false), "day {i}");
        }
        train(&mut log, back + i * DAY_S, Feel::Solid);
    }
}

#[test]
fn a_lighter_weight_given_after_a_break_is_no_decline() {
    let (mut log, from) = adapted();
    let level = log.training().cycle.level;
    let back = from + 120 * DAY_S;
    let days = log.training().plan.days.clone();
    for (i, day) in days.iter().enumerate() {
        let exercise = day.lifts[0].exercise;
        let load_g = log.training().exercise(exercise).expect("trained").target.load_g / 2;
        log.add([record(
            format!("k{i}").as_str(),
            back - 60,
            Event::Known { exercise, load_g },
        )]);
    }
    for i in 0..9 {
        train(&mut log, back + i * DAY_S, Feel::Solid);
    }
    let since: Vec<Move> = moves(&log).split_off(moves(&log).len() - 9);
    let lost = |m: &Move| matches!(m, Move::Slipped | Move::Regressed);
    assert!(!since.iter().any(lost), "{since:?}");
    assert!(log.training().cycle.level >= level);
}

#[test]
fn coming_back_and_failing_the_lighter_load_still_counts() {
    let (mut log, from) = adapted();
    let back = from + 60 * DAY_S;
    for i in 0..9 {
        train_with(&mut log, back + i * DAY_S, Condition::Usual, |next| SetRecord {
            reps: 1,
            ..done(next, Feel::Limit)
        });
    }
    let since: Vec<Move> = moves(&log).split_off(moves(&log).len() - 9);
    assert!(
        since.iter().any(|m| matches!(m, Move::Slipped | Move::Regressed)),
        "{since:?}"
    );
}

#[test]
fn a_load_nobody_can_lift_once_comes_down() {
    let mut log = Journal::default();
    for i in 0..6 {
        train(&mut log, i * DAY_S, Feel::Hard);
    }
    let load = |log: &Journal| {
        log.training()
            .exercise(Exercise::BenchPress)
            .expect("trained")
            .target
            .load_g
    };
    let before = load(&log);
    for i in 6..15 {
        train_with(&mut log, i * DAY_S, Condition::Usual, |next| SetRecord {
            reps: 0,
            ..done(next, Feel::Limit)
        });
    }
    assert!(load(&log) < before);
}

#[test]
fn an_exercise_in_two_ranges_keeps_a_load_for_each() {
    let answers = plans::profile(3, Equipment::Gym, &[]);
    let mut plan = Plan::make(&answers);
    let first = plan.days[0].lifts[0];
    plan.days.truncate(2);
    for (day, reps) in plan.days.iter_mut().zip([(5, 5), (12, 12)]) {
        let scheme = kartres_training::Scheme { reps, ..first.scheme };
        day.lifts = vec![kartres_workout::Lift { scheme, ..first }];
    }
    let known = Event::Known {
        exercise: first.exercise,
        load_g: 100_000,
    };
    let mut log = Journal::new([
        record("p", 0, Event::Planned { profile: answers, plan }),
        record("q", 1, known),
    ]);
    let mut asked = Vec::new();
    for i in 1..5 {
        asked.push(
            log.training()
                .opening(i * DAY_S)
                .map(|next| (next.reps, next.load_g))
                .expect("a set"),
        );
        train(&mut log, i * DAY_S, Feel::Solid);
    }
    assert_eq!(asked.iter().map(|a| a.0).collect::<Vec<_>>(), [5, 12, 5, 12]);
    assert_eq!(asked[0].1, 100_000);
    assert!(asked[1].1 < 90_000, "{asked:?}");
    // after a long break the range trained second comes back lighter too, not with the load from before
    for i in 0..2 {
        let next = log.training().opening((90 + i) * DAY_S).expect("a set");
        let kept = asked[2 + usize::try_from(i).expect("small")].1;
        assert!(next.load_g < kept, "{next:?} after {kept}");
        train(&mut log, (90 + i) * DAY_S, Feel::Solid);
    }
    assert!(
        asked[2].1 > asked[0].1 && asked[3].1 > asked[1].1,
        "both climb: {asked:?}"
    );
}

#[test]
fn rough_days_never_cost_anything() {
    let (mut log, from) = adapted();
    let before = log.training().clone();
    for i in 0..9 {
        train_with(&mut log, from + i * DAY_S, Condition::Rough, weak);
    }
    let training = log.training();
    assert_eq!(training.cycle, before.cycle);
    let load = |t: &kartres_workout::Training| t.exercise(Exercise::BenchPress).expect("trained").target.load_g;
    assert_eq!(load(training), load(&before));
    assert_eq!(training.sessions, before.sessions + 9);
}

#[test]
fn a_cycle_of_ones_own_fills_at_its_length() {
    let answers = plans::profile(3, Equipment::Gym, &[]);
    let own = Exercise::Own(5);
    let bench = Plan::make(&answers).days[0].lifts[1];
    let day = |n: u64| DayPlan {
        day: Day::Own(n),
        name: Some(format!("Day {n}")),
        lifts: vec![kartres_workout::Lift { exercise: own, ..bench }],
    };
    let plan = Plan {
        days: vec![day(1), day(2)],
        cycle: Some(1),
        own: true,
        ..Plan::default()
    };
    let mut log = Journal::new([record("p", 0, Event::Planned { profile: answers, plan })]);
    let training = train(&mut log, DAY_S, Feel::Hard);
    assert_eq!((training.cycle.level, training.next_day), (2, Day::Own(2)));
    assert_eq!(training.day_names.get(&1).map(String::as_str), Some("Day 1"));
    assert_eq!(training.strength(own).len(), 1);
    assert_eq!(training.trained(), [own]);
}
