use crate::support::{T0, at, chosen, log, pedal, read, secs, started};
use spur_core::ride::{
    Bar, BarOpen, BarShut, Event, FreeRide, LogLine, Phase, Ride, Sensor, Shown, Summary,
};
use spur_core::workout::Block;
use spur_core::zone::{Effort, PowerZone};

fn ride_on(ride: &mut Ride, from_s: u64, to_s: u64) {
    for second in from_s..=to_s {
        let now = at(secs(second));
        read(ride, Sensor::Power, 200, now);
        read(ride, Sensor::HeartRate, 150, now);
        read(ride, Sensor::Cadence, 90, now);
    }
}

// why: a 30-second workout Zwift started at T0, ridden at a steady 200 W, 150 bpm and 90 rpm; it ends at T0 + 29.7 s.
fn short_workout(to_s: u64) -> Ride {
    let mut ride = chosen(vec![Block::steady(30, 700)]);
    log(&mut ride, LogLine::WorkoutStarted, 0, T0);
    ride_on(&mut ride, 0, to_s);
    ride
}

fn finished(ride: &Ride, now: u64) -> Option<(Summary, bool)> {
    if let Phase::Finished(finished) = ride.snapshot(now).phase {
        Some((finished.summary, finished.celebrating))
    } else {
        None
    }
}

fn free_ride(ride: &Ride, now: u64) -> Option<FreeRide> {
    if let Phase::FreeRide(free) = ride.snapshot(now).phase {
        Some(free)
    } else {
        None
    }
}

#[test]
fn the_last_block_ending_opens_the_bar_with_the_workouts_averages() {
    let ride = short_workout(30);
    let summary = finished(&ride, at(secs(30))).map(|(summary, _)| summary);
    let expected = Summary {
        name: "Made up".into(),
        average_power: Some(200),
        average_heart_rate: Some(150),
        average_cadence: Some(90),
        ridden_ms: 29_000,
        blocks_done: 1,
        blocks: 1,
        kilojoules: 5,
    };
    assert_eq!(summary, Some(expected));
    assert_eq!(ride.snapshot(at(secs(30))).bar, Bar::Open(BarOpen::Finish));
}

#[test]
fn after_twenty_seconds_the_finish_folds_while_the_numbers_keep_running() {
    let ride = short_workout(49);
    assert_eq!(
        finished(&ride, at(49_699)).map(|(_, party)| party),
        Some(true)
    );
    assert_eq!(
        finished(&ride, at(49_700)).map(|(_, party)| party),
        Some(false)
    );
    let done = ride.snapshot(at(49_700));
    assert_eq!(done.bar, Bar::Shut(BarShut::Quiet));
    assert_eq!(
        (done.power, done.heart_rate),
        (Shown::Fresh(200), Shown::Fresh(150))
    );
}

#[test]
fn a_minute_of_pedalling_after_the_finish_becomes_a_free_ride() {
    let ride = short_workout(89);
    assert!(finished(&ride, at(89_699)).is_some());
    let free = free_ride(&ride, at(89_700));
    let expected = FreeRide {
        ridden_ms: 89_700,
        ridden_shown_s: 89,
        effort: Some(Effort::Zone(PowerZone::Tempo)),
        average_power: Some(200),
        kilojoules: 17,
    };
    assert_eq!(free, Some(expected));
}

#[test]
fn quitting_early_goes_straight_to_a_free_ride() {
    let mut ride = started(vec![Block::steady(120, 700)]);
    pedal(&mut ride, 3, 30, 180);
    log(&mut ride, LogLine::WorkoutFinished, 30, at(secs(32)));
    assert!(free_ride(&ride, at(secs(32))).is_some());
    assert_eq!(ride.snapshot(at(secs(32))).bar, Bar::Shut(BarShut::Quiet));

    let mut cleared = started(vec![Block::steady(120, 700)]);
    cleared.apply(Event::PlanCleared {
        at_ms: at(secs(10)),
    });
    assert!(free_ride(&cleared, at(secs(10))).is_some());
}

#[test]
fn a_free_ride_changes_its_icon_only_after_five_seconds_in_a_new_zone() {
    let effort = |ride: &Ride, now: u64| free_ride(ride, now).and_then(|free| free.effort);
    let endurance = Some(Effort::Zone(PowerZone::Endurance));
    let threshold = Some(Effort::Zone(PowerZone::Threshold));
    let mut ride = started(vec![Block::steady(120, 700)]);
    ride.apply(Event::PlanCleared { at_ms: at(secs(2)) });
    pedal(&mut ride, 3, 12, 150);
    assert_eq!(effort(&ride, at(12_500)), endurance);
    pedal(&mut ride, 13, 19, 250);
    assert_eq!(effort(&ride, at(19_999)), endurance);
    assert_eq!(effort(&ride, at(secs(20))), threshold);
    pedal(&mut ride, 20, 25, 250);
    pedal(&mut ride, 26, 27, 400);
    pedal(&mut ride, 28, 35, 250);
    assert_eq!(
        effort(&ride, at(secs(35))),
        threshold,
        "a short surge leaves it"
    );
    assert_eq!(ride.snapshot(at(secs(35))).bar, Bar::Shut(BarShut::Quiet));
}
