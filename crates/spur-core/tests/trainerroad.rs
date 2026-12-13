#![forbid(unsafe_code)]

use spur_core::workout::{Block, BlockKind, MAX_BLOCKS, trainerroad_workout};
use spur_core::zone::Ftp;

#[test]
fn vertical_edges_have_no_duration_and_partner_watts_keep_their_precision() {
    let parsed = trainerroad_workout(
        "Coastal +2",
        600_000,
        "0,45;90,45;90,90;360,90;360,40;600,40",
    );
    assert!(parsed.is_some());
    let Some(workout) = parsed else { return };
    let ftp = Ftp::new(190).unwrap_or_default();
    assert_eq!(workout.len(), 3);
    assert_eq!(workout.total_ms(), 600_000);
    for (ms, index, watts) in [
        (0, 0, 86),
        (89_999, 0, 86),
        (90_000, 1, 171),
        (360_000, 2, 76),
    ] {
        let at = workout.locate(ms);
        assert_eq!(at.map(|p| p.index), Some(index));
        assert_eq!(at.and_then(|p| p.block.start_watts(ftp)), Some(watts));
    }
    assert!(workout.locate(600_000).is_none());
    assert_eq!(Block::steady(60, 450).start_watts(ftp), Some(85));
}

#[test]
fn fractional_endpoints_are_rounded_once_and_ramps_reach_the_end_target() {
    let parsed = trainerroad_workout("Summit", 180_000, "0,55;60.8,90;60.8,95;120.6,95;180,40");
    assert!(parsed.is_some());
    let Some(workout) = parsed else { return };
    assert_eq!(workout.len(), 3);
    assert_eq!(workout.block(0).map(|b| b.kind), Some(BlockKind::Ramp));
    assert_eq!(workout.start_ms(1), Some(61_000));
    assert_eq!(workout.start_ms(2), Some(121_000));
    assert_eq!(
        workout.block(2).and_then(|b| b.target_permille_at(58_999)),
        Some(400)
    );
    assert_eq!(workout.total_ms(), 180_000);
}

#[test]
fn no_partial_plan_for_bad_data_or_unsupported_power() {
    for points in [
        "",
        "0,75",
        "3,70;60,80",
        "0,70;55,70",
        "0,70;60,70;60,80",
        "0,50;30,60;29,70;60,80",
        "0,50;0.2,70;60,80",
        "0,50;15,40;15,60;15,70;60,80",
        "0,-1;60,55",
        "0,50;60,0",
        "0,401;60,50",
        "0,100;60,NaN",
        "0,55;60.1,55",
        "0,55;60,55;",
        "0,55;15.x,75;60,75",
        "0,55;99999999999999,75",
    ] {
        assert!(
            trainerroad_workout("Coastal", 60_000, points).is_none(),
            "{points}"
        );
    }
    let many = (0..=MAX_BLOCKS.saturating_add(1))
        .map(|i| format!("{i},55"))
        .collect::<Vec<_>>()
        .join(";");
    assert!(trainerroad_workout("Coastal", 401_000, &many).is_none());
    assert!(trainerroad_workout("", 60_000, "0,60;60,60").is_none());
}
