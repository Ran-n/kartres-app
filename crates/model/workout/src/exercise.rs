/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:42.475907
+ Revised: 	2026/12/23 13:14:42.475907
*/

//! The exercises: what each is loaded with, how it is trained for a goal, and which parts of the body it strains.

use crate::{Area, Experience, Goal};
use kartres_training::{Kit, Scheme};
use serde::{Deserialize, Serialize};

/// Every exercise a plan can hold. The names in the log are these, so they never change, and new ones go last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[expect(missing_docs, reason = "the names say it all")]
pub enum Exercise {
    BenchPress,
    ShoulderPress,
    TricepsPushdown,
    BarbellRow,
    LatPulldown,
    DumbbellCurl,
    Squat,
    RomanianDeadlift,
    CalfRaise,
    LegPress,
    HipThrust,
    LegCurl,
    InclinePress,
    ChestPress,
    LateralRaise,
    SeatedRow,
    DumbbellRow,
    HammerCurl,
    GobletSquat,
    SplitSquat,
    DumbbellDeadlift,
    FloorPress,
    OverheadExtension,
    DumbbellCalfRaise,
    PushUp,
    PikePushUp,
    DiamondPushUp,
    InvertedRow,
    BackExtension,
    BodySquat,
    ReverseLunge,
    GluteBridge,
    SingleLegBridge,
    SingleLegCalfRaise,
}

/// How much of the body an exercise moves, which sets its rest, its sets and its reps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Size {
    /// The heaviest lifts.
    Big,
    /// Several joints, with less load.
    Compound,
    /// One joint.
    Small,
}

impl Exercise {
    /// How many there are: the texts hold a name for each, in this order.
    pub const COUNT: usize = Self::SingleLegCalfRaise as usize + 1;

    /// What it is loaded with.
    #[must_use]
    pub const fn kit(self) -> Kit {
        match self {
            Self::BenchPress | Self::BarbellRow | Self::Squat | Self::RomanianDeadlift | Self::HipThrust => {
                Kit::Barbell
            }
            Self::TricepsPushdown
            | Self::LatPulldown
            | Self::CalfRaise
            | Self::LegPress
            | Self::LegCurl
            | Self::ChestPress
            | Self::SeatedRow => Kit::Machine,
            Self::ShoulderPress
            | Self::DumbbellCurl
            | Self::InclinePress
            | Self::LateralRaise
            | Self::DumbbellRow
            | Self::HammerCurl
            | Self::GobletSquat
            | Self::SplitSquat
            | Self::DumbbellDeadlift
            | Self::FloorPress
            | Self::OverheadExtension
            | Self::DumbbellCalfRaise => Kit::Dumbbell,
            Self::PushUp
            | Self::PikePushUp
            | Self::DiamondPushUp
            | Self::InvertedRow
            | Self::BackExtension
            | Self::BodySquat
            | Self::ReverseLunge
            | Self::GluteBridge
            | Self::SingleLegBridge
            | Self::SingleLegCalfRaise => Kit::Body,
        }
    }

    const fn size(self) -> Size {
        match self {
            Self::BenchPress | Self::BarbellRow | Self::Squat => Size::Big,
            Self::TricepsPushdown
            | Self::DumbbellCurl
            | Self::CalfRaise
            | Self::LegCurl
            | Self::LateralRaise
            | Self::HammerCurl
            | Self::OverheadExtension
            | Self::DumbbellCalfRaise
            | Self::BackExtension
            | Self::SingleLegCalfRaise => Size::Small,
            _ => Size::Compound,
        }
    }

    /// The parts of the body it loads enough to be swapped when they hurt.
    #[must_use]
    pub const fn strains(self) -> &'static [Area] {
        match self {
            Self::BenchPress | Self::InclinePress | Self::PushUp => &[Area::Shoulders, Area::Wrists],
            Self::PikePushUp | Self::DiamondPushUp => &[Area::Shoulders, Area::Elbows, Area::Wrists],
            Self::ShoulderPress | Self::LateralRaise => &[Area::Shoulders],
            Self::OverheadExtension => &[Area::Shoulders, Area::Elbows],
            Self::TricepsPushdown | Self::HammerCurl => &[Area::Elbows],
            Self::DumbbellCurl => &[Area::Elbows, Area::Wrists],
            Self::BarbellRow | Self::RomanianDeadlift | Self::DumbbellDeadlift | Self::BackExtension => {
                &[Area::LowerBack]
            }
            Self::Squat => &[Area::LowerBack, Area::Knees],
            Self::LegPress | Self::GobletSquat | Self::SplitSquat | Self::BodySquat | Self::ReverseLunge => {
                &[Area::Knees]
            }
            _ => &[],
        }
    }

    /// How it is trained by someone with this goal and experience.
    #[must_use]
    pub fn scheme(self, goal: Goal, experience: Experience) -> Scheme {
        let (kit, size) = (self.kit(), self.size());
        Scheme {
            kit,
            sets: sets(size, experience),
            reps: reps(kit, size, goal),
            rest_s: rest_s(kit, size, goal),
        }
    }
}

const fn sets(size: Size, experience: Experience) -> usize {
    match (size, experience) {
        (Size::Small, Experience::New) => 2,
        (Size::Small, _) | (_, Experience::New | Experience::Some) => 3,
        (_, Experience::Years) => 4,
    }
}

const fn reps(kit: Kit, size: Size, goal: Goal) -> (u32, u32) {
    match (kit, size, goal) {
        (Kit::Body, ..) => (6, 15),
        (_, Size::Small, Goal::Muscle) | (_, Size::Big | Size::Compound, Goal::FatLoss) => (10, 12),
        (_, Size::Small, Goal::Strength) | (_, _, Goal::Muscle) => (8, 10),
        (_, _, Goal::Strength) => (4, 6),
        (_, Size::Small, Goal::FatLoss) => (12, 15),
        (_, Size::Small, Goal::Fitness) => (10, 15),
        (_, _, Goal::Fitness) => (8, 12),
    }
}

const fn rest_s(kit: Kit, size: Size, goal: Goal) -> u32 {
    let base = match (size, kit) {
        (Size::Big, _) => 150,
        (Size::Compound, Kit::Barbell | Kit::Dumbbell) => 120,
        (Size::Compound, _) => 90,
        (Size::Small, _) => 75,
    };
    match (goal, size) {
        (Goal::Strength, Size::Big | Size::Compound) => base + 30,
        (Goal::FatLoss, Size::Big | Size::Compound) => base - 30,
        _ => base,
    }
}
