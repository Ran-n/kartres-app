/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.800608
+ Revised: 	2026/12/23 15:30:57.797867
*/

use kartres_training::{Adapted, Cycle, Ground, Move, Outcome};

#[test]
fn steps_are_won_lost_and_held() {
    let start = Cycle::first(9);
    let (one, moved) = start.advance(Outcome::Progressed, Adapted::NotYet, Ground::Kept);
    assert_eq!((one.step, moved), (1, Move::Charged));
    assert_eq!(
        one.advance(Outcome::Held, Adapted::NotYet, Ground::Kept),
        (one, Move::Held)
    );
    assert_eq!(
        one.advance(Outcome::Declined, Adapted::NotYet, Ground::Kept),
        (start, Move::Slipped)
    );
    assert_eq!(
        start.advance(Outcome::Declined, Adapted::NotYet, Ground::Kept),
        (start, Move::Held)
    );
}

#[test]
fn a_late_adaptation_stretches_the_cycle_instead_of_filling_it() {
    let nearly = Cycle {
        level: 1,
        step: 8,
        length: 9,
    };
    let (after, moved) = nearly.advance(Outcome::Progressed, Adapted::NotYet, Ground::Kept);
    assert_eq!(
        (after, moved),
        (
            Cycle {
                level: 1,
                step: 9,
                length: 10
            },
            Move::Charged
        )
    );
}

#[test]
fn an_early_adaptation_fills_it_and_the_next_is_as_short() {
    let early = Cycle {
        level: 2,
        step: 4,
        length: 9,
    };
    assert_eq!(
        early.advance(Outcome::Held, Adapted::Yes, Ground::Kept),
        (early, Move::Held)
    );
    let (after, moved) = early.advance(Outcome::Progressed, Adapted::Yes, Ground::Kept);
    assert_eq!(
        (after, moved),
        (
            Cycle {
                level: 3,
                step: 0,
                length: 5
            },
            Move::Adapted
        )
    );
}

#[test]
fn a_cycle_has_at_least_one_step() {
    assert_eq!(Cycle::first(0).length, 1);
}

#[test]
fn a_level_is_lost_only_at_the_start_of_its_cycle_and_when_its_ground_is_gone() {
    let second = Cycle {
        level: 2,
        step: 0,
        length: 5,
    };
    let decline = |cycle: Cycle, ground| cycle.advance(Outcome::Declined, Adapted::NotYet, ground);
    assert_eq!(decline(second, Ground::Kept), (second, Move::Held));
    let first = Cycle {
        level: 1,
        step: 4,
        length: 5,
    };
    assert_eq!(decline(second, Ground::Lost), (first, Move::Regressed));
    assert_eq!(decline(first, Ground::Lost).1, Move::Slipped);
    let start = Cycle::first(5);
    assert_eq!(decline(start, Ground::Lost), (start, Move::Held));
}
