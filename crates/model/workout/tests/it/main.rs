/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.588698
+ Revised: 	2026/12/23 15:31:05.928394
*/

//! The log and what it adds up to.

mod import;
mod journal;
mod levels;
mod plans;

use kartres_training::{Feel, Move, SetRecord};
use kartres_workout::{Condition, Day, Event, Exercise, Journal, Live, Record, Training, Upcoming};

const DAY_S: i64 = 86_400;

fn record(id: impl Into<String>, at: i64, event: Event) -> Record {
    Record {
        id: id.into(),
        at,
        event,
    }
}

fn done(next: &Upcoming, feel: Feel) -> SetRecord {
    SetRecord {
        load_g: next.load_g,
        reps: next.reps,
        target: next.reps,
        feel,
        work_s: 40,
        rest_s: 90,
    }
}

/// Trains one whole day at `at`, answering each set with what `set` makes of it.
fn train_with(log: &mut Journal, at: i64, condition: Condition, set: impl Fn(&Upcoming) -> SetRecord) -> Training {
    let session = format!("r{:04}", log.records().len());
    let day = log.training().next_day;
    log.add([record(&session, at, Event::Started { day, condition })]);
    while let Some(next) = log.training().upcoming() {
        let event = Event::Set {
            session: session.clone(),
            exercise: next.exercise,
            set: set(&next),
        };
        log.add([record(format!("r{:04}", log.records().len()), at, event)]);
    }
    let end = format!("r{:04}", log.records().len());
    log.add([record(end, at + 3_000, Event::Ended { session })]);
    log.training().clone()
}

/// Trains one whole day at `at`, answering every set with `feel`.
fn train(log: &mut Journal, at: i64, feel: Feel) -> Training {
    train_with(log, at, Condition::Usual, |next| done(next, feel))
}

#[test]
fn a_session_runs_through_the_day_and_moves_the_mascot() {
    let training = train(&mut Journal::default(), 1_000, Feel::Hard);
    let session = training.past.last().expect("a finished session");
    assert_eq!((session.day, session.minutes(), session.sets.len()), (Day::Push, 50, 8));
    assert_eq!((session.movement, session.headline), (Move::Charged, None));
    assert_eq!(session.exercises().len(), 3);
    assert_eq!(
        (training.sessions, training.next_day, training.cycle.step),
        (1, Day::Pull, 1)
    );
    assert!(training.live().is_none());
    assert_eq!(training.session(&session.id), Some(session));
}

#[test]
fn a_lifter_who_keeps_progressing_adapts() {
    let mut log = Journal::default();
    for i in 0..40 {
        train(&mut log, i * 2 * DAY_S, if i < 3 { Feel::Hard } else { Feel::Solid });
    }
    let moves: Vec<Move> = log.training().past.iter().map(|s| s.movement).collect();
    assert!(moves.contains(&Move::Adapted), "{moves:?}");
    assert!(
        !moves.contains(&Move::Slipped) && !moves.contains(&Move::Regressed),
        "{moves:?}"
    );
}

#[test]
fn an_open_session_is_found_again_after_a_restart() {
    let mut log = Journal::default();
    train(&mut log, 0, Feel::Hard);
    let open = Journal::new(log.records()[..3].to_vec());
    let next = open.training().upcoming().expect("sets left");
    assert_eq!((next.exercise, next.number), (Exercise::BenchPress, 3));
}

#[test]
fn a_session_forgotten_open_ends_when_it_was_left() {
    let mut log = Journal::default();
    train(&mut log, 0, Feel::Hard);
    let mut open = Journal::new(log.records()[..3].to_vec());
    assert!(open.training().forgotten(3_600).is_empty());
    let forgotten = open.training().forgotten(DAY_S);
    assert_eq!(forgotten, [("r0000".to_owned(), 0)]);
    for (session, at) in forgotten {
        open.add([record("z", at, Event::Ended { session })]);
    }
    assert_eq!((open.training().sessions, open.training().last_at), (1, Some(0)));
}

#[test]
fn a_session_without_a_set_leaves_no_trace() {
    let log = Journal::new([
        record(
            "a",
            5,
            Event::Started {
                day: Day::Push,
                condition: Condition::Usual,
            },
        ),
        record("b", 5, Event::Ended { session: "a".into() }),
    ]);
    let training = log.training();
    assert_eq!((training.sessions, training.last_at, training.past.len()), (0, None, 0));
    assert!(training.open.is_empty());
}

#[test]
fn time_away_lightens_the_session_kept_ready() {
    let mut log = Journal::default();
    for i in 0..3 {
        train(&mut log, i * 4_000, Feel::Hard);
    }
    let training = log.training();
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
fn a_session_open_while_the_plan_changes_goes_on_as_it_began() {
    let mut log = Journal::new([record(
        "open",
        0,
        Event::Started {
            day: Day::Push,
            condition: Condition::Usual,
        },
    )]);
    let before = log.training().live().cloned().expect("open");
    log.add([plans::planned(plans::profile(2, kartres_workout::Equipment::Body, &[]))]);
    let live = log.training().live().expect("still open");
    assert_eq!((live.minutes(), live), (before.minutes(), &before));
    assert!(live.minutes() > 0);
    assert_eq!(live.upcoming().map(|next| next.exercise), Some(Exercise::BenchPress));
    assert_eq!(log.training().open("open"), Some(live));
    assert!(log.training().open("other").is_none_or(|_: &Live| false));
}
