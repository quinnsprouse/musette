use super::{LOG_POLL, LogPace, Overlay};
use crate::app::ride::bench::Bench;
use crate::app::ride::replay::Replay;
use crate::tokens;
use rune::Tx;
use spur_platform::glass::Glass;
use std::time::Duration;

impl Overlay {
    // why: the next moment anything on the pill can change: the ride's own next change, the next scripted event, or the log's next read. None means only an outside event can change it.
    pub fn wake_in(&self, now_ms: u64) -> Option<Duration> {
        let ride = self.ride.next_change(now_ms);
        let replay = self.replay.as_ref().and_then(Replay::next_at);
        let scripted = self.bench.as_ref().and_then(Bench::next_at);
        let launch = self.presence_due();
        let due = ride
            .into_iter()
            .chain(replay)
            .chain(scripted)
            .chain(launch)
            .chain(self.window.wake())
            .min();
        let mut wait = due.map(|due| Duration::from_millis(due.saturating_sub(now_ms)));
        let log = match &self.log {
            Some(_) if self.log_more => Some(Duration::ZERO),
            Some((_, LogPace::Polled)) => Some(LOG_POLL),
            Some((_, LogPace::Watched)) | None => None,
        };
        // why: a log left unread while the workouts load is read when the wait ends, whether or not they came.
        let held = self.follow.waits();
        let held = held.map(|until| Duration::from_millis(until.saturating_sub(now_ms)));
        let settle = self
            .settle
            .map(|_| Duration::from_millis(tokens::SETTLE_STEP_MS));
        for sooner in log.into_iter().chain(held).chain(settle) {
            wait = Some(wait.map_or(sooner, |wait| wait.min(sooner)));
        }
        wait
    }

    pub(super) fn refresh(&mut self, now_ms: u64, tx: &mut Tx) -> bool {
        let changed = self.settle(now_ms);
        self.ask_wake(now_ms, tx);
        changed
    }

    // why: a wake asked for outside a poll counts from a moment on Rune's clock this cannot see, so the next poll works instead of resting. The bench asks for its own wakes, scaled to its clock (bench/run.rs).
    pub(super) fn ask_wake(&mut self, now_ms: u64, tx: &mut Tx) -> Option<Duration> {
        self.rest_until = None;
        let wait = self.wake_in(now_ms)?;
        tx.wake_after(wait);
        Some(wait)
    }

    // why: Rune polls on every frame it draws, and a rolling digit draws dozens a second. A poll before the moment the last one asked to be woken at has nothing to do: Rune still holds that wake and polls again when its clock reaches it.
    pub fn resting(&self, clock: f64) -> bool {
        self.rest_until.is_some_and(|until| clock < until)
    }

    // why: the one place a poll's work is done and its next wake asked for; with no wake to ask for, only an event from outside ends the rest.
    pub fn work(&mut self, clock: f64, now_ms: u64, tx: &mut Tx) -> bool {
        let changed = self.tick(now_ms);
        let wait = self.ask_wake(now_ms, tx);
        self.rest_until = Some(wait.map_or(f64::INFINITY, |wait| clock + wait.as_secs_f64()));
        changed
    }
}

// why: the overlay's clock. Rune has no repeating tick for an overlay, so a poll takes the time fresh and asks to be woken exactly when the ride says the next thing changes; `clock` is Rune's own, which the wake counts from.
pub fn poll(s: &mut Overlay, clock: f64, tx: &mut Tx) -> bool {
    // why: Rune makes the pill's glass view when it first draws the pill, as the standard glass; this is the one call that runs after every frame and so can change it before the next.
    spur_platform::glass::keep(Glass(tokens::PILL_GLASS));
    s.settle_step(crate::app::ride::now_ms());
    s.report(clock, tx);
    if s.resting(clock) {
        return false;
    }
    let now = s.now();
    s.work(clock, now, tx)
}
