/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:42.586521
+ Revised: 	2026/12/23 15:31:03.228340
*/

//! Making a plan from a person's answers: the days they have give the split, each day asks for movements, and the
//! equipment gives each movement its exercises, best first. The first that spares every sore part is taken.
//!
//! The split follows `docs/engine-research.md` in the product's folder: whole body up to three days, upper and lower at
//! four, push, pull and legs from five.

use crate::{Area, Day, DayPlan, Equipment, Exercise, Plan, Profile, Swap};

/// What a day asks for. The `B` ones are the same movement done another way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    Squat,
    SquatB,
    Hinge,
    HingeB,
    Press,
    PressB,
    Overhead,
    Side,
    Row,
    RowB,
    Pulldown,
    Biceps,
    Triceps,
    Calves,
}

const fn split(days: u8) -> &'static [Day] {
    match days {
        0..=2 => &[Day::FullA, Day::FullB],
        3 => &[Day::FullA, Day::FullB, Day::FullC],
        4 => &[Day::UpperA, Day::LowerA, Day::UpperB, Day::LowerB],
        5 => &[Day::Push, Day::Pull, Day::Legs, Day::UpperA, Day::LowerB],
        _ => &[Day::Push, Day::Pull, Day::Legs],
    }
}

const fn moves(day: Day) -> &'static [Move] {
    match day {
        Day::Push => &[Move::Press, Move::Overhead, Move::PressB, Move::Side, Move::Triceps],
        Day::Pull => &[Move::Row, Move::Pulldown, Move::RowB, Move::Biceps],
        Day::Legs => &[Move::Squat, Move::Hinge, Move::SquatB, Move::Calves],
        Day::UpperA => &[Move::Press, Move::Row, Move::Overhead, Move::Pulldown, Move::Triceps],
        Day::UpperB => &[Move::RowB, Move::PressB, Move::Pulldown, Move::Side, Move::Biceps],
        Day::LowerA => &[Move::Squat, Move::Hinge, Move::Calves],
        Day::LowerB => &[Move::HingeB, Move::SquatB, Move::Calves],
        Day::FullA => &[Move::Squat, Move::Press, Move::Row, Move::Triceps],
        Day::FullB => &[Move::Hinge, Move::Overhead, Move::Pulldown, Move::Biceps],
        Day::FullC => &[Move::SquatB, Move::PressB, Move::RowB, Move::Calves],
        Day::Own(_) => &[],
    }
}

const fn choices(movement: Move, equipment: Equipment) -> &'static [Exercise] {
    match equipment {
        Equipment::Gym => gym(movement),
        Equipment::Dumbbells => dumbbells(movement),
        Equipment::Body => body(movement),
    }
}

const fn gym(movement: Move) -> &'static [Exercise] {
    use Exercise as E;
    match movement {
        Move::Squat => &[E::Squat, E::LegPress, E::HipThrust],
        Move::SquatB => &[E::LegPress, E::HipThrust],
        Move::Hinge => &[E::RomanianDeadlift, E::LegCurl],
        Move::HingeB => &[E::HipThrust],
        Move::Press => &[E::BenchPress, E::ChestPress],
        Move::PressB => &[E::InclinePress, E::ChestPress],
        Move::Overhead => &[E::ShoulderPress],
        Move::Side => &[E::LateralRaise],
        Move::Row => &[E::BarbellRow, E::DumbbellRow],
        Move::RowB => &[E::SeatedRow],
        Move::Pulldown => &[E::LatPulldown],
        Move::Biceps => &[E::DumbbellCurl, E::HammerCurl],
        Move::Triceps => &[E::TricepsPushdown],
        Move::Calves => &[E::CalfRaise],
    }
}

