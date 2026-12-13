use crate::support::{chosen_with, config, log, pedal, started, when};
use spur_core::ride::{Certainty, Config, Event, LogLine, Ride};
use spur_core::workout::Block;
use spur_core::zone::Ftp;

fn ftp(watts: u32) -> Option<Ftp> {
    Ftp::new(watts)
}

fn blocks() -> Vec<Block> {
    vec![
        Block::steady(60, 500),
        Block::steady(300, 700),
        Block::steady(60, 750),
    ]
}

// why: a ride that works the FTP out, started by Zwift's log line the way `started` starts one.
fn learning() -> Ride {
    let config = Config {
        learn_ftp: true,
        ..config()
    };
    let mut ride = chosen_with(config, blocks());
    log(&mut ride, LogLine::WorkoutStarted, 0, when(2_000));
    ride
}

fn target(ride: &mut Ride, watts: u32, elapsed: u64) {
    ride.apply(Event::TrainerTarget {
        watts,
        at_ms: when(elapsed),
    });
}

fn shown(ride: &Ride, elapsed: u64) -> Option<u32> {
    let snapshot = ride.snapshot(when(elapsed));
    let view = snapshot.workout()?;
    view.target.map(|target| target.now_watts)
}

#[test]
fn whole_watt_targets_require_agreement_from_two_distinct_shares() {
    use spur_core::workout::trainerroad_workout;
    let parsed = trainerroad_workout("Coastal", 180_000, "0,45;60,45;60,70;120,70;120,90;180,90");
    assert!(parsed.is_some());
    let Some(workout) = parsed else { return };
    let setup = Config {
        learn_ftp: true,
        stop: None,
        ..config()
    };
    let mut ride = chosen_with(setup, workout.blocks().to_vec());
    log(&mut ride, LogLine::WorkoutStarted, 0, when(1_000));
    target(&mut ride, 86, 6_000);
    target(&mut ride, 86, 8_000);
    assert_eq!(ride.learned_ftp(), None);
    target(&mut ride, 133, 66_000);
    assert_eq!(ride.learned_ftp(), ftp(190));
    assert_eq!(shown(&ride, 67_000), Some(133));
    assert_eq!(shown(&ride, 126_000), Some(171));
    target(&mut ride, 192, 128_000);
    assert_eq!(ride.learned_ftp(), ftp(190));
}

#[test]
fn a_rider_who_set_their_own_ftp_keeps_it_whatever_zwift_sets() {
    let mut ride = started(blocks());
    target(&mut ride, 105, 1_000);
    target(&mut ride, 145, 61_000);
    assert_eq!(ride.learned_ftp(), None);
    assert_eq!(Some(ride.ftp()), ftp(250));
    assert_eq!(shown(&ride, 70_000), Some(175));
}

#[test]
fn the_targets_zwift_sets_teach_the_ftp_and_the_pill_follows() {
    let mut ride = learning();
    assert_eq!(ride.learned_ftp(), None);
    assert_eq!(shown(&ride, 10_000), Some(125));
    target(&mut ride, 105, 1_000);
    assert_eq!(ride.learned_ftp(), ftp(209));
    assert_eq!(shown(&ride, 10_000), Some(105));
    target(&mut ride, 145, 61_000);
    target(&mut ride, 155, 361_000);
    assert_eq!(ride.learned_ftp(), ftp(209));
    assert_eq!(shown(&ride, 70_000), Some(145));
    assert_eq!(ride.snapshot(when(370_000)).certainty(), Certainty::Known);
}

#[test]
fn a_target_set_before_the_start_is_the_first_block_s() {
    let config = Config {
        learn_ftp: true,
        ..config()
    };
    let mut ride = chosen_with(config, blocks());
    target(&mut ride, 105, 0);
    assert_eq!(ride.learned_ftp(), ftp(209));
}

#[test]
fn a_target_just_either_side_of_a_boundary_is_read_as_the_block_it_fits() {
    let mut early = learning();
    target(&mut early, 145, 57_000);
    assert_eq!(early.learned_ftp(), ftp(207));
    let mut late = learning();
    target(&mut late, 105, 1_000);
    target(&mut late, 145, 57_000);
    target(&mut late, 155, 363_000);
    assert_eq!(late.learned_ftp(), ftp(209));
    let mut behind = learning();
    target(&mut behind, 105, 1_000);
    target(&mut behind, 105, 63_000);
    assert_eq!(behind.learned_ftp(), ftp(209));
}

#[test]
fn a_trainer_matched_to_a_power_meter_teaches_the_ftp_by_the_power_held() {
    let mut ride = learning();
    for (watts, elapsed) in [(104, 1_000), (106, 2_000), (110, 3_000)] {
        target(&mut ride, watts, elapsed);
    }
    target(&mut ride, 300, 30_000);
    assert_eq!(ride.snapshot(when(30_000)).certainty(), Certainty::Known);
    assert_eq!(ride.learned_ftp(), None);
    pedal(&mut ride, 60, 70, 400);
    pedal(&mut ride, 80, 200, 146);
    assert_eq!(ride.learned_ftp(), ftp(207));
    assert_eq!(shown(&ride, 210_000), Some(145));
}
