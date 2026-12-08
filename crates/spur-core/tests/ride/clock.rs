use crate::support::{T0, at, block_and_left, chosen, left, log, press, secs, started, when};
use spur_core::ride::{Certainty, Event, LogLine, NumbersOnly, Phase, RiderAction, Trim};
use spur_core::workout::Block;

fn two_blocks() -> Vec<Block> {
    vec![Block::steady(60, 700), Block::steady(60, 900)]
}

fn three_blocks() -> Vec<Block> {
    vec![
        Block::steady(60, 700),
        Block::steady(60, 900),
        Block::steady(60, 700),
    ]
}

#[test]
fn a_two_block_ride_runs_on_its_own_clock_with_no_log() {
    let mut ride = chosen(vec![Block::steady(60, 500), Block::steady(30, 800)]);
    assert_eq!(
        ride.snapshot(T0).phase,
        Phase::NumbersOnly(NumbersOnly::NotStarted)
    );
    press(&mut ride, RiderAction::Start, T0);
    assert_eq!(block_and_left(&ride, at(59_699)), Some((0, 1)));
    assert_eq!(block_and_left(&ride, at(59_700)), Some((1, 30_000)));
    assert_eq!(ride.snapshot(at(59_700)).certainty(), Certainty::Estimated);
    assert_eq!(block_and_left(&ride, at(89_699)), Some((1, 1)));
    let Phase::Finished(finished) = ride.snapshot(at(89_700)).phase else {
        panic!("the last block has ended");
    };
    assert!(finished.celebrating);
}

#[test]
fn a_log_start_that_arrives_late_still_puts_the_clock_early() {
    let mut ride = chosen(two_blocks());
    assert_eq!(
        ride.snapshot(at(secs(1))).phase,
        Phase::NumbersOnly(NumbersOnly::NotStarted)
    );
    log(&mut ride, LogLine::WorkoutStarted, 0, at(2_400));
    assert_eq!(block_and_left(&ride, at(2_400)), Some((0, 57_300)));
    assert_eq!(ride.snapshot(at(2_400)).certainty(), Certainty::Known);
    for since in [2_400_u64, 10_000, 33_333, 59_000] {
        let shown = block_and_left(&ride, at(since)).map(|(_, left)| left);
        let zwift_latest_start = 60_000_u64.saturating_sub(since);
        assert_eq!(
            shown,
            Some(zwift_latest_start.saturating_sub(300)),
            "at {since} ms"
        );
    }
    assert_eq!(block_and_left(&ride, when(60_000)), Some((1, 60_000)));
}

#[test]
fn a_late_start_press_is_estimated_until_trimmed_and_confirmed() {
    let mut ride = chosen(two_blocks());
    press(&mut ride, RiderAction::Start, at(secs(2)));
    assert_eq!(block_and_left(&ride, at(secs(10))), Some((0, 51_700)));
    assert_eq!(
        ride.snapshot(at(secs(10))).certainty(),
        Certainty::Estimated
    );
    press(&mut ride, RiderAction::Trim(Trim::Ahead), at(secs(11)));
    press(&mut ride, RiderAction::Trim(Trim::Ahead), at(11_500));
    assert_eq!(block_and_left(&ride, at(secs(12))), Some((0, 47_700)));
    assert_eq!(
        ride.snapshot(at(secs(12))).certainty(),
        Certainty::Estimated
    );
    press(&mut ride, RiderAction::Trim(Trim::Behind), at(secs(13)));
    assert_eq!(block_and_left(&ride, at(secs(14))), Some((0, 46_700)));
    press(&mut ride, RiderAction::Trim(Trim::Ahead), at(secs(14)));
    press(&mut ride, RiderAction::Confirm, at(secs(15)));
    assert_eq!(ride.snapshot(at(secs(15))).certainty(), Certainty::Known);
    assert_eq!(block_and_left(&ride, when(59_999)), Some((0, 1)));
    assert_eq!(block_and_left(&ride, when(60_000)), Some((1, 60_000)));
}

#[test]
fn a_next_block_press_moves_at_once_and_marks_the_countdown_estimated() {
    let mut ride = started(three_blocks());
    press(&mut ride, RiderAction::NextBlock, at(secs(20)));
    assert_eq!(block_and_left(&ride, at(secs(20))), Some((1, 59_700)));
    assert_eq!(block_and_left(&ride, at(secs(30))), Some((1, 49_700)));
    assert_eq!(
        ride.snapshot(at(secs(30))).certainty(),
        Certainty::Estimated
    );
    press(&mut ride, RiderAction::PreviousBlock, at(secs(40)));
    assert_eq!(block_and_left(&ride, at(secs(40))), Some((0, 59_700)));
}

