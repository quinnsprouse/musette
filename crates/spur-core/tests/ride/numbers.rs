use crate::support::{FOUND, T0, at, config, log, pedal, plan, press, read, secs};
use spur_core::ride::{
    Bar, BarRequest, BarShut, CONNECTED_MS, Certainty, Config, Event, LogLine, NumbersOnly,
    OverlayRequest, Phase, PowerShown, Ride, RiderAction, Sensor, Shown,
};
use spur_core::workout::{Block, NumbersOnlyReason, Plan};
use spur_core::zone::{HrZone, HrZones};
use std::sync::Arc;

fn connected(config: Config) -> Ride {
    let mut ride = Ride::new(config);
    ride.apply(Event::ZwiftConnected { at_ms: FOUND });
    ride
}

#[test]
fn before_zwift_there_is_one_line_and_a_lost_link_says_reconnecting() {
    let mut ride = Ride::new(config());
    assert_eq!(ride.snapshot(T0).phase, Phase::WaitingForZwift);
    assert_eq!(ride.next_change(T0), None);
    ride.apply(Event::ZwiftConnected { at_ms: T0 });
    let riding = Phase::NumbersOnly(NumbersOnly::NoPlan);
    assert_eq!(ride.snapshot(at(CONNECTED_MS)).phase, riding);
    ride.apply(Event::ZwiftDisconnected { at_ms: at(secs(5)) });
    let lost = ride.snapshot(at(secs(5)));
    assert_eq!(lost.phase, Phase::Reconnecting);
    assert_eq!(lost.bar, Bar::Shut(BarShut::Quiet));
    ride.apply(Event::ZwiftConnected { at_ms: at(secs(9)) });
    let back = at(secs(9));
    assert_eq!(ride.snapshot(back).phase, Phase::Connected);
    assert_eq!(
        ride.snapshot(back.saturating_add(CONNECTED_MS)).phase,
        riding
    );
}

#[test]
fn a_pill_that_was_looking_for_zwift_says_it_found_it_and_then_goes_on() {
    let mut ride = Ride::new(config());
    ride.apply(Event::ZwiftConnected { at_ms: T0 });
    let found = ride.snapshot(T0);
    assert_eq!(found.phase, Phase::Connected);
    assert_eq!(found.bar, Bar::Shut(BarShut::Quiet), "it is one line");
    let ends = at(CONNECTED_MS);
    assert_eq!(ride.next_change(T0), Some(ends), "the overlay wakes then");
    assert_eq!(
        ride.snapshot(ends.saturating_sub(1)).phase,
        Phase::Connected
    );
    assert_eq!(
        ride.snapshot(ends).phase,
        Phase::NumbersOnly(NumbersOnly::NoPlan)
    );
    assert_eq!(ride.next_change(ends), None);
}

#[test]
fn a_bar_asked_for_while_it_says_so_waits_for_the_numbers() {
    let mut ride = Ride::new(config());
    ride.apply(Event::ZwiftConnected { at_ms: T0 });
    ride.apply(Event::Bar {
        request: BarRequest::Open,
        at_ms: at(500),
    });
    assert_eq!(ride.snapshot(at(500)).bar, Bar::Shut(BarShut::Quiet));
}

#[test]
fn a_workout_that_starts_while_it_says_so_is_shown_at_once() {
    let mut ride = Ride::new(config());
    ride.apply(Event::ZwiftConnected { at_ms: T0 });
    ride.apply(Event::PlanChosen {
        plan: plan(vec![Block::steady(120, 900)]),
        at_ms: T0,
    });
    assert_eq!(ride.snapshot(at(400)).phase, Phase::Connected);
    log(&mut ride, LogLine::WorkoutStarted, 0, at(500));
    assert!(
        ride.snapshot(at(500)).workout().is_some(),
        "the countdown never waits behind the words"
    );
}

#[test]
fn a_pill_already_showing_numbers_never_stops_to_say_zwift_was_found() {
    let mut ride = Ride::new(config());
    read(&mut ride, Sensor::Power, 150, T0);
    let numbers = Phase::NumbersOnly(NumbersOnly::NoPlan);
    assert_eq!(ride.snapshot(T0).phase, numbers);
    ride.apply(Event::ZwiftConnected { at_ms: at(200) });
    assert_eq!(ride.snapshot(at(200)).phase, numbers);
}

#[test]
fn riding_with_no_plan_or_before_the_start_shows_the_numbers_only() {
    let mut ride = connected(config());
    pedal(&mut ride, 0, 3, 180);
    let snapshot = ride.snapshot(at(secs(3)));
    assert_eq!(snapshot.phase, Phase::NumbersOnly(NumbersOnly::NoPlan));
    assert_eq!(snapshot.power, Shown::Fresh(180));
    assert_eq!(snapshot.certainty(), Certainty::Unknown);
    log(&mut ride, LogLine::WorkoutStarted, 4, at(secs(5)));
    assert_eq!(
        ride.snapshot(at(secs(5))).phase,
        Phase::NumbersOnly(NumbersOnly::NoPlan),
        "Zwift started a workout Musette has no file for"
    );
}

#[test]
fn a_plan_that_a_clock_cannot_follow_carries_its_reason() {
    let mut ride = connected(config());
    let name: Arc<str> = Arc::from("Route ride");
    ride.apply(Event::PlanChosen {
        plan: Plan::NumbersOnly {
            name: name.clone(),
            reason: NumbersOnlyReason::RouteBased,
        },
        at_ms: T0,
    });
    let expected = Phase::NumbersOnly(NumbersOnly::CannotFollow {
        name,
        reason: NumbersOnlyReason::RouteBased,
    });
    assert_eq!(ride.snapshot(T0).phase, expected);
    log(&mut ride, LogLine::WorkoutStarted, 1, at(secs(2)));
    press(&mut ride, RiderAction::Start, at(secs(3)));
    assert_eq!(ride.snapshot(at(secs(3))).phase, expected);
}

