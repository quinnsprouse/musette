use spur_platform::sensors::{
    MAX_NAME_CHARS, MAX_READING_BYTES, STREAMS, Service, characteristic, short_name, short_uuid,
    uuid_text,
};

#[test]
fn each_service_round_trips_through_its_number_and_text() {
    for service in Service::ALL {
        assert_eq!(Service::from_uuid(service.uuid()), Some(service));
        let text = uuid_text(service.uuid());
        let number = u16::from_str_radix(&text, 16).ok();
        assert_eq!(number, Some(service.uuid()));
    }
    assert_eq!(uuid_text(Service::HeartRate.uuid()), "180D");
    assert_eq!(uuid_text(0x000A), "000A");
    assert_eq!(Service::from_uuid(0x180F), None);
}

#[test]
fn short_and_long_forms_read_as_the_same_number() {
    assert_eq!(
        short_uuid(&[0x2A, 0x37]),
        Some(characteristic::HEART_RATE_MEASUREMENT)
    );
    let long = [
        0x00, 0x00, 0x2A, 0x63, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34,
        0xFB,
    ];
    assert_eq!(
        short_uuid(&long),
        Some(characteristic::CYCLING_POWER_MEASUREMENT)
    );
}

#[test]
fn a_vendor_uuid_has_no_short_number() {
    let vendor = [
        0x6E, 0x40, 0x00, 0x01, 0xB5, 0xA3, 0xF3, 0x93, 0xE0, 0xA9, 0xE5, 0x0E, 0x24, 0xDC, 0xCA,
        0x9E,
    ];
    assert_eq!(short_uuid(&vendor), None);
    assert_eq!(short_uuid(&[0x2A]), None);
    assert_eq!(short_uuid(&[]), None);
    assert_eq!(short_uuid(&[0x00, 0x00, 0x2A, 0x37]), None);
}

#[test]
fn the_control_point_is_never_a_stream() {
    assert!(!STREAMS.contains(&0x2AD9));
    assert_eq!(STREAMS.len(), 5);
    assert!(
        STREAMS
            .iter()
            .all(|number| Service::from_uuid(*number).is_none())
    );
}

#[test]
fn names_and_readings_are_bounded() {
    let long = "x".repeat(MAX_NAME_CHARS.saturating_mul(3));
    assert_eq!(short_name(&long).chars().count(), MAX_NAME_CHARS);
    assert_eq!(short_name("Strap"), "Strap");
    assert_eq!(short_name("ünïcode").chars().count(), 7);
    assert_eq!(MAX_READING_BYTES, 512);
}
