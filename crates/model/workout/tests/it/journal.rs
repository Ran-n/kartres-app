/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:44.120323
+ Revised: 	2026/12/23 14:59:44.120323
*/

//! The journal: any order gives the same state, and nothing is lost that this version can't read.

use crate::{DAY_S, record, train};
use kartres_training::{Feel, Kit};
use kartres_workout::{Activity, Area, Condition, Craft, Day, Event, Exercise, Journal, Record};

/// Two devices of one person, training at the same time.
fn two_devices() -> Vec<Record> {
    let mut phone = Journal::default();
    let mut web = Journal::default();
    for i in 0..3 {
        train(&mut phone, i * DAY_S, Feel::Solid);
        train(&mut web, i * DAY_S + 7, Feel::Hard);
    }
    let renamed = web.records().iter().map(|r| {
        let mut r = r.clone();
        r.id = format!("w{}", r.id);
        if let Event::Set { session, .. } | Event::Ended { session } = &mut r.event {
            *session = format!("w{session}");
        }
        r
    });
    phone.records().iter().cloned().chain(renamed).collect()
}

#[test]
fn any_order_and_any_doubling_give_the_same_state() {
    let records = two_devices();
    let whole = Journal::new(records.clone());
    assert_eq!(whole.training().sessions, 6);
    assert!(whole.training().open.is_empty());

    let mut backwards = Journal::default();
    for record in records.iter().rev() {
        assert_eq!(backwards.add([record.clone()]), 1);
        assert_eq!(backwards.add([record.clone()]), 0);
    }
    assert_eq!(backwards, whole);

    let mut halves = Journal::default();
    let (even, odd): (Vec<_>, Vec<_>) = records.into_iter().enumerate().partition(|(i, _)| i % 2 == 0);
    halves.add(odd.into_iter().map(|(_, r)| r));
    halves.add(even.into_iter().map(|(_, r)| r));
    assert_eq!(halves, whole);
}

#[test]
fn a_session_goes_with_its_sets_when_it_is_taken_back() {
    let mut log = Journal::default();
    let before = train(&mut log, 0, Feel::Hard);
    let mut with = log.clone();
    let after = train(&mut with, DAY_S, Feel::Hard);
    let id = after.past.last().expect("a session").id.clone();
    with.add([record("z", 2 * DAY_S, Event::Removed { record: id })]);
    assert_eq!(with.training(), &before);
}

#[test]
fn weight_cardio_and_own_exercises_are_kept_and_taken_back() {
    let craft = Craft {
        id: 7,
        name: "Sled push".into(),
        kit: Kit::Body,
        strains: vec![Area::Knees],
    };
    let run = Event::Cardio {
        activity: Activity::Running,
        minutes: 30,
        metres: 5_000,
    };
    let mut log = Journal::new([
        record("a", 1, Event::Weighed { grams: 80_500 }),
        record("b", 2, run),
        record("c", 3, Event::Crafted(craft)),
    ]);
    let training = log.training();
    assert_eq!((training.weights[0].grams, training.cardio[0].metres), (80_500, 5_000));
    assert_eq!(training.kit(Exercise::Own(7)), Kit::Body);
    log.add([record("d", 4, Event::Removed { record: "a".into() })]);
    assert!(log.training().weights.is_empty() && log.training().cardio.len() == 1);
}

#[test]
fn a_clock_set_back_does_not_put_a_set_before_its_session() {
    let session = String::from("a");
    let log = Journal::new([record(
        "a",
        5_000,
        Event::Started {
            day: Day::Push,
            condition: Condition::Usual,
        },
    )]);
    let end = Event::Ended { session };
    assert_eq!((log.moment(&end, 4_000), log.moment(&end, 6_000)), (5_000, 6_000));
    let other = Event::Weighed { grams: 1 };
    assert_eq!(log.moment(&other, 4_000), 4_000);
}

#[test]
fn a_record_survives_its_line() {
    let mut log = Journal::default();
    train(&mut log, 0, Feel::Easy);
    for record in log.records() {
        let line = record.to_line().expect("json");
        assert!(!line.contains('\n'));
        assert_eq!(&Record::from_line(&line).expect("a record"), record);
    }
    assert!(Record::from_line("{\"id\":").is_err());
}

/// The lines as they are on devices and on the server: a change that breaks one breaks people's history.
#[test]
fn the_lines_never_change() {
    let set = r#""set":{"load_g":60000,"reps":8,"target":8,"feel":"hard","work_s":40,"rest_s":90}"#;
    let lines = [
        r#"{"id":"a","at":1,"event":{"kind":"started","day":"full_a"}}"#.to_owned(),
        r#"{"id":"b","at":1,"event":{"kind":"started","day":{"own":9},"rough":true}}"#.to_owned(),
        format!(r#"{{"id":"c","at":1,"event":{{"kind":"set","session":"a","exercise":"bench_press",{set}}}}}"#),
        format!(r#"{{"id":"d","at":1,"event":{{"kind":"set","session":"a","exercise":{{"own":7}},{set}}}}}"#),
        r#"{"id":"e","at":1,"event":{"kind":"ended","session":"a"}}"#.to_owned(),
        r#"{"id":"f","at":1,"event":{"kind":"known","exercise":"squat","load_g":70000}}"#.to_owned(),
        r#"{"id":"g","at":1,"event":{"kind":"crafted","id":7,"name":"Sled","kit":"machine","strains":["knees"]}}"#
            .to_owned(),
        r#"{"id":"h","at":1,"event":{"kind":"weighed","grams":80500}}"#.to_owned(),
        r#"{"id":"i","at":1,"event":{"kind":"cardio","activity":"rowing","minutes":20,"metres":0}}"#.to_owned(),
        r#"{"id":"j","at":1,"event":{"kind":"removed","record":"h"}}"#.to_owned(),
    ];
    for line in lines {
        let record = Record::from_line(&line).expect("a record");
        assert!(!matches!(record.event, Event::Newer(_)), "{line}");
        assert_eq!(record.to_line().expect("json"), line);
    }
}

#[test]
fn what_a_later_version_wrote_is_kept_and_skipped() {
    let lines = [
        r#"{"id":"a","at":1,"event":{"kind":"slept","hours":8}}"#,
        r#"{"id":"b","at":2,"event":{"kind":"known","exercise":"moon_press","load_g":1}}"#,
    ];
    let records = lines.map(|line| Record::from_line(line).expect("a record"));
    let kept = |r: &Record, line: &str| {
        let written: serde_json::Value = serde_json::from_str(&r.to_line().expect("json")).expect("json");
        written == serde_json::from_str::<serde_json::Value>(line).expect("json")
    };
    assert!(records.iter().zip(lines).all(|(r, line)| kept(r, line)));
    assert_eq!(Journal::new(records).training(), Journal::default().training());
}