#[test]
fn a_strap_that_drops_is_held_then_dashed_while_power_carries_on() {
    let mut ride = connected(config());
    for second in 0..=10 {
        read(&mut ride, Sensor::HeartRate, 140, at(secs(second)));
    }
    pedal(&mut ride, 0, 20, 200);
    assert_eq!(ride.snapshot(at(11_999)).heart_rate, Shown::Fresh(140));
    assert_eq!(ride.snapshot(at(secs(12))).heart_rate, Shown::Held(140));
    assert_eq!(ride.snapshot(at(14_999)).heart_rate, Shown::Held(140));
    let dashed = ride.snapshot(at(secs(15)));
    assert_eq!(dashed.heart_rate, Shown::Missing);
    assert_eq!(dashed.power, Shown::Fresh(200));

    let mut dropped = connected(config());
    read(&mut dropped, Sensor::HeartRate, 140, at(secs(10)));
    dropped.apply(Event::SensorDropped {
        sensor: Sensor::HeartRate,
        at_ms: at(10_500),
    });
    assert_eq!(dropped.snapshot(at(10_500)).heart_rate, Shown::Held(140));
    assert_eq!(dropped.snapshot(at(13_499)).heart_rate, Shown::Held(140));
    assert_eq!(dropped.snapshot(at(13_500)).heart_rate, Shown::Missing);
}

#[test]
fn power_follows_the_smoothing_setting_and_heart_rate_can_carry_its_zone() {
    let zones = HrZones::from_max(188).unwrap_or_else(|error| panic!("{error:?}"));
    let config = Config {
        power_shown: PowerShown::ThreeSecond,
        heart_zones: Some(zones),
        ..config()
    };
    let mut ride = connected(config);
    for (second, watts) in [(0, 100), (1, 200), (2, 300)] {
        read(&mut ride, Sensor::Power, watts, at(secs(second)));
    }
    read(&mut ride, Sensor::HeartRate, 140, at(secs(2)));
    read(&mut ride, Sensor::Cadence, 88, at(secs(2)));
    let snapshot = ride.snapshot(at(secs(2)));
    assert_eq!(snapshot.power, Shown::Fresh(200));
    assert_eq!(snapshot.heart_zone, Some(HrZone::Z3));
    assert_eq!(snapshot.cadence, Shown::Fresh(88));
    assert_eq!(
        connected(super::support::config()).snapshot(T0).heart_zone,
        None
    );
}

#[test]
fn the_overlay_can_be_hidden_and_shown() {
    let mut ride = connected(config());
    ride.apply(Event::Overlay {
        request: OverlayRequest::Hide,
        at_ms: at(secs(1)),
    });
    assert!(ride.snapshot(at(secs(1))).hidden);
    ride.apply(Event::Overlay {
        request: OverlayRequest::Show,
        at_ms: at(secs(2)),
    });
    assert!(!ride.snapshot(at(secs(2))).hidden);
}

fn started_without_file() -> Ride {
    let mut ride = connected(config());
    ride.apply(Event::PlanChosen {
        plan: Plan::NumbersOnly {
            name: Arc::from("Synced ride"),
            reason: NumbersOnlyReason::NotFound,
        },
        at_ms: T0,
    });
    log(&mut ride, LogLine::WorkoutStarted, 1, at(secs(1)));
    ride
}

#[test]
fn recent_erg_is_available_without_a_file_or_screen_and_is_never_live_power() {
    use spur_core::ride::ERG_FRESH_MS;
    let mut ride = started_without_file();
    let at_ms = at(secs(4));
    log(&mut ride, LogLine::TargetSet { watts: 171 }, 4, at_ms);
    let snapshot = ride.snapshot(at_ms);
    assert_eq!(snapshot.erg_watts, Some(171));
    assert_eq!(snapshot.power, Shown::Missing);
    assert_eq!(snapshot.interval, None);
    let expires = at_ms.saturating_add(ERG_FRESH_MS);
    assert_eq!(ride.next_change(at_ms), Some(expires));
    assert_eq!(ride.snapshot(expires).erg_watts, None);
    log(&mut ride, LogLine::TargetSet { watts: 147 }, 4, expires);
    assert_eq!(ride.snapshot(expires).erg_watts, None);
}

#[test]
fn a_trainer_command_cannot_leak_through_a_pause_skip_or_workout_change() {
    let mut ride = started_without_file();
    let send = |ride: &mut Ride, second| {
        ride.apply(Event::TrainerTarget {
            watts: 76,
            at_ms: at(secs(second)),
        })
    };
    send(&mut ride, 3);
    read(&mut ride, Sensor::Power, 90, at(secs(3)));
    assert_eq!(ride.snapshot(at(secs(3))).power, Shown::Fresh(90));
    assert_eq!(ride.snapshot(at(secs(3))).erg_watts, Some(76));
    log(&mut ride, LogLine::PauseRequested, 4, at(secs(4)));
    send(&mut ride, 6);
    assert_eq!(ride.snapshot(at(secs(6))).erg_watts, None);
    log(&mut ride, LogLine::ResumeRequested, 7, at(secs(7)));
    send(&mut ride, 8);
    log(&mut ride, LogLine::Skip, 9, at(secs(9)));
    assert_eq!(ride.snapshot(at(secs(9))).erg_watts, None);
    send(&mut ride, 10);
    ride.apply(Event::PlanCleared {
        at_ms: at(secs(11)),
    });
    assert_eq!(ride.snapshot(at(secs(11))).erg_watts, None);
}
