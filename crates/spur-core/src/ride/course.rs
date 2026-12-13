use super::clock::{Certainty, Clock, Hold};
use super::event::{BarRequest, LogLine, RiderAction};
use super::rules::{EARLY_QUIT_MS, SPLIT_WINDOW_MS, TARGET_NOTICE_TOLERANCE_WATTS};
use super::stop::StopTracker;
use super::totals::Totals;
use super::{BarScope, Ride, Stage};
use crate::workout::{Plan, Workout};
use crate::zone::TARGET_STEP_WATTS;
use std::sync::Arc;

#[derive(Clone, Copy)]
enum Step {
    Forward,
    Back,
}

impl Ride {
    fn timed(&self) -> Option<Arc<Workout>> {
        self.plan.workout().cloned()
    }

    fn early(&self, wall: u64) -> u64 {
        wall.saturating_sub(self.config.early_margin_ms)
    }

    fn begin(&mut self, clock: Option<Clock>) {
        self.stage = match clock {
            Some(clock) if self.timed().is_some() => Stage::Workout(clock),
            clock @ (Some(_) | None) => Stage::Before { clock },
        };
    }

    fn start_at(&mut self, wall: u64, certainty: Certainty) {
        self.skipped = 0;
        self.workout_totals = Totals::default();
        self.stop = StopTracker::default();
        self.bar = None;
        self.begin(Some(Clock::at(0, wall, certainty)));
    }

    // why: a plan picked after Zwift's start line keeps that start, so choosing the workout late (or again) leaves the clock where Zwift put it.
    pub(super) fn choose(&mut self, plan: Plan, at_ms: u64) {
        let resolved = matches!(self.stage, Stage::Before { clock: Some(_) })
            && matches!(self.plan, Plan::NumbersOnly { .. })
            && matches!(plan, Plan::Timed(_));
        self.learner.clear_partner();
        self.plan = plan;
        let clock = match &self.stage {
            Stage::Before { clock } => *clock,
            Stage::Workout(clock) => Some(*clock),
            Stage::Done { .. } | Stage::Free => None,
        };
        self.begin(clock);
        // why: the rider opened or closed the bar while the same running clock lacked a plan. Now an open belongs to the workout and a close to the current block. A new start clears both.
        if resolved && let Some(choice) = self.bar.filter(|bar| bar.scope == BarScope::Elsewhere) {
            let request = if choice.open {
                BarRequest::Open
            } else {
                BarRequest::Close
            };
            self.ask_bar(request, at_ms);
        }
    }

    pub(super) fn clear_plan(&mut self) {
        self.plan = Plan::None;
        self.stage = match &self.stage {
            Stage::Workout(_) | Stage::Free => Stage::Free,
            Stage::Before { .. } => Stage::Before { clock: None },
            done @ Stage::Done { .. } => done.clone(),
        };
    }

    pub(super) fn rider(&mut self, action: RiderAction, at: u64) {
        match action {
            RiderAction::Start => self.start_at(self.early(at), Certainty::Estimated),
            RiderAction::NextBlock => self.step(Step::Forward, at, Certainty::Estimated),
            RiderAction::PreviousBlock => self.step(Step::Back, at, Certainty::Estimated),
            RiderAction::Trim(trim) => {
                if let Stage::Workout(clock) | Stage::Before { clock: Some(clock) } =
                    &mut self.stage
                {
                    clock.trim(trim);
                }
            }
            RiderAction::Confirm => {
                if let Stage::Workout(clock) | Stage::Before { clock: Some(clock) } =
                    &mut self.stage
                {
                    clock.certainty = Certainty::Known;
                }
            }
        }
    }

    // why: the position is read at `at` and the new block is put at `at` less the margin, so a press or a log stamp both leave the clock early.
    fn step(&mut self, step: Step, at: u64, certainty: Certainty) {
        let (Stage::Workout(clock), Some(workout)) = (&self.stage, self.timed()) else {
            return;
        };
        let elapsed = self.elapsed(clock, at);
        let current = workout
            .locate(elapsed)
            .map_or(workout.len(), |located| located.index);
        let index = match step {
            Step::Forward => current.saturating_add(1),
            Step::Back => current.saturating_sub(1),
        };
        let wall = self.early(at);
        self.skipped = match step {
            Step::Forward => self.skipped.saturating_add(1),
            Step::Back => self.skipped.saturating_sub(1),
        };
        match workout.start_ms(index).filter(|_| index < workout.len()) {
            Some(start) => self.set_clock(start, wall, certainty),
            None => self.finish(wall),
        }
    }

    fn set_clock(&mut self, elapsed: u64, wall: u64, certainty: Certainty) {
        if let Stage::Workout(clock) = &mut self.stage {
            clock.set(elapsed, wall, certainty);
        }
    }

