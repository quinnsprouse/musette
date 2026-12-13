use super::clock::{Certainty, Hold};
use super::rules::{CONNECTED_MS, FINISH_BAR_MS, LONG_BLOCK_INVERT_MS, SHORT_BLOCK_INVERT_MS};
use super::snapshot::{
    Bar, BarShut, Finished, FreeRide, NextBlock, NumbersOnly, Phase, Snapshot, TargetView,
    WorkoutView,
};
use super::{Ride, Stage, ZwiftLink};
use crate::workout::{Block, Plan, Workout};
use crate::zone::{Effort, PowerZone};
use std::sync::Arc;

// why: where the workout clock stands at one moment, worked out once and shared by the snapshot, the bar and `next_change`.
#[derive(Clone, Debug)]
pub(super) struct Position {
    pub workout: Arc<Workout>,
    pub index: usize,
    pub block: Block,
    pub into_ms: u64,
    pub left_ms: u64,
    pub elapsed_ms: u64,
    pub held: bool,
    pub certainty: Certainty,
}

impl Position {
    pub fn invert_window_ms(&self) -> u64 {
        if self.block.is_long() {
            LONG_BLOCK_INVERT_MS
        } else {
            SHORT_BLOCK_INVERT_MS
        }
    }

    pub fn workout_left_ms(&self) -> u64 {
        self.workout.total_ms().saturating_sub(self.elapsed_ms)
    }
}

impl Ride {
    pub(super) fn position(&self, now: u64) -> Option<Position> {
        let Stage::Workout(clock) = &self.stage else {
            return None;
        };
        let workout = self.plan.workout()?.clone();
        let elapsed_ms = self.elapsed(clock, now);
        let located = workout.locate(elapsed_ms)?;
        let into_ms = elapsed_ms.saturating_sub(located.start_ms);
        let block = *located.block;
        let held = clock.is_paused_at(now) || self.stop_hold(now).is_some_and(Hold::is_open);
        Some(Position {
            index: located.index,
            left_ms: block.ms().saturating_sub(into_ms),
            block,
            into_ms,
            elapsed_ms,
            held,
            certainty: clock.certainty,
            workout,
        })
    }

    pub(super) fn render(&self, now: u64) -> Snapshot {
        let position = self.position(now);
        let heart_rate = self.heart_rate.shown(now);
        let heart_zone = self
            .config
            .heart_zones
            .zip(heart_rate.value())
            .map(|(zones, bpm)| zones.zone(bpm));
        let phase = self.phase(now, position.as_ref());
        // why: with no Zwift the overlay is one line, so nothing else may ask to be drawn.
        let quiet = matches!(
            phase,
            Phase::WaitingForZwift | Phase::Reconnecting | Phase::Connected
        );
        let bar = if quiet {
            Bar::Shut(BarShut::Quiet)
        } else {
            self.bar_at(now, position.as_ref())
        };
        let nudge = position
            .as_ref()
            .filter(|_| !quiet)
            .and_then(|position| self.nudge(now, position));
        Snapshot {
            phase,
            interval: None,
            window_power: false,
            erg_watts: self.recent_erg(now),
            window_state: crate::zwift_hud::WindowState::Unavailable,
            power: self.power.shown(now, self.config.power_shown),
            heart_rate,
            heart_zone,
            cadence: self.cadence.shown(now),
            bar,
            nudge,
            hidden: self.away(now),
        }
    }

    fn heard(&self) -> bool {
        self.power.channel.heard() || self.heart_rate.heard() || self.cadence.heard()
    }

    // why: with no workout under way and Zwift never seen or lost, the pill says only that it is looking for Zwift.
    pub(super) fn looking(&self) -> bool {
        match (&self.stage, self.zwift) {
            (_, ZwiftLink::Lost) => true,
            (Stage::Before { clock }, ZwiftLink::Never) => clock.is_none() && !self.heard(),
            (Stage::Before { .. }, ZwiftLink::Connected)
            | (Stage::Workout(_) | Stage::Done { .. } | Stage::Free, _) => false,
        }
    }

    pub(super) fn found_until(&self) -> Option<u64> {
        self.found_at.map(|at| at.saturating_add(CONNECTED_MS))
    }

    fn phase(&self, now: u64, position: Option<&Position>) -> Phase {
        if self.zwift == ZwiftLink::Lost {
            return Phase::Reconnecting;
        }
        match &self.stage {
            Stage::Before { .. } if self.looking() => Phase::WaitingForZwift,
            Stage::Before { .. } if self.found_until().is_some_and(|until| now < until) => {
                Phase::Connected
            }
            Stage::Before { .. } => Phase::NumbersOnly(self.numbers_only()),
            Stage::Workout(_) => {
                position.map_or(Phase::NumbersOnly(NumbersOnly::NotStarted), |position| {
                    let view = self.view(now, position);
                    if position.held {
                        Phase::Paused(view)
                    } else {
                        Phase::Workout(view)
                    }
                })
            }
            Stage::Done { at_ms, summary } => Phase::Finished(Finished {
                summary: summary.clone(),
                celebrating: now < at_ms.saturating_add(FINISH_BAR_MS),
            }),
            Stage::Free => Phase::FreeRide(self.free_ride(now)),
        }
    }

    fn numbers_only(&self) -> NumbersOnly {
        match &self.plan {
            Plan::None => NumbersOnly::NoPlan,
            Plan::Timed(_) => NumbersOnly::NotStarted,
            Plan::NumbersOnly { name, reason } => NumbersOnly::CannotFollow {
                name: name.clone(),
                reason: *reason,
            },
        }
    }

    fn rider_effort(&self) -> Effort {
        Effort::Zone(self.effort.shown().unwrap_or(PowerZone::Recovery))
    }

    fn view(&self, now: u64, position: &Position) -> WorkoutView {
        let ftp = self.ftp();
        let block = position.block;
        let target = block
            .target_watts_at(position.into_ms, ftp)
            .map(|now_watts| TargetView {
                now_watts,
                start_watts: block.start_watts(ftp).unwrap_or(now_watts),
                end_watts: block.end_watts(ftp).unwrap_or(now_watts),
            });
        let next = position
            .workout
            .block(position.index.saturating_add(1))
            .map(|next| NextBlock {
                kind: next.kind,
                effort: next.effort_at(0),
                seconds: next.seconds,
                target_watts: next.start_watts(ftp),
            });
        let workout_left_ms = position.workout_left_ms();
        WorkoutView {
            workout: position.workout.clone(),
            block: position.index,
            kind: block.kind,
            effort: block
                .effort_at(position.into_ms)
                .unwrap_or_else(|| self.rider_effort()),
            set: block.set,
            block_left_ms: position.left_ms,
            block_left_shown_s: self.config.rounding.seconds(position.left_ms),
            inverted: !position.held && position.left_ms <= position.invert_window_ms(),
            target,
            cadence_rpm: block.cadence_rpm,
            next,
            workout_left_ms,
            ends_at_ms: now.saturating_add(workout_left_ms),
            certainty: position.certainty,
        }
    }

    fn free_ride(&self, now: u64) -> FreeRide {
        let ridden_ms = self
            .ride_totals
            .ridden_at(now, self.config.moving_above_watts());
        FreeRide {
            ridden_ms,
            ridden_shown_s: ridden_ms / 1_000,
            effort: self.effort.shown().map(Effort::Zone),
            average_power: self.ride_totals.average_power(),
            kilojoules: self.ride_totals.kilojoules(),
        }
    }
}
