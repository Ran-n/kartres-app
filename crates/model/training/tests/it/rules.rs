/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:42.967199
+ Revised: 	2026/12/23 14:59:42.967199
*/

//! The rules Pro mode changes, and what a rough day keeps.

use crate::{BENCH, set};
use kartres_training::{Feel, Rules, Scheme, SetRecord, Target};

fn three(load_g: u32, reps: u32, feel: Feel) -> [SetRecord; 3] {
    [set(load_g, reps, 10, feel); 3]
}

fn at(load_g: u32, reps: u32) -> Target {
    Target {
        load_g,
        reps,
        finding: false,
        ..Target::unknown(&BENCH)
    }
}

#[test]
fn a_step_of_ones_own_moves_the_load() {
    let fine = Scheme {
        rules: Rules {
            step_g: Some(500),
            ..Rules::USUAL
        },
        ..BENCH
    };
    assert_eq!(fine.scale(20_000, 102), 20_500);
    assert_eq!(BENCH.scale(20_000, 102), 22_500);
}

#[test]
fn tops_and_fails_are_the_plans() {
    let strict = Scheme {
        rules: Rules {
            tops: 1,
            fails: 1,
            ..Rules::USUAL
        },
        ..BENCH
    };
    let top = at(60_000, 10).after(&strict, &three(60_000, 10, Feel::Solid));
    assert!(top.adapted(&strict) && !top.adapted(&BENCH));
    let failed = at(60_000, 10).after(&strict, &three(60_000, 5, Feel::Limit));
    assert_eq!((failed.load_g, failed.eased), (55_000, true));
}

#[test]
fn a_load_brought_down_is_eased_until_it_climbs() {
    let failed = three(60_000, 5, Feel::Limit);
    let eased = at(60_000, 9).after(&BENCH, &failed).after(&BENCH, &failed);
    assert!(eased.eased);
    let climbed = Target { reps: 10, ..eased }.after(&BENCH, &three(eased.load_g, 10, Feel::Solid));
    assert!(!climbed.eased && climbed.load_g > eased.load_g);
}

#[test]
fn a_rough_day_keeps_what_it_wins_and_loses_nothing() {
    let target = at(60_000, 9);
    assert_eq!(target.after_rough(&BENCH, &three(60_000, 5, Feel::Limit)), target);
    assert_eq!(target.after_rough(&BENCH, &three(60_000, 10, Feel::Solid)).reps, 10);
}

#[test]
fn only_changed_rules_are_written() {
    let line = serde_json::to_string(&BENCH).expect("json");
    assert!(!line.contains("rules"));
    assert_eq!(serde_json::from_str::<Scheme>(&line).expect("a scheme"), BENCH);
    let some = r#"{"kit":"barbell","sets":3,"reps":[8,10],"rest_s":150,"rules":{"tops":3}}"#;
    let scheme: Scheme = serde_json::from_str(some).expect("a scheme");
    assert_eq!((scheme.rules.tops, scheme.rules.fails), (3, 2));
}
