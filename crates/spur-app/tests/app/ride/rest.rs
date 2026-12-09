use super::playing;
use rune::Tx;
use spur::app::ride::{Overlay, REPLAY_EPOCH_MS};
use spur_core::ride::{Config, Event};
use std::time::Duration;

// why: Rune polls on every frame it draws. A poll that lands before the wake the last one asked for must cost nothing, and the first poll at that wake must work, or the pill would show a stale second.
#[test]
fn a_poll_rests_until_the_wake_it_asked_for_and_not_a_moment_longer() {
    let mut overlay = playing("demo");
    let mut tx = Tx::default();
    let mut now = REPLAY_EPOCH_MS;
    let mut clock = 0.0;
    for _ in 0..600 {
        overlay.work(clock, now, &mut tx);
        let wait = overlay.wake_in(now).unwrap_or(Duration::ZERO);
        let wait_s = wait.as_secs_f64();
        assert!(wait_s > 0.0, "a replaying overlay always has a next moment");
        assert!(overlay.resting(clock), "the poll after the work rests");
        assert!(
            overlay.resting(clock + wait_s * 0.999),
            "a frame's poll just before the wake rests"
        );
        assert!(
            !overlay.resting(clock + wait_s),
            "the poll at the wake works"
        );
        clock += wait_s;
        now = now.saturating_add(u64::try_from(wait.as_millis()).unwrap_or(u64::MAX));
    }
}

#[test]
fn with_nothing_scheduled_every_poll_rests_until_an_event_arrives() {
    let mut overlay = Overlay::new(Config::default(), REPLAY_EPOCH_MS);
    let mut tx = Tx::default();
    overlay.work(0.0, REPLAY_EPOCH_MS, &mut tx);
    assert!(overlay.resting(0.0));
    assert!(overlay.resting(86_400.0), "a day later it still rests");
    overlay.apply(Event::ZwiftConnected {
        at_ms: REPLAY_EPOCH_MS,
    });
    assert!(!overlay.resting(0.0), "an event ends the rest");
}

#[test]
fn an_event_in_the_middle_of_a_rest_is_worked_on_at_the_next_poll() {
    let mut overlay = playing("demo");
    let mut tx = Tx::default();
    overlay.work(0.0, REPLAY_EPOCH_MS, &mut tx);
    assert!(overlay.resting(0.0));
    overlay.apply(Event::ZwiftConnected {
        at_ms: REPLAY_EPOCH_MS,
    });
    assert!(!overlay.resting(0.0));
}
