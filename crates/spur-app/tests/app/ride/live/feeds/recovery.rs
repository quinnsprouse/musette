use super::*;
use rune::Tx;
use spur::app::ride::{Overlay, now_ms};
use spur_core::ride::{Config, Shown};
use spur_platform::sensors::{Radio, SensorEvent};

const AT: u64 = 1_000;
const CURRENT: [u8; 4] = [0, 0, 71, 0];
const ZERO: [u8; 4] = [0; 4];

#[test]
fn a_silent_meter_cannot_keep_watts_when_the_trainer_is_sending() {
    let mut feeds = Feeds::default();
    feeds.reading(&reading(METER, 0x2A63, &POWER_180, AT));
    for time in [2_000, 3_000, 3_999] {
        assert!(
            feeds
                .reading(&reading(TRAINER, 0x2A63, &CURRENT, time))
                .is_empty()
        );
    }
    feeds.reading(&reading(METER, 0x2A63, &[1], 3_999));
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &CURRENT, 4_000)),
        [power(71, 4_000)]
    );
    assert!(
        feeds
            .reading(&reading(METER, 0x2A63, &POWER_180, 4_100))
            .is_empty()
    );
    assert!(
        feeds
            .reading(&reading(TRAINER, 0x2A63, &POWER_180, 3_900))
            .is_empty()
    );
    assert_eq!(
        feeds.source(Sensor::Power).cloned(),
        source(TRAINER, 0x2A63)
    );
}

#[test]
fn zero_is_a_reading_and_a_trainer_target_never_renews_a_power_claim() {
    let mut feeds = Feeds::default();
    feeds.reading(&reading(METER, 0x2A63, &POWER_180, AT));
    assert_eq!(
        feeds.reading(&reading(METER, 0x2A63, &ZERO, 3_900)),
        [power(0, 3_900)]
    );
    assert!(
        feeds
            .reading(&reading(TRAINER, 0x2A63, &CURRENT, 4_000))
            .is_empty()
    );
    feeds.reading(&reading(METER, 0x2ADA, &TARGET_200, 6_800));
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &CURRENT, 6_900)),
        [power(71, 6_900)]
    );
}

#[test]
fn the_same_trainer_can_fall_back_to_indoor_bike_data() {
    let mut feeds = Feeds::default();
    feeds.reading(&reading(TRAINER, 0x2A63, &POWER_180, AT));
    feeds.reading(&reading(STRAP, 0x2A37, &HEART_140, 3_800));
    let all = feeds.reading(&reading(TRAINER, 0x2AD2, &BIKE_230_90RPM_140BPM, 4_000));
    assert!(all.contains(&power(230, 4_000)));
    assert_eq!(
        feeds.source(Sensor::HeartRate).cloned(),
        source(STRAP, 0x2A37)
    );
    feeds.reading(&reading(TRAINER, 0x2AD2, &BIKE_230_90RPM_140BPM, 7_000));
    assert_eq!(
        feeds.source(Sensor::HeartRate).cloned(),
        source(TRAINER, 0x2AD2)
    );
}

#[test]
fn an_explicit_selection_lasts_until_release_or_disconnect() {
    let mut feeds = Feeds::default();
    feeds.choose(Sensor::Power, source(METER, 0x2A63));
    feeds.reading(&reading(METER, 0x2A63, &CURRENT, AT));
    assert!(
        feeds
            .reading(&reading(TRAINER, 0x2A63, &POWER_180, 10_000))
            .is_empty()
    );
    feeds.disconnected(METER, 10_500);
    assert_eq!(
        feeds.reading(&reading(TRAINER, 0x2A63, &POWER_180, 11_000)),
        [power(180, 11_000)]
    );
}

#[test]
fn radio_reset_releases_claims_even_without_a_disconnect_callback() {
    let now = now_ms();
    let mut overlay = Overlay::new(Config::default(), now);
    let mut tx = Tx::default();
    let feed = |device, data: &[u8]| SensorEvent::Reading(reading(device, 0x2A63, data, now));
    overlay.sensor_event(feed(METER, &POWER_180), &mut tx);
    assert_eq!(overlay.snapshot().power, Shown::Fresh(180));
    overlay.sensor_event(SensorEvent::Radio(Radio::Resetting), &mut tx);
    assert_eq!(overlay.feeds().source(Sensor::Power), None);
    overlay.sensor_event(SensorEvent::Radio(Radio::PoweredOn), &mut tx);
    overlay.sensor_event(feed(TRAINER, &CURRENT), &mut tx);
    assert_eq!(
        overlay.feeds().source(Sensor::Power).cloned(),
        source(TRAINER, 0x2A63)
    );
}