    pub(super) fn log(&mut self, line: LogLine, stamp: u64, arrived: u64) {
        match line {
            LogLine::WorkoutStarted => self.start_at(self.early(stamp), Certainty::Known),
            LogLine::Split { .. } => self.split(stamp),
            LogLine::Skip => self.step(Step::Forward, stamp, Certainty::Known),
            LogLine::PauseRequested => self.log_pause(stamp, arrived),
            LogLine::ResumeRequested => {
                let wall = self.early(stamp);
                self.stop = StopTracker::default();
                if let Stage::Workout(clock) | Stage::Before { clock: Some(clock) } =
                    &mut self.stage
                {
                    clock.resume(wall);
                }
            }
            LogLine::WorkoutFinished => self.log_finish(stamp),
            LogLine::TargetSet { watts } => self.check_target(watts, stamp),
        }
    }

    // why: a split counts only near a boundary the ride already expects; anything else is a split the rider started by hand.
    fn split(&mut self, stamp: u64) {
        let (Stage::Workout(clock), Some(workout)) = (&self.stage, self.timed()) else {
            return;
        };
        let elapsed = self.elapsed(clock, stamp);
        let boundary = (1..workout.len())
            .filter_map(|index| workout.start_ms(index))
            .find(|start| start.abs_diff(elapsed) <= SPLIT_WINDOW_MS);
        if let Some(start) = boundary {
            self.set_clock(start, self.early(stamp), Certainty::Known);
        }
    }

    // why: the hold starts at the end of the stamped second, the latest moment Zwift can have stopped, so a pause never leaves Musette behind.
    fn log_pause(&mut self, stamp: u64, arrived: u64) {
        let from = stamp.saturating_add(1_000).min(arrived.max(stamp));
        let open = self.stop_hold(arrived).filter(|hold| hold.is_open());
        self.stop = StopTracker::default();
        let (Stage::Workout(clock) | Stage::Before { clock: Some(clock) }) = &mut self.stage else {
            return;
        };
        if let Some(hold) = open {
            clock.fold(Hold {
                start: hold.start,
                end: Some(hold.start.max(from)),
            });
        }
        clock.pause(from);
    }

    fn log_finish(&mut self, stamp: u64) {
        if matches!(self.stage, Stage::Before { clock: Some(_) }) {
            self.stage = Stage::Free;
            return;
        }
        let (Stage::Workout(clock), Some(workout)) = (&self.stage, self.timed()) else {
            return;
        };
        let elapsed = self.elapsed(clock, stamp);
        if elapsed.saturating_add(EARLY_QUIT_MS) < workout.total_ms() {
            self.stage = Stage::Free;
        } else {
            self.finish(self.early(stamp));
        }
    }

    // why: a target teaches the FTP first, so the check below already knows it. A target Zwift has nudged, which shows as one off the 5 W steps, says nothing about which block it is in, and nor does any target once they are being nudged. Otherwise one that agrees with either Musette's position or Zwift's (up to a second and the margin behind) is no evidence of a skip.
    pub(super) fn check_target(&mut self, watts: u32, at: u64) {
        self.learn_target(watts, at);
        if self
            .plan
            .workout()
            .is_some_and(|workout| workout.whole_watts())
        {
            return;
        }
        if self.learner.is_adjusted() || !watts.is_multiple_of(TARGET_STEP_WATTS) {
            return;
        }
        let (Stage::Workout(clock), Some(workout)) = (&self.stage, self.timed()) else {
            return;
        };
        let ours = self.elapsed(clock, at);
        let lag = self.config.early_margin_ms.saturating_add(1_000);
        let ftp = self.ftp();
        let target_at = |elapsed: u64| {
            workout.locate(elapsed).and_then(|located| {
                let into = elapsed.saturating_sub(located.start_ms);
                located.block.target_watts_at(into, ftp)
            })
        };
        let planned: Vec<u32> = [ours, ours.saturating_sub(lag)]
            .into_iter()
            .filter_map(target_at)
            .collect();
        let (Some(low), Some(high)) = (planned.iter().min(), planned.iter().max()) else {
            return;
        };
        let agrees = watts.saturating_add(TARGET_NOTICE_TOLERANCE_WATTS) >= *low
            && watts <= high.saturating_add(TARGET_NOTICE_TOLERANCE_WATTS);
        if !agrees && let Stage::Workout(clock) = &mut self.stage {
            clock.certainty = Certainty::Estimated;
        }
    }

    pub(super) fn finish_if_over(&mut self, now: u64) {
        let (Stage::Workout(clock), Some(workout)) = (&self.stage, self.timed()) else {
            return;
        };
        let elapsed = self.elapsed(clock, now);
        if elapsed >= workout.total_ms() {
            let over = elapsed.saturating_sub(workout.total_ms());
            self.finish(now.saturating_sub(over));
        }
    }

    fn finish(&mut self, at: u64) {
        let Some(workout) = self.timed() else {
            return;
        };
        let blocks = workout.len();
        let done = blocks.saturating_sub(self.skipped);
        let summary = self
            .workout_totals
            .summary(workout.name().clone(), done, blocks);
        self.bar = None;
        self.stage = Stage::Done { at_ms: at, summary };
    }
}
