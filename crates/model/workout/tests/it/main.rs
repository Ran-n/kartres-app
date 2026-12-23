/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.588698
+ Revised: 	2026/12/23 13:14:39.488900
*/

//! The log and what it adds up to.

mod plans;

use kartres_training::{Feel, Move, SetRecord};
use kartres_workout::{Day, Event, Exercise, Record, Training};

const DAY_S: i64 = 86_400;

/// Trains one whole day at `at`, answering every set with `feel`, and appends the records.
pub(crate) fn train(log: &mut Vec<Record>, at: i64, feel: Feel) -> Training {
    let mut training = Training::replay(&*log);
    let mut push = |training: &mut Training, at: i64, event: Event| {
        let record = Record {
            id: format!("r{}", log.len()),
            at,
            event,
        };
        training.apply(&record);
        log.push(record);
    };
    let day = training.next_day;
    push(&mut training, at, Event::Started { day });
    while let Some(next) = training.upcoming() {
        let set = SetRecord {
            load_g: next.load_g,
            reps: next.reps,
            target: next.reps,
            feel,
            work_s: 40,
            rest_s: 90,
        };
        push(
            &mut training,
            at,
            Event::Set {
                exercise: next.exercise,
                set,
            },
        );
    }
    push(&mut training, at + 3_000, Event::Ended);
    training
}

#[test]
fn a_session_runs_through_the_day_and_moves_the_mascot() {
    let mut log = Vec::new();
    let training = train(&mut log, 1_000, Feel::Hard);
    let summary = training.summary.clone().expect("a finished session");
    assert_eq!((summary.day, summary.minutes, summary.sets), (Day::Push, 50, 8));
    assert_eq!((summary.movement, summary.headline), (Move::Charged, None));
    assert_eq!(
        (training.sessions, training.next_day, training.cycle.step),
        (1, Day::Pull, 1)
    );
    assert!(training.live.is_none());
}

#[test]
fn replaying_the_log_gives_the_same_state_even_with_doubled_records() {
    let mut log = Vec::new();
    let mut training = Training::default();
    for i in 0..12 {
        training = train(&mut log, i * 2 * DAY_S, Feel::Solid);
    }
    assert_eq!(Training::replay(&log), training);
    let doubled: Vec<_> = log.iter().flat_map(|r| [r.clone(), r.clone()]).collect();
    assert_eq!(Training::replay(&doubled), training);
}

#[test]
fn a_lifter_who_keeps_progressing_adapts() {
    let mut log = Vec::new();
    let mut moves = Vec::new();
    for i in 0..40 {
        let training = train(&mut log, i * 2 * DAY_S, if i < 3 { Feel::Hard } else { Feel::Solid });
        moves.push(training.summary.expect("a finished session").movement);
    }
    assert!(moves.contains(&Move::Adapted), "{moves:?}");
    assert!(!moves.contains(&Move::Slipped), "{moves:?}");
}

#[test]
fn an_open_session_is_found_again_after_a_restart() {
    let mut log = Vec::new();
    train(&mut log, 0, Feel::Hard);
    let open = &log[..3];
    let training = Training::replay(open);
    let next = training.upcoming().expect("sets left");
    assert_eq!((next.exercise, next.number), (Exercise::BenchPress, 3));
}

#[test]
fn a_session_without_a_set_leaves_no_trace() {
    let record = |id: &str, event| Record {
        id: id.into(),
        at: 5,
        event,
    };
    let log = [
        record("a", Event::Started { day: Day::Push }),
        record("b", Event::Ended),
    ];
    let training = Training::replay(&log);
    assert_eq!((training.sessions, training.last_at, training.summary), (0, None, None));
}

#[test]
fn time_away_lightens_the_session_kept_ready() {
    let mut log = Vec::new();
    for _ in Day::Push as usize..=Day::Legs as usize {
        train(&mut log, 0, Feel::Hard);
    }
    let training = Training::replay(&log);
    let opening = |days| training.opening(days * DAY_S).expect("a first set");
    let kept = training.exercise(Exercise::BenchPress).expect("trained").target;
    assert_eq!(
        (opening(5).exercise, opening(5).load_g),
        (Exercise::BenchPress, kept.load_g)
    );
    assert!(opening(100).load_g < kept.load_g);
    assert!(opening(200).finding);
}

#[test]
fn a_record_survives_its_line() {
    let mut log = Vec::new();
    train(&mut log, 0, Feel::Easy);
    for record in &log {
        let line = record.to_line().expect("json");
        assert!(!line.contains('\n'));
        assert_eq!(&Record::from_line(&line).expect("a record"), record);
    }
    assert!(Record::from_line("{\"id\":").is_err());
}
