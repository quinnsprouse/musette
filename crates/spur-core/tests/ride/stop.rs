use crate::support::{at, block_and_left, chosen_with, config, left, log, pedal, secs, started};
use spur_core::ride::{Bar, BarShut, Config, HoldFrom, LogLine, Phase, Restart, Ride, StopRule};
use spur_core::workout::Block;

fn long_then_short() -> Vec<Block> {
    vec![Block::steady(120, 700), Block::steady(60, 900)]
}

fn started_with(config: Config, blocks: Vec<Block>) -> Ride {
    let mut ride = chosen_with(config, blocks);
    log(&mut ride, LogLine::WorkoutStarted, 0, at(secs(2)));
    ride
}

#[test]
fn a_stop_holds_the_clock_by_the_provisional_rule_and_restarts_on_the_first_stroke() {
    let mut ride = started(long_then_short());
    pedal(&mut ride, 3, 30, 175);
    pedal(&mut ride, 31, 50, 0);
    assert!(matches!(ride.snapshot(at(33_999)).phase, Phase::Workout(_)));
    assert_eq!(block_and_left(&ride, at(33_999)), Some((0, 85_701)));
    let stopped = ride.snapshot(at(secs(45)));
    assert!(matches!(stopped.phase, Phase::Paused(_)));
    assert_eq!(left(&stopped), Some(85_700));
    assert_eq!(stopped.bar, Bar::Shut(BarShut::Paused));
    pedal(&mut ride, 51, 52, 175);
    let moving = ride.snapshot(at(secs(52)));
    assert!(matches!(moving.phase, Phase::Workout(_)));
    assert_eq!(left(&moving), Some(84_700));
}

#[test]
fn a_stop_across_a_block_boundary_does_not_change_block_while_held() {
    let mut ride = started(vec![Block::steady(60, 700), Block::steady(60, 900)]);
    pedal(&mut ride, 3, 54, 175);
    pedal(&mut ride, 55, 90, 0);
    assert_eq!(block_and_left(&ride, at(secs(58))), Some((0, 1_700)));
    assert_eq!(block_and_left(&ride, at(secs(90))), Some((0, 1_700)));
    assert!(matches!(
        ride.snapshot(at(secs(90))).phase,
        Phase::Paused(_)
    ));
    pedal(&mut ride, 91, 92, 175);
    assert_eq!(block_and_left(&ride, at(92_699)), Some((0, 1)));
    assert_eq!(block_and_left(&ride, at(92_700)), Some((1, 60_000)));
}

#[test]
fn the_stop_rule_can_be_switched_off() {
    let config = Config {
        stop: None,
        ..config()
    };
    let mut ride = started_with(config, long_then_short());
    pedal(&mut ride, 3, 30, 175);
    pedal(&mut ride, 31, 50, 0);
    assert!(matches!(
        ride.snapshot(at(secs(45))).phase,
        Phase::Workout(_)
    ));
    assert_eq!(block_and_left(&ride, at(secs(45))), Some((0, 74_700)));
}

#[test]
fn the_stop_rule_can_back_date_the_hold_and_wait_before_restarting() {
    let rule = StopRule {
        hold_from: HoldFrom::FirstLowReading,
        restart: Restart::AboveFor { ms: 2_000 },
        ..StopRule::PROVISIONAL
    };
    let config = Config {
        stop: Some(rule),
        ..config()
    };
    let mut ride = started_with(config, long_then_short());
    pedal(&mut ride, 3, 30, 175);
    pedal(&mut ride, 31, 33, 0);
    assert_eq!(block_and_left(&ride, at(secs(33))), Some((0, 86_700)));
    pedal(&mut ride, 34, 50, 0);
    assert_eq!(block_and_left(&ride, at(secs(34))), Some((0, 88_700)));
    pedal(&mut ride, 51, 52, 175);
    assert!(matches!(ride.snapshot(at(52_500)).phase, Phase::Paused(_)));
    pedal(&mut ride, 53, 53, 175);
    let moving = ride.snapshot(at(secs(53)));
    assert!(matches!(moving.phase, Phase::Workout(_)));
    assert_eq!(left(&moving), Some(88_700_u64.saturating_sub(2_000)));
}
