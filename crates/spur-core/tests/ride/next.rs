use crate::support::{FOUND, T0, at, chosen_with, config, log, pedal, read, secs, started, when};
use spur_core::ride::{
    Config, Event, LogLine, Phase, Ride, Rounding, Sensor, Snapshot, TargetView,
};
use spur_core::workout::Block;
use spur_core::zone::{Effort, PowerZone};

fn two_blocks() -> Vec<Block> {
    vec![Block::steady(60, 700), Block::steady(60, 900)]
}

fn rounded_up() -> Ride {
    let config = Config {
        rounding: Rounding::Up,
        ..config()
    };
    let mut ride = chosen_with(config, two_blocks());
    log(&mut ride, LogLine::WorkoutStarted, 0, at(secs(2)));
    ride
}

// why: what the pill and bar would draw, leaving out the millisecond fields that change every instant.
pub fn drawn(snapshot: &Snapshot) -> String {
    let phase = match &snapshot.phase {
        Phase::Workout(view) | Phase::Paused(view) => format!(
            "{} {} {} {:?} {:?} {:?}",
            matches!(snapshot.phase, Phase::Paused(_)),
            view.block,
            view.block_left_shown_s,
            view.inverted,
            view.effort,
            view.target.map(|target| target.now_watts),
        ),
        Phase::Finished(finished) => format!("finished {}", finished.celebrating),
        Phase::FreeRide(free) => format!("free {} {:?}", free.ridden_shown_s, free.effort),
        Phase::WaitingForZwift | Phase::Reconnecting | Phase::Connected | Phase::NumbersOnly(_) => {
            format!("{:?}", snapshot.phase)
        }
    };
    format!(
        "{phase} {:?} {:?} {:?} {:?} {:?} {:?}",
        snapshot.power,
        snapshot.heart_rate,
        snapshot.cadence,
        snapshot.heart_zone,
        snapshot.bar,
        snapshot.nudge
    )
}

fn assert_next(ride: &Ride, now: u64, expected: Option<u64>) {
    let next = ride.next_change(now);
    assert_eq!(next, expected, "from {now}");
    if let Some(next) = next {
        let before = drawn(&ride.snapshot(now));
        assert_eq!(
            drawn(&ride.snapshot(next.saturating_sub(1))),
            before,
            "steady until {next}"
        );
        assert_ne!(drawn(&ride.snapshot(next)), before, "changes at {next}");
    }
}

#[test]
fn next_change_is_the_next_second_shown_under_either_rounding() {
    let down = started(two_blocks());
    assert_next(&down, when(10_500), Some(when(11_001)));
    let up = rounded_up();
    assert_next(&up, when(10_500), Some(when(11_000)));
}

#[test]
fn next_change_finds_the_bar_edges() {
    let ride = started(two_blocks());
    assert_next(&ride, when(49_500), Some(when(50_000)));
    assert_next(&ride, when(67_500), Some(when(68_000)));
    assert_next(&ride, when(59_999), Some(when(60_000)));
}

#[test]
fn next_change_after_a_reading_follows_the_hold_and_the_dash() {
    let mut ride = Ride::new(config());
    ride.apply(Event::ZwiftConnected { at_ms: FOUND });
    read(&mut ride, Sensor::HeartRate, 140, T0);
    assert_next(&ride, T0, Some(at(secs(2))));
    assert_next(&ride, at(secs(2)), Some(at(secs(5))));
    assert_eq!(ride.next_change(at(secs(5))), None);
}

#[test]
fn next_change_while_stopped_waits_for_the_sensors_and_the_end_time() {
    let mut ride = started(vec![Block::steady(120, 700)]);
    pedal(&mut ride, 3, 10, 175);
    pedal(&mut ride, 11, 20, 0);
    assert!(matches!(
        ride.snapshot(at(secs(20))).phase,
        Phase::Paused(_)
    ));
    assert_next(&ride, at(secs(20)), Some(at(secs(22))));
    assert_next(&ride, at(secs(22)), Some(at(secs(25))));
    assert_eq!(ride.next_change(at(secs(25))), Some(at(34_300)));
}

#[test]
fn next_change_after_the_finish_is_the_fold() {
    let ride = started(vec![Block::steady(30, 700)]);
    assert_next(&ride, when(31_000), Some(when(50_000)));
    assert_eq!(ride.next_change(when(50_000)), None);
}

#[test]
fn a_ramp_changes_its_target_and_effort_as_it_climbs_and_wakes_the_overlay_for_it() {
    let ride = started(vec![Block::ramp(60, 500, 1_100)]);
    let look = |now: u64| {
        ride.snapshot(now)
            .workout()
            .map(|view| (view.effort, view.target))
    };
    let target = |now_watts: u32| TargetView {
        now_watts,
        start_watts: 125,
        end_watts: 275,
    };
    let recovery = Effort::Zone(PowerZone::Recovery);
    let endurance = Effort::Zone(PowerZone::Endurance);
    assert_eq!(look(when(5_999)), Some((recovery, Some(target(140)))));
    assert_eq!(look(when(6_000)), Some((endurance, Some(target(140)))));
    assert_next(&ride, when(5_500), Some(when(6_000)));
}
