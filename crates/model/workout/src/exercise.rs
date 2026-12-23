/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:42.475907
+ Revised: 	2026/12/23 15:31:01.917230
*/

//! The exercises: what each is loaded with, how it is trained for a goal, and which parts of the body it strains.

use crate::listed::listed;
use crate::{Area, Experience, Goal};
use kartres_training::{Kit, Rules, Scheme};
use serde::{Deserialize, Serialize};

listed! {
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
    FrontSquat,
    PausedBenchPress,
    PendlayRow,
    Deadlift,
    BulgarianSplitSquat,
    DeficitPushUp,
    ArcherPushUp,
    PistolSquat,
    FeetUpRow,
    PullUp,
    Dip,
    LegExtension,
    ReverseFly,
    CableFly,
}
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
    /// What it is loaded with; `None` for one of the person's own, whose [`Craft`] says it.
    #[must_use]
    pub const fn kit(self) -> Option<Kit> {
        if self.is_bodyweight() {
            return Some(Kit::Body);
        }
        Some(match self {
            Self::Own(_) => return None,
            Self::BenchPress
            | Self::BarbellRow
            | Self::Squat
            | Self::RomanianDeadlift
            | Self::HipThrust
            | Self::FrontSquat
            | Self::PausedBenchPress
            | Self::PendlayRow
            | Self::Deadlift => Kit::Barbell,
            Self::TricepsPushdown
            | Self::LatPulldown
            | Self::CalfRaise
            | Self::LegPress
            | Self::LegCurl
            | Self::ChestPress
            | Self::SeatedRow
            | Self::LegExtension
            | Self::CableFly => Kit::Machine,
            _ => Kit::Dumbbell,
        })
    }

    const fn is_bodyweight(self) -> bool {
        matches!(
            self,
            Self::PushUp
                | Self::PikePushUp
                | Self::DiamondPushUp
                | Self::InvertedRow
                | Self::BackExtension
                | Self::BodySquat
                | Self::ReverseLunge
                | Self::GluteBridge
                | Self::SingleLegBridge
                | Self::SingleLegCalfRaise
                | Self::DeficitPushUp
                | Self::ArcherPushUp
                | Self::PistolSquat
                | Self::FeetUpRow
                | Self::PullUp
                | Self::Dip
        )
    }

    const fn size(self) -> Size {
        match self {
            Self::BenchPress
            | Self::BarbellRow
            | Self::Squat
            | Self::FrontSquat
            | Self::PausedBenchPress
            | Self::PendlayRow
            | Self::Deadlift => Size::Big,
            Self::TricepsPushdown
            | Self::DumbbellCurl
            | Self::CalfRaise
            | Self::LegCurl
            | Self::LateralRaise
            | Self::HammerCurl
            | Self::OverheadExtension
            | Self::DumbbellCalfRaise
            | Self::BackExtension
            | Self::SingleLegCalfRaise
            | Self::LegExtension
            | Self::ReverseFly
            | Self::CableFly => Size::Small,
            _ => Size::Compound,
        }
    }

    /// The parts of the body it loads enough to be swapped when they hurt.
    #[must_use]
    pub const fn strains(self) -> &'static [Area] {
        match self {
            Self::BenchPress | Self::InclinePress | Self::PushUp | Self::PausedBenchPress | Self::DeficitPushUp => {
                &[Area::Shoulders, Area::Wrists]
            }
            Self::PikePushUp | Self::DiamondPushUp | Self::ArcherPushUp => {
                &[Area::Shoulders, Area::Elbows, Area::Wrists]
            }
            Self::ShoulderPress | Self::LateralRaise | Self::ReverseFly | Self::CableFly => &[Area::Shoulders],
            Self::OverheadExtension | Self::Dip | Self::PullUp => &[Area::Shoulders, Area::Elbows],
            Self::TricepsPushdown | Self::HammerCurl => &[Area::Elbows],
            Self::DumbbellCurl => &[Area::Elbows, Area::Wrists],
            Self::BarbellRow
            | Self::RomanianDeadlift
            | Self::DumbbellDeadlift
            | Self::BackExtension
            | Self::PendlayRow
            | Self::Deadlift => &[Area::LowerBack],
            Self::Squat | Self::FrontSquat => &[Area::LowerBack, Area::Knees],
            Self::LegPress
            | Self::GobletSquat
            | Self::SplitSquat
            | Self::BodySquat
            | Self::ReverseLunge
            | Self::BulgarianSplitSquat
            | Self::PistolSquat
            | Self::LegExtension => &[Area::Knees],
            _ => &[],
        }
    }

    /// The next harder way of doing it, with the same equipment; `None` when more load is all there is.
    #[must_use]
    pub const fn harder(self) -> Option<Self> {
        Some(match self {
            Self::Squat => Self::FrontSquat,
            Self::BenchPress => Self::PausedBenchPress,
            Self::ChestPress => Self::BenchPress,
            Self::BarbellRow => Self::PendlayRow,
            Self::SeatedRow => Self::DumbbellRow,
            Self::RomanianDeadlift => Self::Deadlift,
            Self::LegCurl => Self::RomanianDeadlift,
            Self::GobletSquat => Self::SplitSquat,
            Self::LegPress | Self::SplitSquat => Self::BulgarianSplitSquat,
            Self::PushUp => Self::DeficitPushUp,
            Self::DeficitPushUp => Self::ArcherPushUp,
            Self::BodySquat => Self::ReverseLunge,
            Self::ReverseLunge => Self::PistolSquat,
            Self::GluteBridge => Self::SingleLegBridge,
            Self::InvertedRow => Self::FeetUpRow,
            _ => return None,
        })
    }

    /// How someone with this goal and experience trains it, loaded with `kit`.
    #[must_use]
    pub const fn scheme(self, kit: Kit, goal: Goal, experience: Experience) -> Scheme {
        let size = self.size();
        Scheme {
            kit,
            sets: sets(size, experience),
            reps: reps(kit, size, goal),
            rest_s: rest_s(kit, size, goal),
            rules: Rules::USUAL,
        }
    }
}

/// An exercise of the person's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Craft {
    /// Its number, made at random; [`Exercise::Own`] carries it.
    pub id: u64,
    /// Its name.
    pub name: String,
    /// What it is loaded with.
    pub kit: Kit,
    /// The parts of the body it strains.
    #[serde(default)]
    pub strains: Vec<Area>,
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
