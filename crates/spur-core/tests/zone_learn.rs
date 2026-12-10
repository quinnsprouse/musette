#![forbid(unsafe_code)]

use spur_core::zone::{Ftp, FtpLearner, MIN_BLOCK_READINGS, NUDGED_AFTER};

fn ftp(watts: u32) -> Ftp {
    Ftp::new(watts).unwrap_or_default()
}

// why: the targets Zwift 1.126 set for one rider, with the share of FTP each block asked for.
const SEEN: [(u32, u32); 5] = [(85, 400), (105, 500), (125, 600), (145, 700), (155, 750)];

fn taught(held: Ftp) -> FtpLearner {
    let mut learner = FtpLearner::default();
    for (watts, permille) in SEEN {
        learner.add_target(watts, permille, held);
    }
    learner
}

fn nudged() -> FtpLearner {
    let mut learner = FtpLearner::default();
    for watts in [86, 87, 88].into_iter().take(NUDGED_AFTER as usize) {
        learner.add_target(watts, 400, ftp(200));
    }
    learner
}

#[test]
fn a_target_is_the_nearest_step_of_five_watts() {
    for watts in 207..=209 {
        let found: Vec<u32> = SEEN
            .iter()
            .map(|&(_, permille)| ftp(watts).target_at(permille))
            .collect();
        let seen: Vec<u32> = SEEN.iter().map(|&(target, _)| target).collect();
        assert_eq!(found, seen, "FTP {watts}");
    }
    assert_eq!(ftp(206).target_at(400), 80);
    assert_eq!(ftp(210).target_at(750), 160);
    assert_eq!(ftp(200).target_at(1_000), 200);
    assert_eq!(ftp(215).target_at(500), 110);
}

#[test]
fn targets_that_step_by_five_find_the_ftp_they_share() {
    assert_eq!(FtpLearner::default().best(), None);
    assert_eq!(taught(ftp(200)).best(), Some(ftp(208)));
    assert!(!taught(ftp(200)).is_adjusted());
}

#[test]
fn the_ftp_in_use_is_kept_wherever_the_targets_allow_it() {
    assert_eq!(taught(ftp(207)).best(), Some(ftp(207)));
    assert_eq!(taught(ftp(209)).best(), Some(ftp(209)));
    assert_eq!(taught(ftp(210)).best(), Some(ftp(208)));
}

#[test]
fn one_target_narrows_the_ftp_only_as_far_as_its_step_allows() {
    let mut learner = FtpLearner::default();
    learner.add_target(105, 500, ftp(200));
    assert_eq!(learner.best(), Some(ftp(209)));
    learner.add_target(105, 500, ftp(212));
    assert_eq!(learner.best(), Some(ftp(212)));
}

#[test]
fn a_target_far_from_a_trusted_answer_is_another_block_and_changes_nothing() {
    let mut learner = taught(ftp(200));
    learner.add_target(225, 750, ftp(208));
    learner.add_target(225, 750, ftp(208));
    learner.add_target(225, 750, ftp(208));
    learner.add_target(225, 750, ftp(208));
    learner.add_target(225, 750, ftp(208));
    learner.add_target(225, 750, ftp(208));
    assert_eq!(learner.best(), Some(ftp(208)));
}

#[test]
fn a_target_for_a_small_share_of_ftp_says_nothing() {
    let mut learner = FtpLearner::default();
    learner.add_target(40, 200, ftp(200));
    assert_eq!(learner.best(), None);
}

#[test]
fn one_odd_target_is_not_a_nudged_trainer() {
    let mut learner = taught(ftp(200));
    learner.add_target(147, 700, ftp(208));
    assert!(!learner.is_adjusted());
    assert_eq!(learner.best(), Some(ftp(208)));
    learner.add_reading(300, 700, ftp(208));
    assert_eq!(learner.best(), Some(ftp(208)));
}

fn hold(learner: &mut FtpLearner, watts: &[u32], permille: u32, seconds: usize) {
    for watts in watts.iter().cycle().take(seconds) {
        learner.add_reading(*watts, permille, ftp(200));
    }
}

#[test]
fn nudged_targets_are_set_aside_and_the_power_held_says_the_ftp() {
    let mut learner = nudged();
    assert!(learner.is_adjusted());
    assert_eq!(learner.best(), None);
    learner.add_target(300, 500, ftp(200));
    assert_eq!(learner.best(), None);
    hold(
        &mut learner,
        &[146],
        700,
        MIN_BLOCK_READINGS.saturating_sub(1),
    );
    assert_eq!(learner.best(), None);
    hold(&mut learner, &[146], 700, 1);
    assert_eq!(learner.best(), Some(ftp(207)));
}

#[test]
fn each_block_held_is_read_as_the_target_it_had_so_blocks_narrow_the_ftp_as_targets_do() {
    let mut learner = nudged();
    hold(&mut learner, &[103, 104, 105, 106, 107], 500, 120);
    assert_eq!(learner.best(), Some(ftp(209)));
    hold(&mut learner, &[123, 127, 125, 124, 126], 600, 120);
    hold(&mut learner, &[147, 143, 145, 146, 144], 700, 120);
    hold(&mut learner, &[155, 153, 157, 154, 156], 750, 120);
    assert_eq!(learner.best(), Some(ftp(207)));
}

#[test]
fn a_short_block_and_a_ramp_say_nothing() {
    let mut learner = nudged();
    hold(
        &mut learner,
        &[250],
        700,
        MIN_BLOCK_READINGS.saturating_sub(1),
    );
    for share in 400..600 {
        learner.add_reading(250, share, ftp(200));
    }
    assert_eq!(learner.best(), None);
}

#[test]
fn what_the_targets_said_stands_when_the_blocks_held_agree() {
    let mut learner = taught(ftp(200));
    learner.add_target(146, 700, ftp(208));
    learner.add_target(147, 700, ftp(208));
    assert!(learner.is_adjusted());
    assert_eq!(learner.best(), Some(ftp(208)));
    hold(&mut learner, &[147, 146, 144], 700, 90);
    hold(&mut learner, &[154, 156, 155], 750, 90);
    assert_eq!(learner.best(), Some(ftp(208)));
    hold(&mut learner, &[160], 600, 90);
    assert_eq!(learner.best(), Some(ftp(208)));
}

#[test]
fn a_sprint_and_a_coast_do_not_pull_the_middle_reading() {
    let mut learner = nudged();
    hold(&mut learner, &[146], 700, MIN_BLOCK_READINGS);
    hold(&mut learner, &[0, 0, 0, 600, 700, 800, 900], 700, 7);
    assert_eq!(learner.best(), Some(ftp(207)));
}
