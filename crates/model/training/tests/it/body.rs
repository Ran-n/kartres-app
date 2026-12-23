/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:42.372170
+ Revised: 	2026/12/23 15:30:57.158844
*/

//! Exercises done with the body alone.

use crate::set;
use kartres_training::strength::session_estimate_g;
use kartres_training::{Feel, Kit, Rules, Scheme, Target, time_off::after_time_off};

const PUSH_UP: Scheme = Scheme {
    kit: Kit::Body,
    sets: 3,
    reps: (6, 15),
    rest_s: 90,
    rules: Rules::USUAL,
};

fn at(reps: u32) -> Target {
    Target {
        reps,
        finding: false,
        ..Target::unknown(&PUSH_UP)
    }
}

#[test]
fn the_first_session_climbs_in_reps_until_it_is_hard() {
    let first = Target::unknown(&PUSH_UP);
    assert_eq!(first.next_set(&PUSH_UP, &[]), Some((0, 6)));
    let mut done = vec![set(0, 6, 6, Feel::Nothing)];
    assert_eq!(first.next_set(&PUSH_UP, &done), Some((0, 11)));
    done.push(set(0, 11, 11, Feel::Easy));
    assert_eq!(first.next_set(&PUSH_UP, &done), Some((0, 14)));
    done.push(set(0, 14, 14, Feel::Hard));
    assert_eq!(first.next_set(&PUSH_UP, &done), None);
    let next = first.after(&PUSH_UP, &done);
    assert_eq!((next.load_g, next.reps, next.finding), (0, 14, false));
}

#[test]
fn someone_who_manages_three_starts_from_three() {
    let done = [
        set(0, 3, 6, Feel::Limit),
        set(0, 3, 3, Feel::Hard),
        set(0, 3, 3, Feel::Hard),
    ];
    let next = Target::unknown(&PUSH_UP).after(&PUSH_UP, &done);
    assert_eq!(next.reps, 3);
    let again = next.after(&PUSH_UP, &[set(0, 3, 3, Feel::Hard); 3]);
    assert_eq!((again.reps, again.fails), (4, 0));
}

#[test]
fn the_reps_go_on_past_the_top_and_six_won_adapt() {
    let mut target = at(12);
    for _ in 0..5 {
        target = target.after(&PUSH_UP, &[set(0, target.reps, target.reps, Feel::Solid); 3]);
    }
    assert_eq!((target.reps, target.adapted(&PUSH_UP)), (17, false));
    let next = target.after(&PUSH_UP, &[set(0, 17, 17, Feel::Solid); 3]);
    assert_eq!((next.reps, next.adapted(&PUSH_UP)), (18, true));
}

#[test]
fn two_failed_sessions_and_time_away_take_reps_off() {
    let bad = [set(0, 4, 10, Feel::Limit); 3];
    let once = at(10).after(&PUSH_UP, &bad);
    assert_eq!((once.reps, once.fails), (10, 1));
    assert_eq!(once.after(&PUSH_UP, &bad).reps, 9);
    assert_eq!(after_time_off(&at(10), &PUSH_UP, 60).reps, 8);
    assert!(after_time_off(&at(10), &PUSH_UP, 200).finding);
}

#[test]
fn more_reps_are_more_strength_even_in_long_sets() {
    let ten = session_estimate_g(&[set(0, 10, 10, Feel::Hard)]);
    let longer = session_estimate_g(&[set(0, 10, 10, Feel::Hard), set(0, 14, 14, Feel::Hard)]);
    assert!(longer > ten && ten > Some(0));
}

#[test]
fn a_known_weight_is_not_searched_for() {
    let bench = Scheme {
        kit: Kit::Barbell,
        ..PUSH_UP
    };
    let target = Target::known(&bench, 61_300);
    assert_eq!((target.load_g, target.reps, target.finding), (62_500, 6, false));
}
