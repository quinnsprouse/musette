use super::clock::BenchClock;
use super::moments::{Moment, moments};
use super::timeline::Timeline;
use super::workouts::WORKOUTS;
use crate::app::ride::replay::{Replay, Script};
use crate::app::ride::stories::board_config;
use spur_core::ride::{Event, PerSensor, Ride, Sensor};
use std::time::Duration;

pub const SENSORS: [Sensor; 3] = [Sensor::Power, Sensor::HeartRate, Sensor::Cadence];

// why: the bench's half of the overlay's state: its clock, the workout it plays and what is left of it, the workout's moments and timeline, the muted numbers and the bar loop. Wall times are the window's own clock, so a headless run plays the same every time.
pub struct Bench {
    pub(super) clock: BenchClock,
    pub(super) script: &'static Script,
    // why: ride time at the script's second 0; clock times on the bar read from it.
    pub(super) start_ms: u64,
    pub(super) replay: Option<Replay>,
    pub(super) muted: PerSensor<bool>,
    pub(super) bar_loop: Option<u64>,
    pub(super) moments: Vec<Moment>,
    pub(super) timeline: Timeline,
    pub(super) tuning_open: bool,
    // why: false until the window's clock is first read; a story is made before it shows, so its clock starts there.
    pub(super) anchored: bool,
    // why: the second the deck last drew, so a poll knows when the clock moved on.
    pub(super) drawn: u64,
}

fn ms(second: u32) -> u64 {
    u64::from(second).saturating_mul(1_000)
}

fn whole(ms: u64) -> u64 {
    ms.saturating_sub(ms % 1_000)
}

// why: a launch plays the Workout row's first ride.
pub fn first_script() -> &'static Script {
    let [first, ..] = &WORKOUTS;
    first.script
}

fn last_moment(moments: &[Moment]) -> u32 {
    moments
        .iter()
        .map(|moment| moment.second)
        .max()
        .unwrap_or(0)
}

impl Bench {
    // why: `origin_ms` is the ride time the script's second 0 stands at.
    pub fn new(origin_ms: u64) -> Bench {
        let script = first_script();
        let moments = moments(script);
        Bench {
            clock: BenchClock::frozen(whole(origin_ms), 0),
            script,
            start_ms: whole(origin_ms),
            replay: None,
            muted: PerSensor::default(),
            bar_loop: None,
            timeline: Timeline::of(script, last_moment(&moments)),
            moments,
            tuning_open: false,
            anchored: false,
            drawn: 0,
        }
    }

    pub fn now(&self, wall_ms: u64) -> u64 {
        self.clock.now(wall_ms)
    }

    pub fn clock(&self) -> &BenchClock {
        &self.clock
    }

    pub fn script(&self) -> &'static Script {
        self.script
    }

    pub fn moments(&self) -> &[Moment] {
        &self.moments
    }

    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }

    pub fn is_muted(&self, sensor: Sensor) -> bool {
        *self.muted.get(sensor)
    }

    pub fn looping(&self) -> bool {
        self.bar_loop.is_some()
    }

    pub fn tuning_open(&self) -> bool {
        self.tuning_open
    }

    // why: the whole second of the script the ride stands at.
    pub fn second(&self, wall_ms: u64) -> u64 {
        self.second_of(self.now(wall_ms))
    }

    // why: the whole second of the script at a ride time, as the view reads it from the last settle.
    pub fn second_of(&self, ride_ms: u64) -> u64 {
        ride_ms.saturating_sub(self.start_ms) / 1_000
    }

    // why: the last moment whose turn the ride has passed.
    pub fn current(&self, second: u64) -> Option<usize> {
        self.moments
            .iter()
            .rposition(|moment| u64::from(moment.turn) <= second)
    }

    // why: the first read of the window's clock holds the ride where it stands from then on.
    pub(super) fn anchor(&mut self, wall_ms: u64) {
        if !self.anchored {
            let ride = self.clock.now(self.clock.wall_ms());
            self.clock.set(ride, wall_ms);
            self.anchored = true;
        }
    }

    pub(super) fn choose(&mut self, script: &'static Script) {
        let moments = moments(script);
        self.timeline = Timeline::of(script, last_moment(&moments));
        self.moments = moments;
        self.script = script;
    }

    // why: the ride as the script leaves it `second` seconds in, built the way a story's fixture is: every scripted event up to that moment, through the same `apply`. A muted number stays dropped.
    pub fn rebuild(&mut self, second: u32, wall_ms: u64) -> Ride {
        let at_ms = self.start_ms.saturating_add(ms(second));
        self.clock.set(at_ms, wall_ms);
        let mut ride = Ride::new(board_config());
        let mut replay = Replay::new(self.script, self.start_ms);
        for event in replay.due(at_ms) {
            ride.apply(event);
        }
        for sensor in SENSORS.into_iter().filter(|sensor| self.is_muted(*sensor)) {
            ride.apply(Event::SensorDropped { sensor, at_ms });
        }
        self.replay = Some(replay);
        ride
    }

    // why: the scripted events that are due, less the readings of a muted number.
    pub fn due(&mut self, now_ms: u64) -> Vec<Event> {
        let muted = self.muted;
        let Some(replay) = &mut self.replay else {
            return Vec::new();
        };
        replay
            .due(now_ms)
            .into_iter()
            .filter(|event| match event {
                Event::Reading { sensor, .. } => !*muted.get(*sensor),
                Event::SensorDropped { .. }
                | Event::PlanChosen { .. }
                | Event::PlanCleared { .. }
                | Event::Rider { .. }
                | Event::Log { .. }
                | Event::TrainerTarget { .. }
                | Event::ZwiftConnected { .. }
                | Event::ZwiftDisconnected { .. }
                | Event::Bar { .. }
                | Event::Overlay { .. } => true,
            })
            .collect()
    }

    pub fn next_at(&self) -> Option<u64> {
        self.replay.as_ref().and_then(Replay::next_at)
    }

    // why: ride time at the timeline's end.
    pub fn end_ms(&self) -> u64 {
        self.start_ms.saturating_add(ms(self.timeline.length_s))
    }

    // why: the next whole second of ride time, when the deck's clock and playhead move on.
    pub fn next_second_ms(&self, wall_ms: u64) -> u64 {
        whole(self.now(wall_ms)).saturating_add(1_000)
    }

    // why: a ride wait scaled to real time, or the bar loop's next turn, whichever comes first.
    pub fn wall_wait(&self, ride: Option<Duration>, wall_ms: u64) -> Option<Duration> {
        let ride = ride.and_then(|ride| self.clock.wall_wait(ride));
        let looped = self
            .bar_loop
            .map(|due| Duration::from_millis(due.saturating_sub(wall_ms)));
        ride.into_iter().chain(looped).min()
    }
}