const fn dumbbells(movement: Move) -> &'static [Exercise] {
    use Exercise as E;
    match movement {
        Move::Squat => &[E::GobletSquat, E::GluteBridge],
        Move::SquatB => &[E::SplitSquat, E::GluteBridge],
        Move::Hinge => &[E::DumbbellDeadlift, E::SingleLegBridge],
        Move::HingeB => &[E::SingleLegBridge],
        Move::Press => &[E::FloorPress],
        Move::PressB => &[E::PushUp, E::FloorPress],
        Move::Overhead => &[E::ShoulderPress],
        Move::Side => &[E::LateralRaise],
        Move::Row | Move::RowB | Move::Pulldown => &[E::DumbbellRow],
        Move::Biceps => &[E::DumbbellCurl, E::HammerCurl],
        Move::Triceps => &[E::OverheadExtension],
        Move::Calves => &[E::DumbbellCalfRaise],
    }
}

const fn body(movement: Move) -> &'static [Exercise] {
    use Exercise as E;
    match movement {
        Move::Squat => &[E::BodySquat, E::GluteBridge],
        Move::SquatB => &[E::ReverseLunge, E::GluteBridge],
        Move::Hinge | Move::HingeB => &[E::SingleLegBridge],
        Move::Press => &[E::PushUp],
        Move::PressB | Move::Triceps => &[E::DiamondPushUp],
        Move::Overhead => &[E::PikePushUp],
        Move::Row | Move::RowB => &[E::InvertedRow],
        Move::Pulldown => &[E::BackExtension],
        Move::Side | Move::Biceps => &[],
        Move::Calves => &[E::SingleLegCalfRaise],
    }
}

impl Plan {
    /// The plan for these answers. Every day it holds has at least one lift; a day with nothing left that spares the
    /// sore parts is dropped, and legs always have something.
    #[must_use]
    pub fn make(profile: &Profile) -> Self {
        let mut plan = Self::default();
        for &day in split(profile.days) {
            let mut chosen: Vec<Exercise> = Vec::new();
            for &movement in moves(day) {
                let exercise = plan.choose(choices(movement, profile.equipment), &profile.sore);
                chosen.extend(exercise.filter(|e| !chosen.contains(e)));
            }
            if !chosen.is_empty() {
                let lift = |e: Exercise| e.lift(profile.goal, profile.experience);
                let lifts = chosen.into_iter().map(lift).collect();
                plan.days.push(DayPlan { day, name: None, lifts });
            }
        }
        plan
    }

    /// The plan with its main lifts moved on to their harder variations, for the cycle after an adaptation; `None` when
    /// it stays as it is: the person wrote it, or no main lift has a harder variation that spares what hurts and isn't
    /// already in its day.
    #[must_use]
    pub fn harder(&self, profile: &Profile) -> Option<Self> {
        if self.own {
            return None;
        }
        let mut next = Self {
            swaps: Vec::new(),
            harder: Vec::new(),
            ..self.clone()
        };
        for day in &mut next.days {
            let Some(from) = day.main_lift() else { continue };
            let fits =
                |to: &Exercise| hurts(*to, &profile.sore).is_none() && day.lifts.iter().all(|l| l.exercise != *to);
            let Some(to) = from.harder().filter(fits) else { continue };
            day.lifts[0] = to.lift(profile.goal, profile.experience);
            if !next.harder.contains(&(from, to)) {
                next.harder.push((from, to));
            }
        }
        (!next.harder.is_empty()).then_some(next)
    }

    /// The first of `options` that spares the sore parts; a change from the first of all is noted once.
    fn choose(&mut self, options: &[Exercise], sore: &[Area]) -> Option<Exercise> {
        let from = *options.first()?;
        let Some(area) = hurts(from, sore) else {
            return Some(from);
        };
        let to = options.iter().copied().find(|&e| hurts(e, sore).is_none());
        let swap = Swap { from, to, area };
        if !self.swaps.contains(&swap) {
            self.swaps.push(swap);
        }
        to
    }
}

/// The first sore part `exercise` strains.
fn hurts(exercise: Exercise, sore: &[Area]) -> Option<Area> {
    exercise.strains().iter().copied().find(|a| sore.contains(a))
}
