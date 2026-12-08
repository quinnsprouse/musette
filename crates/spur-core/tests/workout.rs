#![forbid(unsafe_code)]

use spur_core::workout::{
    Block, BlockKind, MAX_BLOCKS, MAX_WORKOUT_NAME_CHARS, NumbersOnlyReason, PROFILE_FULL_HEIGHT,
    Plan, SetPlace, Workout, WorkoutError,
};
use spur_core::zone::{Effort, Ftp, PowerZone};
use std::sync::Arc;

fn ftp(watts: u32) -> Ftp {
    Ftp::new(watts).unwrap_or_default()
}

fn workout(blocks: Vec<Block>) -> Result<Workout, WorkoutError> {
    Workout::new("Made up", blocks)
}

// why: the opening of the real sample file, as the decoder would hand it over: flat warm-ups, then steady blocks.
fn sample_opening() -> Result<Workout, WorkoutError> {
    workout(vec![
        Block::warm_up(75, 500, 500),
        Block::warm_up(75, 570, 570),
        Block::warm_up(300, 750, 750),
        Block::steady(60, 900),
        Block::steady(180, 1_000),
        Block::steady(60, 900).in_set(1, 3),
    ])
}

#[test]
fn a_workout_knows_its_length_and_where_each_moment_falls() {
    let Ok(workout) = sample_opening() else {
        panic!("the sample opening is a valid workout");
    };
    assert_eq!(workout.len(), 6);
    assert_eq!(workout.total_ms(), 750_000);
    assert_eq!(workout.start_ms(3), Some(450_000));
    let located = workout.locate(450_000).unwrap_or_else(|| panic!("inside"));
    assert_eq!(located.index, 3);
    assert_eq!(located.start_ms, 450_000);
    assert_eq!(
        workout.locate(449_999).map(|located| located.index),
        Some(2)
    );
    assert_eq!(workout.locate(750_000), None);
    assert_eq!(
        workout.block(5).and_then(|block| block.set),
        Some(SetPlace { index: 1, count: 3 })
    );
}

#[test]
fn warm_ups_keep_their_own_effort_and_steady_blocks_take_their_zone() {
    let Ok(workout) = sample_opening() else {
        panic!("the sample opening is a valid workout");
    };
    let effort = |index: usize| workout.block(index).and_then(|block| block.effort_at(0));
    assert_eq!(effort(0), Some(Effort::WarmUp));
    assert_eq!(effort(3), Some(Effort::Zone(PowerZone::SweetSpot)));
    assert_eq!(effort(4), Some(Effort::Zone(PowerZone::Threshold)));
    let flat = workout
        .block(0)
        .copied()
        .unwrap_or_else(|| Block::free_ride(1));
    assert_eq!(flat.target_watts_at(0, ftp(250)), Some(125));
    assert_eq!(flat.target_watts_at(74_999, ftp(250)), Some(125));
    assert!(flat.is_long());
    assert!(!Block::steady(44, 700).is_long());
    assert!(Block::steady(45, 700).is_long());
}

#[test]
fn a_ramp_moves_second_by_second_and_changes_effort_as_it_climbs() {
    let ramp = Block::ramp(60, 500, 1_100).with_cadence(95);
    let ftp = ftp(250);
    assert_eq!(ramp.target_permille_at(0), Some(500));
    assert_eq!(ramp.target_permille_at(5_999), Some(550));
    assert_eq!(ramp.target_permille_at(6_000), Some(561));
    assert_eq!(ramp.target_permille_at(59_000), Some(1_100));
    assert_eq!(ramp.start_watts(ftp), Some(125));
    assert_eq!(ramp.end_watts(ftp), Some(275));
    assert_eq!(
        ramp.effort_at(5_999),
        Some(Effort::Zone(PowerZone::Recovery))
    );
    assert_eq!(
        ramp.effort_at(6_000),
        Some(Effort::Zone(PowerZone::Endurance))
    );
    assert_eq!(
        ramp.effort_at(59_999),
        Some(Effort::Zone(PowerZone::Vo2Max))
    );
    assert_eq!(ramp.peak_effort(), Some(Effort::Zone(PowerZone::Vo2Max)));
    assert_eq!(ramp.cadence_rpm, Some(95));
}

#[test]
fn cool_downs_keep_their_effort_and_free_rides_have_no_target() {
    let ftp = ftp(250);
    let cool = Block::cool_down(60, 700, 400);
    assert_eq!(cool.effort_at(0), Some(Effort::CoolDown));
    assert_eq!(cool.target_permille_at(59_000), Some(400));
    let free = Block::free_ride(120);
    assert_eq!(free.kind, BlockKind::FreeRide);
    assert_eq!(free.target_watts_at(0, ftp), None);
    assert_eq!(free.effort_at(0), None);
}

#[test]
fn the_profile_has_one_bar_per_block_scaled_to_the_highest_target() {
    let made = workout(vec![
        Block::warm_up(60, 500, 500),
        Block::ramp(60, 600, 1_200),
        Block::free_ride(30),
    ]);
    let Ok(workout) = made else {
        panic!("{made:?}");
    };
    let profile = workout.profile();
    assert_eq!(profile.len(), 3);
    assert_eq!(profile[0].start_height, 416);
    assert_eq!(profile[1].start_height, 500);
    assert_eq!(profile[1].end_height, PROFILE_FULL_HEIGHT);
    assert_eq!(profile[1].effort, Some(Effort::Zone(PowerZone::Vo2Max)));
    assert_eq!(profile[2].end_height, 0);
    assert_eq!(profile[2].effort, None);
    assert_eq!(profile[2].seconds, 30);
}

#[test]
fn bad_workouts_are_refused_with_a_reason() {
    assert_eq!(
        Workout::new("Empty", Vec::new()),
        Err(WorkoutError::NoBlocks)
    );
    let many = vec![Block::steady(30, 500); MAX_BLOCKS.saturating_add(1)];
    assert_eq!(Workout::new("Many", many), Err(WorkoutError::TooManyBlocks));
    let long_name = "x".repeat(MAX_WORKOUT_NAME_CHARS.saturating_add(1));
    let one = vec![Block::steady(30, 500)];
    assert_eq!(
        Workout::new(&long_name, one.clone()),
        Err(WorkoutError::NameTooLong)
    );
    let zero = vec![Block::steady(30, 500), Block::steady(0, 500)];
    assert_eq!(Workout::new("Zero", zero), Err(WorkoutError::EmptyBlock(1)));
    let set = vec![Block::steady(30, 500).in_set(4, 3)];
    assert_eq!(Workout::new("Set", set), Err(WorkoutError::BadSetPlace(0)));
    let hot = vec![Block::steady(30, 9_000)];
    assert_eq!(
        Workout::new("Hot", hot),
        Err(WorkoutError::TargetTooHigh(0))
    );
    assert!(Workout::new("One", one).is_ok());
}

#[test]
fn a_plan_is_a_timed_workout_numbers_only_or_nothing() {
    let Ok(opening) = sample_opening() else {
        panic!("the sample opening is a valid workout");
    };
    let timed = Plan::Timed(Arc::new(opening));
    assert_eq!(timed.workout().map(|workout| workout.len()), Some(6));
    let route = Plan::NumbersOnly {
        name: Arc::from("Route ride"),
        reason: NumbersOnlyReason::RouteBased,
    };
    assert_eq!(route.workout(), None);
    assert_eq!(Plan::default(), Plan::None);
}
