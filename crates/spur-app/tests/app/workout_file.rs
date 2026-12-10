mod blocks;
mod numbers;
mod refusals;

use spur::app::ride::workout_file::{WorkoutFile, WorkoutIds, decode};
use spur_core::workout::{Block, BlockKind, Plan};
use std::sync::Arc;

// why: written for these tests in the shape Zwift saves, so no workout of Zwift's is copied here.
const SAMPLE: &str = include_str!("workout_file/threshold-visits.zwo");

pub fn wrap(blocks: &str) -> String {
    format!(
        "<workout_file><name>Test</name><sportType>bike</sportType><workout>{blocks}</workout></workout_file>"
    )
}

pub fn blocks_of(text: &str) -> Vec<Block> {
    decode(text)
        .ok()
        .and_then(|file| file.plan.workout().map(|workout| workout.blocks().to_vec()))
        .unwrap_or_default()
}

fn sample() -> Option<WorkoutFile> {
    decode(SAMPLE).ok()
}

#[test]
fn the_sample_decodes_to_the_blocks_in_the_file() {
    let warm_ups = [
        (75, 500),
        (75, 570),
        (75, 630),
        (75, 700),
        (300, 750),
        (90, 550),
    ];
    let steady = [
        (60, 900),
        (180, 1_000),
        (60, 900),
        (120, 600),
        (60, 900),
        (180, 1_000),
        (60, 900),
        (120, 600),
        (60, 900),
        (180, 1_000),
        (60, 900),
        (120, 600),
        (120, 950),
        (120, 1_000),
        (60, 1_050),
        (120, 950),
        (120, 600),
        (120, 1_000),
        (60, 1_050),
        (120, 1_000),
        (60, 650),
        (60, 600),
        (60, 550),
        (60, 500),
    ];
    let expected: Vec<Block> = warm_ups
        .iter()
        .map(|&(seconds, power)| Block::warm_up(seconds, power, power))
        .chain(
            steady
                .iter()
                .map(|&(seconds, power)| Block::steady(seconds, power)),
        )
        .collect();
    assert_eq!(blocks_of(SAMPLE), expected);
    let workout = sample().and_then(|file| file.plan.workout().cloned());
    assert_eq!(workout.as_ref().map(|workout| workout.len()), Some(30));
    assert_eq!(workout.map(|workout| workout.total_ms()), Some(3_030_000));
}

#[test]
fn the_sample_warm_ups_are_flat() {
    let first = blocks_of(SAMPLE).first().copied();
    assert_eq!(first.map(|block| block.kind), Some(BlockKind::WarmUp));
    assert_eq!(
        first.and_then(|block| block.target_permille_at(74_000)),
        Some(500)
    );
}

#[test]
fn the_sample_carries_its_name_author_description_and_ids() {
    let file = sample();
    assert_eq!(
        file.as_ref().map(|file| file.name.as_ref()),
        Some("Threshold Visits")
    );
    assert_eq!(
        file.as_ref().and_then(|file| file.author.as_deref()),
        Some("Musette")
    );
    assert!(
        file.as_ref()
            .and_then(|file| file.description.as_deref())
            .is_some_and(|text| text.ends_with("It's a stepped warm-up, three visits to threshold, two short trips above it, and an easy finish."))
    );
    assert_eq!(
        file.as_ref().map(|file| file.ids.clone()),
        Some(WorkoutIds {
            legacy_id_hash: Some(Arc::from("204815162")),
            unique_id: Some(Arc::from("0c6f3c1e-7a52-4d0b-9e1a-3b5d2f8a4c10")),
            override_hash: None,
        })
    );
    assert_eq!(file.and_then(|file| file.ftp_override), None);
}

#[test]
fn an_override_hash_and_ftp_override_are_carried_as_written() {
    let text = "<workout_file><name>X</name><overrideHash> 42 </overrideHash>\
        <ftpOverride>250</ftpOverride><workout><SteadyState Duration=\"60\" Power=\"0.5\"/></workout></workout_file>";
    let file = decode(text).ok();
    assert_eq!(
        file.as_ref()
            .and_then(|file| file.ids.override_hash.as_deref()),
        Some("42")
    );
    assert_eq!(
        file.and_then(|file| file.ftp_override).as_deref(),
        Some("250")
    );
}

#[test]
fn a_missing_name_is_empty_and_a_missing_sport_is_cycling() {
    let text = "<workout_file><workout><FreeRide Duration=\"60\"/></workout></workout_file>";
    let file = decode(text).ok();
    assert_eq!(file.as_ref().map(|file| file.name.as_ref()), Some(""));
    assert!(matches!(file.map(|file| file.plan), Some(Plan::Timed(_))));
}

// why: the workouts packed with Zwift 1.126 call some cycling workouts "ride" and put a running pace on cycling blocks; neither changes the block.
#[test]
fn zwifts_own_spelling_of_a_cycling_workout_is_read() {
    let text = "<workout_file><name>Own</name><sportType>ride</sportType><workout>\
        <SteadyState Duration=\"60\" Power=\"0.5\" pace=\"0\"/>\
        <Warmup Duration=\"90\" PowerLow=\"0.4\" PowerHigh=\"0.7\" pace=\"2\"/>\
        </workout></workout_file>";
    let plain = text
        .replace("ride", "bike")
        .replace(" pace=\"0\"", "")
        .replace(" pace=\"2\"", "");
    assert_eq!(blocks_of(text).len(), 2);
    assert_eq!(blocks_of(text), blocks_of(&plain));
}
