/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.196493
+ Revised: 	2026/12/23 15:31:01.026087
*/

use crate::BENCH;
use kartres_training::Target;
use kartres_training::time_off::{after_time_off, comeback_percent};

#[test]
fn the_steps_of_time_off() {
    let steps = [
        (0, Some(100)),
        (21, Some(100)),
        (22, Some(90)),
        (56, Some(90)),
        (57, Some(80)),
        (112, Some(80)),
        (113, None),
    ];
    for (days, percent) in steps {
        assert_eq!(comeback_percent(days), percent, "{days} days");
    }
}

#[test]
fn coming_back_is_lighter_and_at_the_bottom_of_the_range() {
    let target = Target {
        load_g: 100_000,
        reps: 10,
        finding: false,
        fails: 0,
        tops: 1,
        eased: false,
    };
    assert_eq!(after_time_off(&target, &BENCH, 10), target);
    let back = after_time_off(&target, &BENCH, 30);
    assert_eq!((back.load_g, back.reps, back.tops), (90_000, 8, 1));
    assert_eq!(after_time_off(&target, &BENCH, 200), Target::unknown(&BENCH));
}
