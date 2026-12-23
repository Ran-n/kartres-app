/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.129006
+ Revised: 	2026/12/23 15:31:00.107532
*/

use crate::{BENCH, set};
use kartres_training::strength::{estimate_g, session_estimate_g};
use kartres_training::{Feel, Kit, Scheme, SetReward};

#[test]
fn the_estimate_is_epley_with_the_reserve_counted() {
    assert_eq!(estimate_g(&set(60_000, 10, 10, Feel::Limit)), 80_000);
    assert_eq!(estimate_g(&set(60_000, 7, 10, Feel::Solid)), 80_000);
    assert_eq!(estimate_g(&set(60_000, 0, 10, Feel::Limit)), 0);
}

#[test]
fn long_sets_count_only_when_there_is_nothing_better() {
    let long = set(50_000, 20, 20, Feel::Limit);
    let short = set(60_000, 5, 5, Feel::Limit);
    assert_eq!(session_estimate_g(&[long, short]), Some(estimate_g(&short)));
    assert_eq!(session_estimate_g(&[long]), Some(estimate_g(&long)));
    assert_eq!(session_estimate_g(&[set(60_000, 0, 8, Feel::Limit)]), None);
}

#[test]
fn the_reward_has_three_tiers() {
    assert_eq!(set(60_000, 10, 10, Feel::Solid).reward(), SetReward::Full);
    assert_eq!(set(60_000, 11, 10, Feel::Hard).reward(), SetReward::Beyond);
    assert_eq!(set(60_000, 10, 10, Feel::Nothing).reward(), SetReward::Beyond);
    assert_eq!(set(60_000, 8, 10, Feel::Limit).reward(), SetReward::Soft);
}

#[test]
fn loads_land_on_real_steps_and_always_move_when_asked() {
    let dumbbell = Scheme {
        kit: Kit::Dumbbell,
        ..BENCH
    };
    assert_eq!(BENCH.round(61_300), 62_500);
    assert_eq!(BENCH.scale(60_000, 102), 62_500);
    assert_eq!(BENCH.scale(60_000, 99), 57_500);
    assert_eq!(BENCH.scale(60_000, 100), 60_000);
    assert_eq!(dumbbell.scale(2_000, 90), 2_000);
}
