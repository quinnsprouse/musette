use super::render::Position;
use super::rules::{BAR_AFTER_START_MS, BAR_BEFORE_END_MS, FINISH_BAR_MS, NUDGE_AFTER_MS};
use super::{Ride, Stage};

const MINUTE_MS: u64 = 60_000;

impl Ride {
    // why: the overlay asks to be woken at exactly this moment instead of ticking; None means only a new event can change the snapshot.
    pub fn next_change(&self, now_ms: u64) -> Option<u64> {
        let mut ride = self.clone();
        ride.advance(now_ms);
        ride.deadlines(now_ms)
            .into_iter()
            .flatten()
            .filter(|moment| *moment > now_ms)
            .min()
    }

    fn deadlines(&self, now: u64) -> Vec<Option<u64>> {
        let mut all = Vec::new();
        all.extend(self.power.channel.deadlines());
        all.extend(self.heart_rate.deadlines());
        all.extend(self.cadence.deadlines());
        all.push(self.effort.deadline());
        all.push(self.peek_end());
        all.push(self.erg_deadline());
        match &self.stage {
            Stage::Workout(clock) => {
                all.push(clock.paused_from());
                if clock.paused_from().is_none()
                    && let Some(rule) = self.config.stop
                {
                    all.extend(self.stop.deadlines(&rule));
                }
                if let Some(position) = self.position(now) {
                    all.extend(self.workout_deadlines(now, &position));
                }
            }
            Stage::Done { at_ms, .. } => {
                all.push(Some(at_ms.saturating_add(FINISH_BAR_MS)));
                all.push(self.free_ride_due(*at_ms));
            }
            Stage::Free => all.push(self.ridden_tick(now)),
            Stage::Before { .. } => all.push(self.found_until()),
        }
        all
    }

    fn workout_deadlines(&self, now: u64, position: &Position) -> Vec<Option<u64>> {
        let after = |ms: u64| Some(now.saturating_add(ms));
        if position.held {
            let ends = now.saturating_add(position.workout_left_ms());
            let to_minute = MINUTE_MS.saturating_sub(ends % MINUTE_MS);
            return vec![after(to_minute)];
        }
        let left = position.left_ms;
        let into = position.into_ms;
        let edge = |window: u64| {
            left.checked_sub(window)
                .filter(|ms| *ms > 0)
                .and_then(after)
        };
        vec![
            self.config.rounding.ms_to_next_tick(left).and_then(after),
            after(left),
            position
                .block
                .target
                .filter(|target| target.start_permille != target.end_permille)
                .and_then(|_| after(1_000_u64.saturating_sub(into % 1_000))),
            edge(BAR_BEFORE_END_MS),
            edge(position.invert_window_ms()),
            BAR_AFTER_START_MS
                .checked_sub(into)
                .filter(|ms| *ms > 0)
                .and_then(after),
            self.off_run()
                .map(|(_, since)| since.saturating_add(NUDGE_AFTER_MS)),
        ]
    }

    fn ridden_tick(&self, now: u64) -> Option<u64> {
        let moving_above = self.config.moving_above_watts();
        let since = self.ride_totals.open_since(moving_above)?;
        let ridden = self.ride_totals.ridden_at(now, moving_above);
        let tick = now.saturating_add(1_000_u64.saturating_sub(ridden % 1_000));
        (tick <= since.saturating_add(super::MAX_GAP_MS)).then_some(tick)
    }
}
