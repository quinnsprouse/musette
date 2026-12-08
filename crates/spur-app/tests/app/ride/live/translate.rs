use spur::app::ride::{Offer, Untranslated, translate};
use spur_core::sensor::{CrankData, DecodeError};

// why: real-shaped packets, laid out as the Bluetooth SIG specifications give them, little-endian.
pub const POWER_250_CRANK: [u8; 8] = [0x20, 0x00, 0xFA, 0x00, 0x0A, 0x00, 0x00, 0x04];
pub const POWER_250_NEXT_CRANK: [u8; 8] = [0x20, 0x00, 0xFA, 0x00, 0x0B, 0x00, 0xAB, 0x06];
pub const POWER_180: [u8; 4] = [0x00, 0x00, 0xB4, 0x00];
// why: flags 0x0244: speed present (bit 0 clear), cadence, power and heart rate.
pub const BIKE_230_90RPM_140BPM: [u8; 9] = [0x44, 0x02, 0x10, 0x0E, 0xB4, 0x00, 0xE6, 0x00, 0x8C];
pub const HEART_140: [u8; 2] = [0x00, 0x8C];
pub const HEART_141_WIDE: [u8; 3] = [0x01, 0x8D, 0x00];
pub const CSC_CRANK: [u8; 5] = [0x02, 0x0A, 0x00, 0x00, 0x04];
pub const TARGET_200: [u8; 3] = [0x08, 0xC8, 0x00];

#[test]
fn cycling_power_gives_watts_and_its_crank_data() {
    assert_eq!(
        translate(0x2A63, &POWER_250_CRANK),
        Ok(vec![
            Offer::Power(250),
            Offer::Crank(CrankData {
                revolutions: 10,
                event_time: 1024
            })
        ])
    );
    assert_eq!(translate(0x2A63, &POWER_180), Ok(vec![Offer::Power(180)]));
}

#[test]
fn negative_watts_read_as_no_power() {
    assert_eq!(
        translate(0x2A63, &[0x00, 0x00, 0xF6, 0xFF]),
        Ok(vec![Offer::Power(0)])
    );
}

#[test]
fn indoor_bike_data_gives_power_cadence_and_heart_rate() {
    assert_eq!(
        translate(0x2AD2, &BIKE_230_90RPM_140BPM),
        Ok(vec![
            Offer::Power(230),
            Offer::Cadence(90),
            Offer::HeartRate(140)
        ])
    );
    // why: power only, with the "more data" bit set so no speed comes first.
    assert_eq!(
        translate(0x2AD2, &[0x41, 0x00, 0x64, 0x00]),
        Ok(vec![Offer::Power(100)])
    );
}

#[test]
fn heart_rate_reads_both_widths_and_drops_a_zero() {
    assert_eq!(
        translate(0x2A37, &HEART_140),
        Ok(vec![Offer::HeartRate(140)])
    );
    assert_eq!(
        translate(0x2A37, &HEART_141_WIDE),
        Ok(vec![Offer::HeartRate(141)])
    );
    assert_eq!(translate(0x2A37, &[0x00, 0x00]), Ok(vec![]));
}

#[test]
fn speed_and_cadence_gives_its_crank_data() {
    assert_eq!(
        translate(0x2A5B, &CSC_CRANK),
        Ok(vec![Offer::Crank(CrankData {
            revolutions: 10,
            event_time: 1024
        })])
    );
    assert_eq!(translate(0x2A5B, &[0x00]), Ok(vec![]));
}

#[test]
fn only_a_target_change_in_machine_status_is_used() {
    assert_eq!(translate(0x2ADA, &TARGET_200), Ok(vec![Offer::Target(200)]));
    assert_eq!(translate(0x2ADA, &[0x04]), Ok(vec![]));
}

#[test]
fn a_malformed_packet_is_an_error_and_an_unknown_one_says_so() {
    assert_eq!(
        translate(0x2A63, &[]),
        Err(Untranslated::Malformed(DecodeError::Empty))
    );
    assert!(matches!(
        translate(0x2A63, &[0x20, 0x00, 0xFA]),
        Err(Untranslated::Malformed(DecodeError::Short { .. }))
    ));
    assert!(matches!(
        translate(0x2ADA, &[0x08, 0xC8]),
        Err(Untranslated::Malformed(_))
    ));
    assert_eq!(
        translate(0x2A19, &[0x64]),
        Err(Untranslated::Unknown(0x2A19))
    );
}
