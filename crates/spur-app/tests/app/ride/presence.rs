use spur::app::ride::{Overlay, now_ms};
use spur_core::ride::{Config, Event, PEEK_MS, Phase};
use std::time::Duration;

fn launched() -> (Overlay, u64) {
    let now = now_ms();
    (Overlay::new(Config::default(), now), now)
}

#[test]
fn with_zwift_closed_the_pill_is_away_and_nothing_wakes_it() {
    let (overlay, now) = launched();
    assert_eq!(overlay.snapshot().phase, Phase::WaitingForZwift);
    assert!(overlay.snapshot().hidden);
    assert_eq!(overlay.wake_in(now), None);
    assert!(
        overlay.drawn(),
        "with no window there is nothing to wait for"
    );
}

#[test]
fn opening_the_app_shows_the_pill_for_a_moment() {
    let (mut overlay, now) = launched();
    assert!(
        overlay.peek(&mut rune::Tx::default()),
        "the pill came into view"
    );
    assert!(!overlay.snapshot().hidden);
    let wake = overlay.wake_in(overlay.taken_ms());
    assert_eq!(wake, Some(Duration::from_millis(PEEK_MS)));
    let later = overlay.taken_ms().saturating_add(PEEK_MS);
    assert!(overlay.tick(later), "the pill left");
    assert!(overlay.snapshot().hidden);
    assert!(later >= now);
}

#[test]
fn a_pill_the_pointer_rests_on_stays_until_it_leaves() {
    let (mut overlay, _) = launched();
    let mut tx = rune::Tx::default();
    overlay.peek(&mut tx);
    overlay.rest_on();
    let end = overlay.taken_ms().saturating_add(PEEK_MS);
    overlay.tick(end);
    assert!(!overlay.snapshot().hidden, "held by the pointer");
    overlay.rested(false, &mut tx);
    overlay.tick(end.saturating_add(PEEK_MS));
    assert!(overlay.snapshot().hidden, "gone once the pointer has left");
}

#[test]
fn zwift_opening_brings_the_pill_and_keeps_it() {
    let (mut overlay, now) = launched();
    overlay.apply(Event::ZwiftConnected { at_ms: now });
    overlay.tick(now);
    assert!(!overlay.snapshot().hidden);
    overlay.tick(now.saturating_add(PEEK_MS.saturating_mul(100)));
    assert!(!overlay.snapshot().hidden);
    overlay.apply(Event::ZwiftDisconnected {
        at_ms: now.saturating_add(1),
    });
    overlay.tick(now.saturating_add(1));
    assert!(overlay.snapshot().hidden, "and Zwift closing takes it");
}

#[test]
fn a_peek_never_offers_an_update() {
    let (mut overlay, _) = launched();
    overlay.offer(Some(spur::app::ride::STORY_VERSION));
    overlay.peek(&mut rune::Tx::default());
    assert!(!overlay.snapshot().hidden);
    assert_eq!(overlay.notice(), None);
    assert!(overlay.offered().is_some(), "the menu still has its row");
}
