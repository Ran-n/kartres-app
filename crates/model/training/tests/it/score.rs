/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.053011
+ Revised: 	2026/12/23 07:49:41.053011
*/

use kartres_training::score::session_outcome;
use kartres_training::{Mark, Outcome};

#[test]
fn the_first_session_sets_the_mark() {
    let mut mark = Mark::default();
    assert_eq!(mark.score(80_000), Outcome::Progressed);
    assert_eq!(mark.credited_g, 80_000);
}

#[test]
fn slow_gains_add_up_until_they_count() {
    let mut mark = Mark::default();
    let outcomes: Vec<_> = [80_000, 81_500, 83_000, 84_500].map(|e| mark.score(e)).into();
    assert_eq!(
        outcomes,
        [Outcome::Progressed, Outcome::Held, Outcome::Held, Outcome::Progressed]
    );
}

#[test]
fn one_bad_day_holds_and_two_decline() {
    let mut mark = Mark::default();
    mark.score(80_000);
    assert_eq!(mark.score(70_000), Outcome::Held);
    assert_eq!(mark.score(80_000), Outcome::Held);
    assert_eq!(mark.score(70_000), Outcome::Held);
    assert_eq!(mark.score(70_000), Outcome::Declined);
    assert_eq!(mark.credited_g, 70_000);
}

#[test]
fn a_steady_lifter_learns_a_noise_of_three_percent_and_a_wild_one_ten() {
    let mut steady = Mark::default();
    for _ in 0..6 {
        steady.score(80_000);
    }
    assert_eq!(steady.noise_bp(), 300);
    let mut wild = Mark::default();
    for estimate in [60_000, 80_000, 60_000, 80_000, 60_000] {
        wild.score(estimate);
    }
    assert_eq!(wild.noise_bp(), 500);
    wild.score(80_000);
    assert_eq!(wild.noise_bp(), 1_000);
}

#[test]
fn the_session_follows_the_majority() {
    use Outcome::{Declined, Held, Progressed};
    assert_eq!(session_outcome(&[Progressed, Held, Held]), Progressed);
    assert_eq!(session_outcome(&[Progressed, Declined]), Held);
    assert_eq!(session_outcome(&[Declined, Declined, Progressed]), Declined);
    assert_eq!(session_outcome(&[]), Held);
}
