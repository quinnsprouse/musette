#![forbid(unsafe_code)]

use spur_core::sensor::{DecodeError, IndoorBike, indoor_bike};

const FILL: u8 = 0xEE;
const CADENCE_BIT: u16 = 2;
const POWER_BIT: u16 = 6;
const HEART_RATE_BIT: u16 = 9;

// why: widths of the Indoor Bike Data fields by flag bit, written out again from the specification; bit 0 is "more data" and is handled apart.
const FIELDS: [(u16, usize); 12] = [
    (1, 2),
    (2, 2),
    (3, 2),
    (4, 3),
    (5, 2),
    (6, 2),
    (7, 2),
    (8, 5),
    (9, 1),
    (10, 1),
    (11, 2),
    (12, 2),
];

fn packet(flags: u16, expected: IndoorBike) -> Vec<u8> {
    let mut bytes = flags.to_le_bytes().to_vec();
    if flags & 1 == 0 {
        bytes.extend([FILL, FILL]);
    }
    for (bit, width) in FIELDS {
        if flags & (1 << bit) == 0 {
            continue;
        }
        match bit {
            CADENCE_BIT => {
                bytes.extend(expected.cadence_half_rpm.unwrap_or_default().to_le_bytes())
            }
            POWER_BIT => bytes.extend(expected.watts.unwrap_or_default().to_le_bytes()),
            HEART_RATE_BIT => bytes.push(expected.heart_rate.unwrap_or_default()),
            _ => bytes.extend(std::iter::repeat_n(FILL, width)),
        }
    }
    bytes
}

#[test]
fn every_field_combination_lands_on_the_right_offsets() {
    for flags in 0..(1u16 << 13) {
        let has = |bit: u16| flags & (1 << bit) != 0;
        let expected = IndoorBike {
            watts: has(POWER_BIT).then_some(-245),
            cadence_half_rpm: has(CADENCE_BIT).then_some(181),
            heart_rate: has(HEART_RATE_BIT).then_some(152),
        };
        let bytes = packet(flags, expected);
        assert_eq!(indoor_bike(&bytes), Ok(expected), "flags {flags:#06x}");
        if bytes.len() > 2 {
            let short = &bytes[..bytes.len() - 1];
            assert_eq!(
                indoor_bike(short),
                Err(DecodeError::Short {
                    needed: bytes.len(),
                    len: short.len()
                }),
                "flags {flags:#06x} one byte short"
            );
        }
    }
}

#[test]
fn more_data_bit_means_speed_is_absent() {
    assert_eq!(
        indoor_bike(&[0x01, 0x00]),
        Ok(IndoorBike::default()),
        "shortest valid packet"
    );
    assert_eq!(
        indoor_bike(&[0x00, 0x00]),
        Err(DecodeError::Short { needed: 4, len: 2 }),
        "with the bit clear, speed must follow"
    );
    assert_eq!(
        indoor_bike(&[0x00, 0x00, 0x10, 0x27]),
        Ok(IndoorBike::default())
    );
    let power_only = [0x41, 0x00, 0xFA, 0x00];
    assert_eq!(
        indoor_bike(&power_only).map(|bike| bike.watts),
        Ok(Some(250))
    );
    assert_eq!(
        indoor_bike(&[0x01]),
        Err(DecodeError::Short { needed: 2, len: 1 })
    );
    assert_eq!(indoor_bike(&[]), Err(DecodeError::Empty));
}

#[test]
fn cadence_arrives_in_half_revolutions() {
    let bike = IndoorBike {
        cadence_half_rpm: Some(181),
        ..IndoorBike::default()
    };
    assert_eq!(bike.cadence_rpm(), Some(90));
    assert_eq!(IndoorBike::default().cadence_rpm(), None);
}
