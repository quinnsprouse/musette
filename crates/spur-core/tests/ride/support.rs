use spur_core::ride::{Config, Event, LogLine, Ride, RiderAction, Sensor, Snapshot};
use spur_core::workout::{Block, Plan, Workout};
use spur_core::zone::Ftp;
use std::sync::Arc;

// why: a whole second on the wall clock, so log stamps line up with it exactly.
pub const T0: u64 = 1_000_000;
// why: Zwift was found a while before the rides here begin, so the pill has finished saying so.
pub const FOUND: u64 = T0 - 10_000;
pub const STAMP0: u64 = 1_000;
pub const MARGIN: u64 = 300;

pub fn secs(seconds: u64) -> u64 {
    seconds.saturating_mul(1_000)
}

pub fn at(ms: u64) -> u64 {
    T0.saturating_add(ms)
}

// why: the wall moment at which a ride started by a log line stamped STAMP0 shows `elapsed` on its workout clock.
pub fn when(elapsed: u64) -> u64 {
    T0.saturating_add(elapsed).saturating_sub(MARGIN)
}

pub fn config() -> Config {
    Config {
        ftp: Ftp::new(250).unwrap_or_default(),
        early_margin_ms: MARGIN,
        ..Config::default()
    }
}

pub fn plan(blocks: Vec<Block>) -> Plan {
    let workout = Workout::new("Made up", blocks);
    assert!(workout.is_ok(), "{workout:?}");
    workout.map_or(Plan::None, |workout| Plan::Timed(Arc::new(workout)))
}

pub fn chosen_with(config: Config, blocks: Vec<Block>) -> Ride {
    let mut ride = Ride::new(config);
    ride.apply(Event::ZwiftConnected { at_ms: FOUND });
    ride.apply(Event::PlanChosen {
        plan: plan(blocks),
        at_ms: T0,
    });
    ride
}

pub fn chosen(blocks: Vec<Block>) -> Ride {
    chosen_with(config(), blocks)
}

pub fn log(ride: &mut Ride, line: LogLine, stamp_offset_s: u64, arrived: u64) {
    ride.apply(Event::Log {
        line,
        stamp_s: STAMP0.saturating_add(stamp_offset_s),
        arrived_ms: arrived,
    });
}

// why: Zwift started the workout at T0; its log line lands two seconds later.
pub fn started(blocks: Vec<Block>) -> Ride {
    let mut ride = chosen(blocks);
    log(&mut ride, LogLine::WorkoutStarted, 0, at(secs(2)));
    ride
}

pub fn press(ride: &mut Ride, action: RiderAction, at_ms: u64) {
    ride.apply(Event::Rider { action, at_ms });
}

pub fn read(ride: &mut Ride, sensor: Sensor, value: u32, at_ms: u64) {
    ride.apply(Event::Reading {
        sensor,
        value,
        at_ms,
    });
}

// why: one power reading a second, from and to whole seconds after T0, both included.
pub fn pedal(ride: &mut Ride, from_s: u64, to_s: u64, watts: u32) {
    for second in from_s..=to_s {
        read(ride, Sensor::Power, watts, at(secs(second)));
    }
}

pub fn left(snapshot: &Snapshot) -> Option<u64> {
    snapshot.workout().map(|view| view.block_left_ms)
}

pub fn block_and_left(ride: &Ride, now: u64) -> Option<(usize, u64)> {
    ride.snapshot(now)
        .workout()
        .map(|view| (view.block, view.block_left_ms))
}
