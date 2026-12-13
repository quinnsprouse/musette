use super::clock::Certainty;
use super::sensors::Shown;
use super::totals::Summary;
use crate::workout::{BlockKind, NumbersOnlyReason, ProfileBar, SetPlace, Workout};
use crate::zone::{Effort, HrZone};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub phase: Phase,
    // why: the window may supply just the current block and missing live watts. Neither is a recorded sensor event or a substitute for a plan.
    pub interval: Option<crate::zwift_hud::Interval>,
    pub window_power: bool,
    pub erg_watts: Option<u32>,
    pub window_state: crate::zwift_hud::WindowState,
    pub power: Shown,
    pub heart_rate: Shown,
    pub heart_zone: Option<HrZone>,
    pub cadence: Shown,
    pub bar: Bar,
    pub nudge: Option<Nudge>,
    pub hidden: bool,
}

impl Snapshot {
    pub fn workout(&self) -> Option<&WorkoutView> {
        match &self.phase {
            Phase::Workout(view) | Phase::Paused(view) => Some(view),
            Phase::WaitingForZwift
            | Phase::Reconnecting
            | Phase::Connected
            | Phase::NumbersOnly(_)
            | Phase::Finished(_)
            | Phase::FreeRide(_) => None,
        }
    }

    pub fn certainty(&self) -> Certainty {
        self.workout()
            .map_or(Certainty::Unknown, |view| view.certainty)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    WaitingForZwift,
    Reconnecting,
    // why: Zwift was just found, and nothing is being ridden yet.
    Connected,
    NumbersOnly(NumbersOnly),
    Workout(WorkoutView),
    Paused(WorkoutView),
    Finished(Finished),
    FreeRide(FreeRide),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NumbersOnly {
    NoPlan,
    NotStarted,
    CannotFollow {
        name: Arc<str>,
        reason: NumbersOnlyReason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TargetView {
    pub now_watts: u32,
    pub start_watts: u32,
    pub end_watts: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NextBlock {
    pub kind: BlockKind,
    pub effort: Option<Effort>,
    pub seconds: u32,
    pub target_watts: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkoutView {
    pub workout: Arc<Workout>,
    pub block: usize,
    pub kind: BlockKind,
    pub effort: Effort,
    pub set: Option<SetPlace>,
    pub block_left_ms: u64,
    pub block_left_shown_s: u64,
    pub inverted: bool,
    pub target: Option<TargetView>,
    pub cadence_rpm: Option<u32>,
    pub next: Option<NextBlock>,
    pub workout_left_ms: u64,
    pub ends_at_ms: u64,
    pub certainty: Certainty,
}

impl WorkoutView {
    pub fn blocks(&self) -> usize {
        self.workout.len()
    }

    pub fn profile(&self) -> &[ProfileBar] {
        self.workout.profile()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finished {
    pub summary: Summary,
    pub celebrating: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FreeRide {
    pub ridden_ms: u64,
    pub ridden_shown_s: u64,
    pub effort: Option<Effort>,
    pub average_power: Option<u32>,
    pub kilojoules: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BarOpen {
    BlockChange,
    Asked,
    Finish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BarShut {
    Quiet,
    Asked,
    ShortBlock,
    Paused,
    AutoOff,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bar {
    Open(BarOpen),
    Shut(BarShut),
}

impl Bar {
    pub fn is_open(self) -> bool {
        match self {
            Bar::Open(_) => true,
            Bar::Shut(_) => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NudgeDirection {
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Nudge {
    pub direction: NudgeDirection,
    pub target_watts: u32,
}
