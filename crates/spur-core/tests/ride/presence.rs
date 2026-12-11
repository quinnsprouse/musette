use crate::support::{T0, at, config, secs};
use spur_core::ride::{Event, OverlayRequest, PEEK_MS, Phase, Presence, Ride};

fn ask(ride: &mut Ride, request: OverlayRequest, at_ms: u64) {
    ride.apply(Event::Overlay { request, at_ms });
}

#[test]
fn with_zwift_closed_the_pill_is_away_and_wakes_for_nothing() {
    let ride = Ride::new(config());
    let waiting = ride.snapshot(T0);
    assert_eq!(waiting.phase, Phase::WaitingForZwift);
    assert!(waiting.hidden);
    assert_eq!(ride.next_change(T0), None);
}

#[test]
fn a_launch_shows_the_pill_for_a_moment_and_then_it_goes() {
    let mut ride = Ride::new(config());
    ask(&mut ride, OverlayRequest::Peek, T0);
    assert!(!ride.snapshot(T0).hidden);
    assert_eq!(ride.next_change(T0), Some(at(PEEK_MS)));
    assert!(!ride.snapshot(at(PEEK_MS - 1)).hidden);
    assert!(ride.snapshot(at(PEEK_MS)).hidden);
    assert_eq!(ride.next_change(at(PEEK_MS)), None);
    assert_eq!(ride.presence(), Presence::Following);
}

#[test]
fn zwift_opening_brings_the_pill_and_zwift_closing_takes_it() {
    let mut ride = Ride::new(config());
    ride.apply(Event::ZwiftConnected { at_ms: T0 });
    assert!(!ride.snapshot(T0).hidden);
    assert!(!ride.snapshot(at(secs(600))).hidden);
    ride.apply(Event::ZwiftDisconnected {
        at_ms: at(secs(700)),
    });
    assert!(ride.snapshot(at(secs(700))).hidden);
}

#[test]
fn a_peek_that_ends_with_zwift_open_changes_nothing() {
    let mut ride = Ride::new(config());
    ask(&mut ride, OverlayRequest::Peek, T0);
    ride.apply(Event::ZwiftConnected { at_ms: at(500) });
    assert!(!ride.snapshot(at(PEEK_MS)).hidden);
    assert_ne!(ride.next_change(at(500)), Some(at(PEEK_MS)));
}

#[test]
fn the_riders_choice_holds_until_zwift_next_opens_or_closes() {
    let mut ride = Ride::new(config());
    ask(&mut ride, OverlayRequest::Show, T0);
    assert!(!ride.snapshot(at(secs(3_600))).hidden);
    ride.apply(Event::ZwiftConnected { at_ms: at(secs(1)) });
    ask(&mut ride, OverlayRequest::Hide, at(secs(2)));
    assert!(ride.snapshot(at(secs(900))).hidden);
    // why: a second word that Zwift is open is not a new sitting.
    ride.apply(Event::ZwiftConnected { at_ms: at(secs(3)) });
    assert!(ride.snapshot(at(secs(3))).hidden);
    ride.apply(Event::ZwiftDisconnected { at_ms: at(secs(4)) });
    assert_eq!(ride.presence(), Presence::Following);
    ride.apply(Event::ZwiftConnected { at_ms: at(secs(5)) });
    assert!(!ride.snapshot(at(secs(5))).hidden);
}

#[test]
fn a_peek_never_shows_a_pill_the_rider_hid() {
    let mut ride = Ride::new(config());
    ask(&mut ride, OverlayRequest::Hide, T0);
    ask(&mut ride, OverlayRequest::Peek, at(secs(1)));
    assert!(ride.snapshot(at(secs(1))).hidden);
    assert_eq!(ride.next_change(at(secs(1))), None);
}
