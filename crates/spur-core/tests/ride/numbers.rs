use crate::support::{T0, at, config, log, pedal, press, read, secs};
use spur_core::ride::{
    Bar, BarShut, Certainty, Config, Event, LogLine, NumbersOnly, OverlayRequest, Phase,
    PowerShown, Ride, RiderAction, Sensor, Shown,
};
use spur_core::workout::{NumbersOnlyReason, Plan};
use spur_core::zone::{HrZone, HrZones};
use std::sync::Arc;

fn connected(config: Config) -> Ride {
    let mut ride = Ride::new(config);
    ride.apply(Event::ZwiftConnected { at_ms: T0 });
    ride
}

#[test]
fn before_zwift_there_is_one_line_and_a_lost_link_says_reconnecting() {
    let mut ride = Ride::new(config());
    assert_eq!(ride.snapshot(T0).phase, Phase::WaitingForZwift);
    assert_eq!(ride.next_change(T0), None);
    ride.apply(Event::ZwiftConnected { at_ms: T0 });
    let riding = Phase::NumbersOnly(NumbersOnly::NoPlan);
    assert_eq!(ride.snapshot(T0).phase, riding);
    ride.apply(Event::ZwiftDisconnected { at_ms: at(secs(5)) });
    let lost = ride.snapshot(at(secs(5)));
    assert_eq!(lost.phase, Phase::Reconnecting);
    assert_eq!(lost.bar, Bar::Shut(BarShut::Quiet));
    ride.apply(Event::ZwiftConnected { at_ms: at(secs(9)) });
    assert_eq!(ride.snapshot(at(secs(9))).phase, riding);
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
