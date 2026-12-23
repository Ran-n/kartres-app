/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.053011
+ Revised: 	2026/12/23 15:30:59.398256
*/

use kartres_training::score::session_outcome;
use kartres_training::{Mark, Outcome, Strictness};

#[test]
fn the_first_session_sets_the_mark() {
    let mut mark = Mark::default();
    assert_eq!(mark.score(80_000, Strictness::Full), Outcome::Progressed);
    assert_eq!(mark.credited_g, 80_000);
}

#[test]
fn slow_gains_add_up_until_they_count() {
    let mut mark = Mark::default();
    let outcomes: Vec<_> = [80_000, 81_500, 83_000, 84_500]
        .map(|e| mark.score(e, Strictness::Full))
        .into();
    assert_eq!(
        outcomes,
        [Outcome::Progressed, Outcome::Held, Outcome::Held, Outcome::Progressed]
    );
}

#[test]
fn one_bad_day_holds_and_two_decline() {
    let mut mark = Mark::default();
    mark.score(80_000, Strictness::Full);
    assert_eq!(mark.score(70_000, Strictness::Full), Outcome::Held);
    assert_eq!(mark.score(80_000, Strictness::Full), Outcome::Held);
    assert_eq!(mark.score(70_000, Strictness::Full), Outcome::Held);
    assert_eq!(mark.score(70_000, Strictness::Full), Outcome::Declined);
    assert_eq!(mark.credited_g, 70_000);
}

#[test]
fn a_steady_lifter_learns_a_noise_of_three_percent_and_a_wild_one_ten() {
    let mut steady = Mark::default();
    for _ in 0..6 {
        steady.score(80_000, Strictness::Full);
    }
    assert_eq!(steady.noise_bp(), 300);
    let mut wild = Mark::default();
    for estimate in [60_000, 80_000, 60_000, 80_000, 60_000] {
        wild.score(estimate, Strictness::Full);
    }
    assert_eq!(wild.noise_bp(), 500);
    wild.score(80_000, Strictness::Full);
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

#[test]
fn a_lenient_session_can_win_but_never_lose_or_warn() {
    let mut mark = Mark::default();
    mark.score(80_000, Strictness::Full);
    let before = mark.clone();
    for _ in 0..3 {
        assert_eq!(mark.score(60_000, Strictness::Lenient), Outcome::Held);
    }
    assert_eq!(mark, before);
    assert_eq!(mark.score(90_000, Strictness::Lenient), Outcome::Progressed);
}
