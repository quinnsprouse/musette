use super::translate::{
    BIKE_230_90RPM_140BPM, CSC_CRANK, HEART_140, POWER_180, POWER_250_CRANK, POWER_250_NEXT_CRANK,
    TARGET_200,
};
use spur::app::ride::{Feeds, MAX_DEVICE_ROWS, Source};
use spur_core::ride::{Event, Sensor};
use spur_platform::sensors::{Device, Found, Reading};

const TRAINER: &str = "trainer";
const STRAP: &str = "strap";
const METER: &str = "meter";

fn reading(device: &str, characteristic: u16, bytes: &[u8], at_ms: u64) -> Reading {
    Reading {
        device: device.to_owned(),
        characteristic,
        bytes: bytes.to_vec(),
        at_ms,
    }
}

fn power(value: u32, at_ms: u64) -> Event {
    Event::Reading {
        sensor: Sensor::Power,
        value,
        at_ms,
    }
}

fn source(device: &str, characteristic: u16) -> Option<Source> {
    Some(Source {
        device: device.to_owned(),
        characteristic,
    })
}

#[test]
fn a_reading_keeps_its_own_time() {
    let mut feeds = Feeds::default();
    let events = feeds.reading(&reading(TRAINER, 0x2AD2, &BIKE_230_90RPM_140BPM, 7));
    assert_eq!(
        events,
        vec![
            power(230, 7),
            Event::Reading {
                sensor: Sensor::Cadence,
                value: 90,
                at_ms: 7
            },
            Event::Reading {
                sensor: Sensor::HeartRate,
                value: 140,
                at_ms: 7
            },
        ]
    );
}

// why: a trainer sends power on both; the first one heard holds it until the dedicated one on the same device arrives, which then keeps it.
#[test]
fn on_one_trainer_cycling_power_takes_power_from_indoor_bike_data() {
    let mut feeds = Feeds::default();
    assert_eq!(
        feeds
            .reading(&reading(TRAINER, 0x2AD2, &BIKE_230_90RPM_140BPM, 1))
            .first(),
        Some(&power(230, 1))
    );
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &POWER_180, 2)),
        vec![power(180, 2)]
    );
    assert_eq!(
        feeds.source(Sensor::Power).cloned(),
        source(TRAINER, 0x2A63)
    );
    let bike = feeds.reading(&reading(TRAINER, 0x2AD2, &BIKE_230_90RPM_140BPM, 3));
    assert!(!bike.contains(&power(230, 3)), "{bike:?}");
}

#[test]
fn of_two_power_sources_on_two_devices_the_first_is_kept() {
    let mut feeds = Feeds::default();
    assert_eq!(
        feeds.reading(&reading(METER, 0x2A63, &POWER_180, 1)),
        vec![power(180, 1)]
    );
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &POWER_180, 2)),
        vec![]
    );
    assert_eq!(feeds.source(Sensor::Power).cloned(), source(METER, 0x2A63));
}

#[test]
fn when_the_chosen_source_disconnects_its_numbers_drop_and_another_takes_over() {
    let mut feeds = Feeds::default();
    assert!(
        !feeds
            .reading(&reading(METER, 0x2A63, &POWER_180, 1))
            .is_empty()
    );
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &POWER_180, 2)),
        vec![]
    );
    assert_eq!(
        feeds.disconnected(METER, 3),
        vec![Event::SensorDropped {
            sensor: Sensor::Power,
            at_ms: 3
        }]
    );
    assert_eq!(feeds.source(Sensor::Power), None);
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &POWER_180, 4)),
        vec![power(180, 4)]
    );
}

#[test]
fn a_strap_dropping_blanks_heart_rate_while_the_trainer_keeps_power() {
    let mut feeds = Feeds::default();
    assert!(
        !feeds
            .reading(&reading(STRAP, 0x2A37, &HEART_140, 1))
            .is_empty()
    );
    assert!(
        !feeds
            .reading(&reading(TRAINER, 0x2A63, &POWER_180, 1))
            .is_empty()
    );
    assert_eq!(
        feeds.disconnected(STRAP, 2),
        vec![Event::SensorDropped {
            sensor: Sensor::HeartRate,
            at_ms: 2
        }]
    );
    assert_eq!(
        feeds.source(Sensor::Power).cloned(),
        source(TRAINER, 0x2A63)
    );
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &POWER_180, 3)),
        vec![power(180, 3)]
    );
}

#[test]
fn cadence_comes_from_two_crank_packets_in_a_row() {
    let mut feeds = Feeds::default();
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &POWER_250_CRANK, 1)),
        vec![power(250, 1)]
    );
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &POWER_250_NEXT_CRANK, 2)),
        vec![
            power(250, 2),
            Event::Reading {
                sensor: Sensor::Cadence,
                value: 90,
                at_ms: 2
            }
        ]
    );
    assert_eq!(
        feeds.reading(&reading(METER, 0x2A5B, &CSC_CRANK, 3)),
        vec![]
    );
}

#[test]
fn a_target_notice_counts_only_from_the_device_feeding_power() {
    let target = |at_ms| Event::TrainerTarget { watts: 200, at_ms };
    let mut feeds = Feeds::default();
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2ADA, &TARGET_200, 1)),
        vec![target(1)]
    );
    assert!(
        !feeds
            .reading(&reading(METER, 0x2A63, &POWER_180, 2))
            .is_empty()
    );
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2ADA, &TARGET_200, 3)),
        vec![]
    );
    assert_eq!(
        feeds.reading(&reading(METER, 0x2ADA, &TARGET_200, 4)),
        vec![target(4)]
    );
}

#[test]
fn a_malformed_packet_is_counted_and_dropped() {
    let mut feeds = Feeds::default();
    assert_eq!(feeds.reading(&reading(TRAINER, 0x2A63, &[0x00], 1)), vec![]);
    assert_eq!(feeds.reading(&reading(TRAINER, 0x2AD2, &[], 1)), vec![]);
    assert_eq!(feeds.reading(&reading(TRAINER, 0x2A19, &[0x64], 1)), vec![]);
    assert_eq!(feeds.malformed(), 2);
    assert_eq!(feeds.source(Sensor::Power), None);
}

#[test]
fn letting_go_blanks_every_number_and_empties_the_list() {
    let mut feeds = Feeds::default();
    feeds.seen(&device(TRAINER));
    feeds.connected(TRAINER);
    assert!(feeds.devices().first().is_some_and(|row| row.connected));
    assert_eq!(
        feeds
            .reading(&reading(TRAINER, 0x2AD2, &BIKE_230_90RPM_140BPM, 1))
            .len(),
        3
    );
    assert_eq!(feeds.release(2).len(), 3);
    assert!(feeds.devices().is_empty());
    for sensor in [Sensor::Power, Sensor::HeartRate, Sensor::Cadence] {
        assert_eq!(feeds.source(sensor), None);
    }
}

fn device(id: &str) -> Device {
    Device {
        id: id.to_owned(),
        name: Some(format!("{id} name")),
        services: Vec::new(),
        found: Found::AlreadyConnected,
    }
}

#[test]
fn the_device_list_is_bounded() {
    let mut feeds = Feeds::default();
    for n in 0..MAX_DEVICE_ROWS.saturating_add(3) {
        feeds.seen(&device(&format!("device-{n}")));
    }
    assert_eq!(feeds.devices().len(), MAX_DEVICE_ROWS);
}

mod recovery;
