/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:44.357701
+ Revised: 	2026/12/23 14:59:44.357701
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
