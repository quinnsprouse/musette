#![forbid(unsafe_code)]

use spur_core::zone::{
    BpmRange, Effort, Ftp, HrScheme, HrZone, HrZoneError, HrZones, MAX_FTP, MIN_FTP, PowerZone,
    WattRange,
};

fn ftp(watts: u32) -> Ftp {
    Ftp::new(watts).unwrap_or_default()
}

fn zones_holding(power: u32, ftp: Ftp) -> Vec<PowerZone> {
    PowerZone::ALL
        .into_iter()
        .filter(|zone| zone.watts(ftp).contains(power))
        .collect()
}

fn assert_partition(watts: u32) {
    let ftp = ftp(watts);
    for power in 0..=2_000 {
        let expected = vec![PowerZone::for_watts(power, ftp)];
        assert_eq!(
            zones_holding(power, ftp),
            expected,
            "{power} W at FTP {watts}"
        );
    }
}

#[test]
fn every_whole_watt_falls_in_exactly_one_power_range() {
    for watts in [MIN_FTP, 99, 100, 175, 245, 250, 333, 417, MAX_FTP] {
        assert_partition(watts);
    }
}

#[test]
fn power_zones_round_to_a_whole_percent_half_up() {
    let ftp = ftp(245);
    assert_eq!(ftp.percent_of(135), 55);
    assert_eq!(PowerZone::for_watts(135, ftp), PowerZone::Recovery);
    assert_eq!(ftp.percent_of(136), 56);
    assert_eq!(PowerZone::for_watts(136, ftp), PowerZone::Endurance);
    assert_eq!(
        PowerZone::Recovery.watts(ftp),
        WattRange {
            low: 0,
            high: Some(135)
        }
    );
    assert_eq!(
        PowerZone::Endurance.watts(ftp),
        WattRange {
            low: 136,
            high: Some(184)
        }
    );
    assert_eq!(
        PowerZone::Anaerobic.watts(ftp),
        WattRange {
            low: 296,
            high: None
        }
    );
}

#[test]
fn each_zone_ends_on_its_whole_percent() {
    let edges = [
        (55, PowerZone::Recovery),
        (56, PowerZone::Endurance),
        (75, PowerZone::Endurance),
        (87, PowerZone::Tempo),
        (88, PowerZone::SweetSpot),
        (94, PowerZone::SweetSpot),
        (105, PowerZone::Threshold),
        (106, PowerZone::Vo2Max),
    ];
    for (percent, zone) in edges {
        assert_eq!(PowerZone::for_percent(percent), zone, "{percent}%");
    }
    assert_eq!(PowerZone::for_percent(120), PowerZone::Vo2Max);
    assert_eq!(PowerZone::for_percent(121), PowerZone::Anaerobic);
    assert_eq!(PowerZone::for_permille(874), PowerZone::Tempo);
    assert_eq!(PowerZone::for_permille(875), PowerZone::SweetSpot);
}

#[test]
fn ftp_is_bounded_and_turns_shares_into_whole_watts() {
    assert_eq!(Ftp::new(MIN_FTP.saturating_sub(1)), None);
    assert_eq!(Ftp::new(MAX_FTP.saturating_add(1)), None);
    assert_eq!(ftp(250).watts_at(700), 175);
    assert_eq!(ftp(245).watts_at(570), 140);
    assert_eq!(ftp(245).watts_at(1_000), 245);
}

#[test]
fn heart_rate_zones_from_max_match_the_settings_board() {
    let zones = HrZones::from_max(188).unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(zones.floors(), [113, 132, 150, 169]);
    assert_eq!(zones.zone(112), HrZone::Z1);
    assert_eq!(zones.zone(113), HrZone::Z2);
    assert_eq!(zones.zone(149), HrZone::Z3);
    assert_eq!(zones.zone(169), HrZone::Z5);
    assert_eq!(
        zones.range(HrZone::Z1),
        BpmRange {
            low: 0,
            high: Some(112)
        }
    );
    assert_eq!(
        zones.range(HrZone::Z3),
        BpmRange {
            low: 132,
            high: Some(149)
        }
    );
    assert_eq!(
        zones.range(HrZone::Z5),
        BpmRange {
            low: 169,
            high: None
        }
    );
    assert_eq!(HrScheme::MaxHeartRate(188).zones(), Ok(zones));
}

#[test]
fn heart_rate_zones_from_threshold_and_custom_floors() {
    let zones = HrZones::from_threshold(170).unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(zones.floors(), [145, 153, 162, 170]);
    let custom = HrZones::custom([115, 134, 152, 168]).unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(custom.zone(114), HrZone::Z1);
    assert_eq!(custom.floor(HrZone::Z4), 152);
    assert_eq!(
        HrZones::custom([115, 134, 134, 168]),
        Err(HrZoneError::NotRising)
    );
    assert_eq!(
        HrZones::custom([140, 134, 150, 168]),
        Err(HrZoneError::NotRising)
    );
    assert_eq!(
        HrZones::custom([0, 134, 150, 168]),
        Err(HrZoneError::OutOfRange)
    );
    assert_eq!(HrZones::from_max(20), Err(HrZoneError::OutOfRange));
    assert_eq!(HrScheme::Custom([115, 134, 152, 168]).zones(), Ok(custom));
}

#[test]
fn zones_and_efforts_carry_their_names() {
    let names: Vec<&str> = PowerZone::ALL.into_iter().map(PowerZone::name).collect();
    assert_eq!(
        names,
        [
            "Recovery",
            "Endurance",
            "Tempo",
            "Sweet spot",
            "Threshold",
            "VO2 max",
            "Anaerobic"
        ]
    );
    let hr: Vec<&str> = HrZone::ALL.into_iter().map(HrZone::name).collect();
    assert_eq!(hr, ["Easy", "Steady", "Brisk", "Hard", "All out"]);
    assert_eq!(HrZone::Z3.label(), "Z3");
    assert_eq!(Effort::WarmUp.name(), "Warm-up");
    assert_eq!(Effort::CoolDown.name(), "Cool-down");
    assert_eq!(Effort::Zone(PowerZone::SweetSpot).name(), "Sweet spot");
}
