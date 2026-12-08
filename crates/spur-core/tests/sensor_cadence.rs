#![forbid(unsafe_code)]

use spur_core::sensor::{CadenceMeter, CadenceUpdate, CrankData, MAX_RPM};

fn crank(revolutions: u16, event_time: u16) -> CrankData {
    CrankData {
        revolutions,
        event_time,
    }
}

#[test]
fn cadence_comes_from_revolutions_over_event_time() {
    let mut meter = CadenceMeter::new();
    assert_eq!(meter.update(crank(10, 1000)), CadenceUpdate::First);
    assert_eq!(meter.update(crank(11, 2024)), CadenceUpdate::Rpm(60));
    assert_eq!(meter.update(crank(13, 3048)), CadenceUpdate::Rpm(120));
    assert_eq!(
        meter.update(crank(14, 3731)),
        CadenceUpdate::Rpm(90),
        "61440 / 683 rounds to 90"
    );
}

#[test]
fn both_counters_wrap_at_sixteen_bits() {
    let mut meter = CadenceMeter::new();
    assert_eq!(meter.update(crank(u16::MAX, 65_000)), CadenceUpdate::First);
    assert_eq!(
        meter.update(crank(0, 65_000u16.wrapping_add(512))),
        CadenceUpdate::Rpm(120)
    );
    assert_eq!(
        meter.update(crank(1, 488)),
        CadenceUpdate::Rpm(120),
        "time wraps alone"
    );
}

#[test]
fn a_repeated_event_is_no_new_revolution() {
    let mut meter = CadenceMeter::new();
    assert_eq!(meter.update(crank(5, 100)), CadenceUpdate::First);
    assert_eq!(meter.update(crank(5, 100)), CadenceUpdate::NoNewRevolution);
    assert_eq!(meter.update(crank(5, 900)), CadenceUpdate::NoNewRevolution);
    assert_eq!(
        meter.update(crank(6, 1124)),
        CadenceUpdate::Rpm(60),
        "the rate is measured from the last real revolution"
    );
}

#[test]
fn impossible_jumps_are_rejected_and_the_count_restarts_from_them() {
    let mut meter = CadenceMeter::new();
    assert_eq!(meter.update(crank(0, 0)), CadenceUpdate::First);
    assert_eq!(
        meter.update(crank(10, 1024)),
        CadenceUpdate::Rejected,
        "600 rpm"
    );
    assert_eq!(meter.update(crank(11, 2048)), CadenceUpdate::Rpm(60));
    assert_eq!(
        meter.update(crank(12, 2048)),
        CadenceUpdate::Rejected,
        "no time passed"
    );
    assert_eq!(meter.update(crank(13, 3072)), CadenceUpdate::Rpm(60));
}

#[test]
fn the_ceiling_is_inclusive() {
    let mut meter = CadenceMeter::new();
    assert_eq!(meter.update(crank(0, 0)), CadenceUpdate::First);
    assert_eq!(meter.update(crank(1, 246)), CadenceUpdate::Rpm(MAX_RPM));
    assert_eq!(
        meter.update(crank(2, 491)),
        CadenceUpdate::Rejected,
        "251 rpm"
    );
}

#[test]
fn reset_forgets_the_last_event() {
    let mut meter = CadenceMeter::new();
    assert_eq!(meter.update(crank(0, 0)), CadenceUpdate::First);
    meter.reset();
    assert_eq!(meter.update(crank(1, 1024)), CadenceUpdate::First);
}