#[test]
fn a_skip_from_the_log_moves_to_the_next_block_by_its_stamp() {
    let mut ride = started(three_blocks());
    assert_eq!(block_and_left(&ride, at(secs(21))), Some((0, 38_700)));
    log(&mut ride, LogLine::Skip, 20, at(secs(22)));
    assert_eq!(block_and_left(&ride, at(secs(22))), Some((1, 57_700)));
    assert_eq!(ride.snapshot(at(secs(22))).certainty(), Certainty::Known);
}

#[test]
fn a_stray_split_line_in_the_middle_of_a_block_is_ignored() {
    let mut ride = started(two_blocks());
    let untouched = ride.clone();
    log(&mut ride, LogLine::Split { number: 3 }, 30, at(secs(31)));
    log(&mut ride, LogLine::Split { number: 4 }, 56, at(secs(57)));
    for now in [at(secs(31)), at(secs(45)), when(60_000)] {
        assert_eq!(ride.snapshot(now), untouched.snapshot(now));
    }
}

#[test]
fn a_split_within_the_window_of_a_boundary_corrects_the_clock() {
    let mut ride = chosen(two_blocks());
    press(&mut ride, RiderAction::Start, at(secs(1)));
    assert_eq!(block_and_left(&ride, at(61_900)), Some((1, 58_800)));
    log(&mut ride, LogLine::Split { number: 2 }, 60, at(secs(62)));
    assert_eq!(block_and_left(&ride, at(secs(62))), Some((1, 57_700)));
    assert_eq!(ride.snapshot(at(secs(62))).certainty(), Certainty::Known);
}

#[test]
fn a_trainer_target_that_disagrees_marks_the_position_estimated() {
    let mut ride = started(two_blocks());
    ride.apply(Event::TrainerTarget {
        watts: 176,
        at_ms: at(secs(10)),
    });
    assert_eq!(ride.snapshot(at(secs(10))).certainty(), Certainty::Known);
    ride.apply(Event::TrainerTarget {
        watts: 175,
        at_ms: at(59_800),
    });
    assert_eq!(ride.snapshot(at(59_800)).certainty(), Certainty::Known);
    let before = block_and_left(&ride, at(secs(70)));
    ride.apply(Event::TrainerTarget {
        watts: 300,
        at_ms: at(secs(70)),
    });
    assert_eq!(
        ride.snapshot(at(secs(70))).certainty(),
        Certainty::Estimated
    );
    assert_eq!(block_and_left(&ride, at(secs(70))), before);
    assert!(before.is_some());
}

#[test]
fn a_logged_target_that_disagrees_marks_the_position_estimated() {
    let mut ride = started(two_blocks());
    log(
        &mut ride,
        LogLine::TargetSet { watts: 175 },
        10,
        at(secs(12)),
    );
    assert_eq!(ride.snapshot(at(secs(12))).certainty(), Certainty::Known);
    log(
        &mut ride,
        LogLine::TargetSet { watts: 225 },
        20,
        at(secs(22)),
    );
    assert_eq!(
        ride.snapshot(at(secs(22))).certainty(),
        Certainty::Estimated
    );
    press(&mut ride, RiderAction::Confirm, at(secs(23)));
    assert_eq!(ride.snapshot(at(secs(23))).certainty(), Certainty::Known);
}

#[test]
fn a_pause_and_resume_from_the_log_hold_the_clock_without_trailing() {
    let mut ride = started(two_blocks());
    log(&mut ride, LogLine::PauseRequested, 20, at(secs(22)));
    let paused = ride.snapshot(at(secs(30)));
    assert!(matches!(paused.phase, Phase::Paused(_)));
    assert_eq!(left(&paused), Some(38_700));
    log(&mut ride, LogLine::ResumeRequested, 40, at(secs(42)));
    let resumed = ride.snapshot(at(secs(42)));
    assert!(matches!(resumed.phase, Phase::Workout(_)));
    assert_eq!(left(&resumed), Some(38_700_u64.saturating_sub(2_300)));
}
