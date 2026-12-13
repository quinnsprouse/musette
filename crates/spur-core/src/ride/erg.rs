use super::{Event, LogLine, Ride, Sensor, Stage, ZwiftLink};
use crate::workout::Plan;

// why: an ERG command is what the trainer was asked to do. It can vary inside an interval. Keep it separate from the rider's power and the prescribed target, and forget it promptly if updates stop.
pub const ERG_FRESH_MS: u64 = 15_000;
const MAX_ERG_WATTS: u32 = 3_000;

impl Ride {
    pub(super) fn observe_erg(&mut self, event: &Event) {
        match event {
            Event::PlanChosen { .. }
            | Event::PlanCleared { .. }
            | Event::Rider { .. }
            | Event::ZwiftDisconnected { .. }
            | Event::SensorDropped {
                sensor: Sensor::Power,
                ..
            }
            | Event::Log {
                line:
                    LogLine::WorkoutStarted
                    | LogLine::WorkoutFinished
                    | LogLine::PauseRequested
                    | LogLine::ResumeRequested
                    | LogLine::Skip
                    | LogLine::Split { .. },
                ..
            } => self.last_erg = None,
            Event::Log {
                line: LogLine::TargetSet { watts },
                stamp_s,
                ..
            } => {
                self.record_erg(*watts, stamp_s.saturating_mul(1_000));
            }
            Event::TrainerTarget { watts, at_ms } => self.record_erg(*watts, *at_ms),
            Event::ZwiftConnected { .. }
            | Event::Bar { .. }
            | Event::Overlay { .. }
            | Event::Reading { .. }
            | Event::SensorDropped { .. } => {}
        }
    }

    fn record_erg(&mut self, watts: u32, at: u64) {
        let Stage::Before { clock: Some(clock) } = self.stage else {
            return;
        };
        if !matches!(self.plan, Plan::NumbersOnly { .. })
            || self.zwift == ZwiftLink::Lost
            || clock.is_paused_at(at)
            || self.last_erg.is_some_and(|(stamp, _)| stamp > at)
        {
            return;
        }
        self.last_erg = (1..=MAX_ERG_WATTS).contains(&watts).then_some((at, watts));
    }

    pub(super) fn erg_deadline(&self) -> Option<u64> {
        self.last_erg
            .map(|(stamp, _)| stamp.saturating_add(ERG_FRESH_MS))
    }

    pub(super) fn recent_erg(&self, now: u64) -> Option<u32> {
        let (at, watts) = self.last_erg?;
        (now >= at && now < self.erg_deadline()?).then_some(watts)
    }
}
