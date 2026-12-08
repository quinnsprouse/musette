use crate::app::ride::replay::{Cue, LOG_LATE_S, Script, events};
use spur_core::ride::{LogLine, RiderAction};
use spur_core::workout::{Plan, ProfileBar};
use std::time::Duration;

// why: a script with nothing to time, Zwift not running say, still gets a track this long to scrub.
pub const MIN_LENGTH_S: u32 = 60;

// why: the timeline under the stage: the workout's blocks where the ride meets them, and how long the script runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timeline {
    // why: the script second the workout's first block starts at: Zwift's start line is stamped a little before it arrives, and a rider's own start is where it is pressed.
    pub offset_s: u32,
    pub bars: Vec<ProfileBar>,
    pub length_s: u32,
}

fn started(script: &Script) -> u32 {
    script
        .cues
        .iter()
        .find_map(|(second, cue)| match cue {
            Cue::Log(LogLine::WorkoutStarted) => Some(second.saturating_sub(LOG_LATE_S)),
            Cue::Press(RiderAction::Start) => Some(*second),
            Cue::Zwift(_)
            | Cue::Choose
            | Cue::Log(_)
            | Cue::Press(_)
            | Cue::Steady { .. }
            | Cue::Drop(_)
            | Cue::Bar(_) => None,
        })
        .unwrap_or(0)
}

fn seconds(ms: u64) -> u32 {
    u32::try_from(ms / 1_000).unwrap_or(u32::MAX)
}

impl Timeline {
    pub fn of(script: &Script, last_moment: u32) -> Timeline {
        let offset_s = started(script);
        let (bars, workout_s) = match script.plan() {
            Plan::Timed(workout) => (workout.profile().to_vec(), seconds(workout.total_ms())),
            Plan::NumbersOnly { .. } | Plan::None => (Vec::new(), 0),
        };
        let scripted = events(script, 0)
            .last()
            .map_or(0, |(at_ms, _)| seconds(*at_ms).saturating_add(1));
        let length_s = offset_s
            .saturating_add(workout_s)
            .max(scripted)
            .max(last_moment)
            .max(MIN_LENGTH_S);
        Timeline {
            offset_s,
            bars,
            length_s,
        }
    }

    // why: a point on the track, `x` of `width`, as the whole second under it; past either end it is that end.
    pub fn second_at(&self, x: f32, width: f32) -> u32 {
        if width <= 0.0 {
            return 0;
        }
        let share = (x / width).clamp(0.0, 1.0);
        let length = f32::from(u16::try_from(self.length_s).unwrap_or(u16::MAX));
        Duration::try_from_secs_f32((share * length).round())
            .map_or(0, |at| u32::try_from(at.as_secs()).unwrap_or(u32::MAX))
            .min(self.length_s)
    }
}
