use super::clock::Certainty;
use super::event::BarRequest;
use super::render::Position;
use super::rules::{
    BAR_AFTER_START_MS, BAR_BEFORE_END_MS, FINISH_BAR_MS, NUDGE_AFTER_MS, NUDGE_OFF_PERMILLE,
};
use super::snapshot::{Bar, BarOpen, BarShut, Nudge, NudgeDirection};
use super::{BarOverride, BarScope, Ride, Stage};

fn off_target(watts: u32, target: u32) -> Option<NudgeDirection> {
    let gap = u64::from(watts.abs_diff(target)).saturating_mul(1_000);
    let allowed = u64::from(target).saturating_mul(u64::from(NUDGE_OFF_PERMILLE));
    (gap > allowed).then_some(if watts < target {
        NudgeDirection::Up
    } else {
        NudgeDirection::Down
    })
}

impl Ride {
    fn bar_scope(&self, position: Option<&Position>) -> BarScope {
        match (&self.stage, position) {
            (Stage::Workout(_), Some(position)) => BarScope::Block(position.index),
            (Stage::Done { .. }, _) => BarScope::Finish,
            (Stage::Workout(_) | Stage::Before { .. } | Stage::Free, _) => BarScope::Elsewhere,
        }
    }

    pub(super) fn ask_bar(&mut self, request: BarRequest, at: u64) {
        let position = self.position(at);
        let here = self.bar_scope(position.as_ref());
        let (open, scope) = match (request, here) {
            (BarRequest::Open, BarScope::Block(_)) => (true, BarScope::Workout),
            (BarRequest::Open, _) => (true, here),
            (BarRequest::Close, _) => (false, here),
        };
        self.bar = Some(BarOverride { open, scope });
    }

    // why: whether an ask still stands: one made for the whole workout holds in every block of it.
    fn asked_here(&self, asked: BarOverride, position: Option<&Position>) -> bool {
        let here = self.bar_scope(position);
        match (asked.scope, here) {
            (BarScope::Workout, BarScope::Block(_)) => true,
            (scope, _) => scope == here,
        }
    }

    pub(super) fn bar_at(&self, now: u64, position: Option<&Position>) -> Bar {
        match self.bar {
            Some(asked) if self.asked_here(asked, position) => {
                if asked.open {
                    Bar::Open(BarOpen::Asked)
                } else {
                    Bar::Shut(BarShut::Asked)
                }
            }
            Some(_) | None => self.auto_bar(now, position),
        }
    }

    fn auto_bar(&self, now: u64, position: Option<&Position>) -> Bar {
        match (&self.stage, position) {
            (Stage::Done { at_ms, .. }, _) if now < at_ms.saturating_add(FINISH_BAR_MS) => {
                Bar::Open(BarOpen::Finish)
            }
            (Stage::Workout(_), Some(position)) => self.workout_bar(position),
            (Stage::Done { .. } | Stage::Workout(_) | Stage::Before { .. } | Stage::Free, _) => {
                Bar::Shut(BarShut::Quiet)
            }
        }
    }

    // why: never opened by a pause, and kept shut on short blocks so a set of short repeats does not hold it open throughout.
    fn workout_bar(&self, position: &Position) -> Bar {
        if position.held {
            Bar::Shut(BarShut::Paused)
        } else if !self.config.auto_open_bar {
            Bar::Shut(BarShut::AutoOff)
        } else if !position.block.is_long() {
            Bar::Shut(BarShut::ShortBlock)
        } else if position.left_ms <= BAR_BEFORE_END_MS || position.into_ms < BAR_AFTER_START_MS {
            Bar::Open(BarOpen::BlockChange)
        } else {
            Bar::Shut(BarShut::Quiet)
        }
    }

    // why: the newest run of power samples all off target the same way, and when it began.
    pub(super) fn off_run(&self) -> Option<(NudgeDirection, u64)> {
        let (Stage::Workout(clock), Some(workout)) = (&self.stage, self.plan.workout()) else {
            return None;
        };
        let ftp = self.config.ftp;
        let mut run = None;
        for sample in self.power.samples_newest_first() {
            let elapsed = self.elapsed(clock, sample.at);
            let target = workout.locate(elapsed).and_then(|located| {
                let into = elapsed.saturating_sub(located.start_ms);
                located.block.target_watts_at(into, ftp)
            });
            let off =
                target.and_then(|target| off_target(sample.watts(self.config.power_shown), target));
            match (off, run) {
                (Some(direction), None) => run = Some((direction, sample.at)),
                (Some(direction), Some((running, _))) if direction == running => {
                    run = Some((direction, sample.at));
                }
                (Some(_) | None, _) => break,
            }
        }
        run
    }

    // why: quiet while the position is only estimated, so a skip Zwift has not logged yet cannot raise a false nudge.
    pub(super) fn nudge(&self, now: u64, position: &Position) -> Option<Nudge> {
        if !self.config.nudge || position.held || position.certainty != Certainty::Known {
            return None;
        }
        let watts = self.power.shown(now, self.config.power_shown).value()?;
        let target = position
            .block
            .target_watts_at(position.into_ms, self.config.ftp)?;
        let direction = off_target(watts, target)?;
        let (running, since) = self.off_run()?;
        (running == direction && now >= since.saturating_add(NUDGE_AFTER_MS)).then_some(Nudge {
            direction,
            target_watts: target,
        })
    }
}
