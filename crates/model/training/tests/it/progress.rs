/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.943675
+ Revised: 	2026/12/23 15:30:58.907126
*/

use crate::{BENCH, set};
use kartres_training::{Feel, Target};

const KNOWN: Target = Target {
    load_g: 60_000,
    reps: 8,
    finding: false,
    fails: 0,
    tops: 0,
    eased: false,
};

fn three(load_g: u32, reps: u32, target: u32, feel: Feel) -> [kartres_training::SetRecord; 3] {
    [set(load_g, reps, target, feel); 3]
}

#[test]
fn reps_climb_then_the_load_does() {
    let nine = KNOWN.after(&BENCH, &three(60_000, 8, 8, Feel::Solid));
    assert_eq!((nine.load_g, nine.reps), (60_000, 9));
    let ten = nine.after(&BENCH, &three(60_000, 9, 9, Feel::Hard));
    let heavier = ten.after(&BENCH, &three(60_000, 10, 10, Feel::Hard));
    assert_eq!((heavier.load_g, heavier.reps, heavier.tops), (62_500, 8, 1));
}

#[test]
fn easy_sessions_climb_two_reps() {
    assert_eq!(KNOWN.after(&BENCH, &three(60_000, 8, 8, Feel::Easy)).reps, 10);
}

#[test]
fn a_maximal_or_unfinished_session_repeats() {
    assert_eq!(KNOWN.after(&BENCH, &three(60_000, 8, 8, Feel::Limit)), KNOWN);
    assert_eq!(KNOWN.after(&BENCH, &[set(60_000, 8, 8, Feel::Solid)]), KNOWN);
    assert_eq!(KNOWN.after(&BENCH, &[]), KNOWN);
}

#[test]
fn a_lighter_session_than_planned_does_not_climb() {
    assert_eq!(KNOWN.after(&BENCH, &three(50_000, 8, 8, Feel::Easy)), KNOWN);
}

#[test]
fn two_failed_sessions_bring_the_load_down() {
    let once = Target { tops: 1, ..KNOWN }.after(&BENCH, &three(60_000, 6, 8, Feel::Limit));
    assert_eq!((once.load_g, once.fails, once.tops), (60_000, 1, 0));
    let twice = once.after(&BENCH, &three(60_000, 6, 8, Feel::Limit));
    assert_eq!((twice.load_g, twice.reps, twice.fails), (55_000, 8, 0));
}

#[test]
fn the_top_of_the_range_twice_is_an_adaptation() {
    let top = Target {
        reps: 10,
        tops: 1,
        ..KNOWN
    };
    assert!(!top.adapted(&BENCH));
    assert!(top.after(&BENCH, &three(60_000, 10, 10, Feel::Solid)).adapted(&BENCH));
}

#[test]
fn the_next_set_answers_the_last_one() {
    let next = |s| KNOWN.next_set(&BENCH, &[s]);
    assert_eq!(KNOWN.next_set(&BENCH, &[]), Some((60_000, 8)));
    assert_eq!(next(set(60_000, 8, 8, Feel::Hard)), Some((60_000, 8)));
    assert_eq!(next(set(60_000, 8, 8, Feel::Nothing)), Some((62_500, 8)));
    assert_eq!(next(set(60_000, 8, 10, Feel::Limit)), Some((60_000, 8)));
    assert_eq!(next(set(60_000, 6, 8, Feel::Limit)), Some((57_500, 8)));
    assert_eq!(KNOWN.next_set(&BENCH, &three(60_000, 8, 8, Feel::Solid)), None);
}

#[test]
fn an_unknown_load_is_found_set_by_set() {
    let start = Target::unknown(&BENCH);
    let mut done = vec![set(20_000, 8, 8, Feel::Nothing)];
    assert_eq!(start.next_set(&BENCH, &done), Some((25_000, 8)));
    done.push(set(25_000, 8, 8, Feel::Easy));
    assert_eq!(start.next_set(&BENCH, &done), Some((27_500, 8)));
    done.push(set(27_500, 8, 8, Feel::Solid));
    assert_eq!(start.next_set(&BENCH, &done), Some((30_000, 8)));
    done.push(set(30_000, 8, 8, Feel::Hard));
    assert_eq!(start.next_set(&BENCH, &done), None);
    let found = start.after(&BENCH, &done);
    assert_eq!((found.load_g, found.finding), (30_000, false));
}

#[test]
fn a_search_that_never_got_hard_goes_on_next_time() {
    let start = Target::unknown(&BENCH);
    let done: Vec<_> = (0..6).map(|i| set(20_000 + i * 5_000, 8, 8, Feel::Nothing)).collect();
    assert_eq!(start.next_set(&BENCH, &done), None);
    let after = start.after(&BENCH, &done);
    assert_eq!((after.load_g, after.finding), (45_000, true));
}
