use crate::next::drawn;
use crate::support::{at, read, secs, started};
use spur_core::ride::{Event, Phase, Ride, Sensor};
use spur_core::workout::Block;

// why: a fixed linear congruential generator, so the "random" rides are the same on every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33).checked_rem(sides).unwrap_or(0)
    }
}

fn mixed() -> Vec<Block> {
    vec![
        Block::warm_up(45, 500, 650),
        Block::ramp(30, 600, 1_000),
        Block::steady(44, 1_050),
        Block::steady(60, 550),
        Block::free_ride(20),
        Block::steady(50, 1_000).in_set(1, 2),
    ]
}

fn position(ride: &Ride, now: u64) -> Option<(usize, u64)> {
    match ride.snapshot(now).phase {
        Phase::Workout(view) | Phase::Paused(view) => Some((view.block, view.block_left_shown_s)),
        Phase::WaitingForZwift
        | Phase::Reconnecting
        | Phase::Connected
        | Phase::NumbersOnly(_)
        | Phase::Finished(_)
        | Phase::FreeRide(_) => None,
    }
}

fn assert_quiet_until_wake(ride: &Ride, now: u64, probe: u64, seed: u64) {
    let wake = ride.next_change(now);
    assert!(
        wake.is_none_or(|wake| wake > now),
        "seed {seed}: wakes in the past"
    );
    if wake.is_none_or(|wake| probe < wake) {
        let quiet = drawn(&ride.snapshot(now));
        assert_eq!(
            drawn(&ride.snapshot(probe)),
            quiet,
            "seed {seed}: changed before {wake:?}"
        );
    }
}

fn assert_in_order(seen: Option<(usize, u64)>, last: Option<(usize, u64)>, seed: u64) {
    if let (Some((block, shown)), Some((before_block, before_shown))) = (seen, last) {
        assert!(block >= before_block, "seed {seed}: went back a block");
        assert!(
            block > before_block || shown <= before_shown,
            "seed {seed}: countdown rose in block {block}"
        );
    }
}

struct Rider {
    dice: Dice,
    stopped_for: u64,
}

impl Rider {
    fn watts(&mut self) -> u32 {
        if self.stopped_for == 0 && self.dice.roll(12) == 0 {
            self.stopped_for = self.dice.roll(15).saturating_add(1);
        }
        if self.stopped_for > 0 {
            self.stopped_for = self.stopped_for.saturating_sub(1);
            return 0;
        }
        u32::try_from(self.dice.roll(300).saturating_add(60)).unwrap_or(0)
    }

    fn feed(&mut self, ride: &mut Ride, now: u64) {
        let watts = self.watts();
        read(ride, Sensor::Power, watts, now);
        if self.dice.roll(3) == 0 {
            let bpm = u32::try_from(self.dice.roll(60).saturating_add(110)).unwrap_or(0);
            read(ride, Sensor::HeartRate, bpm, now);
        }
        if self.dice.roll(25) == 0 {
            let target = u32::try_from(self.dice.roll(300).saturating_add(50)).unwrap_or(0);
            ride.apply(Event::TrainerTarget {
                watts: target,
                at_ms: now,
            });
        }
    }
}

fn assert_ride_keeps_order(seed: u64) {
    let mut rider = Rider {
        dice: Dice(seed),
        stopped_for: 0,
    };
    let mut ride = started(mixed());
    let mut now = at(secs(2));
    let mut last: Option<(usize, u64)> = None;
    while now < at(secs(400)) {
        let step = rider.dice.roll(1_400).saturating_add(100);
        let next_event = now.saturating_add(step);
        let probe = now.saturating_add(rider.dice.roll(step));
        assert_quiet_until_wake(&ride, now, probe, seed);
        for moment in [probe, next_event] {
            let seen = position(&ride, moment);
            assert_in_order(seen, last, seed);
            last = seen.or(last);
        }
        now = next_event;
        rider.feed(&mut ride, now);
    }
    assert!(last.is_some(), "seed {seed}: the workout ran");
}

#[test]
fn the_countdown_never_rises_and_the_block_never_goes_back_on_its_own() {
    for seed in 1..=40 {
        assert_ride_keeps_order(seed);
    }
}
