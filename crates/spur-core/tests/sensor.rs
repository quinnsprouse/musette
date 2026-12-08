#![forbid(unsafe_code)]

use spur_core::sensor::{
    CrankData, CscMeasurement, CyclingPower, DecodeError, MachineStatus, StopKind, WheelData, csc,
    cycling_power, heart_rate, machine_status,
};

const FILL: u8 = 0xEE;

// why: widths of the optional Cycling Power fields, written out again from the specification so the decoder is checked against an independent copy.
const POWER_FIELDS: [(u16, usize); 11] = [
    (0, 1),
    (2, 2),
    (4, 6),
    (5, 4),
    (6, 4),
    (7, 4),
    (8, 3),
    (9, 2),
    (10, 2),
    (11, 2),
    (12, 0),
];
const CRANK_BIT: u16 = 5;

fn power_packet(flags: u16, watts: i16, crank: CrankData) -> Vec<u8> {
    let mut bytes = flags.to_le_bytes().to_vec();
    bytes.extend(watts.to_le_bytes());
    for (bit, width) in POWER_FIELDS {
        if flags & (1 << bit) == 0 {
            continue;
        }
        if bit == CRANK_BIT {
            bytes.extend(crank.revolutions.to_le_bytes());
            bytes.extend(crank.event_time.to_le_bytes());
        } else {
            bytes.extend(std::iter::repeat_n(FILL, width));
        }
    }
    bytes
}

#[test]
fn heart_rate_reads_the_width_its_flag_names() {
    assert_eq!(heart_rate(&[0x00, 72]), Ok(72));
    assert_eq!(heart_rate(&[0x01, 0x2C, 0x01]), Ok(300));
    assert_eq!(
        heart_rate(&[0x16, 80, 0x00, 0x04]),
        Ok(80),
        "contact and RR bits are ignored"
    );
    assert_eq!(heart_rate(&[]), Err(DecodeError::Empty));
    assert_eq!(
        heart_rate(&[0x00]),
        Err(DecodeError::Short { needed: 2, len: 1 })
    );
    assert_eq!(
        heart_rate(&[0x01, 0x2C]),
        Err(DecodeError::Short { needed: 3, len: 2 })
    );
}

#[test]
fn cycling_power_shortest_packet_and_signed_watts() {
    let plain = CyclingPower {
        watts: 200,
        crank: None,
    };
    assert_eq!(cycling_power(&[0x00, 0x00, 0xC8, 0x00]), Ok(plain));
    assert_eq!(
        cycling_power(&[0x00, 0x00, 0xF6, 0xFF]).map(|p| p.watts),
        Ok(-10)
    );
    assert_eq!(
        cycling_power(&[0x00, 0x00, 0xC8]),
        Err(DecodeError::Short { needed: 4, len: 3 })
    );
    assert_eq!(
        cycling_power(&[0x00]),
        Err(DecodeError::Short { needed: 2, len: 1 })
    );
    assert_eq!(cycling_power(&[]), Err(DecodeError::Empty));
}

#[test]
fn cycling_power_finds_crank_data_behind_every_field_combination() {
    let crank = CrankData {
        revolutions: 0x1234,
        event_time: 0xBEEF,
    };
    let bits: Vec<u16> = POWER_FIELDS.iter().map(|(bit, _)| *bit).collect();
    for mask in 0..(1u32 << bits.len()) {
        let flags = bits
            .iter()
            .enumerate()
            .filter(|(index, _)| mask & (1 << index) != 0)
            .fold(0u16, |flags, (_, bit)| flags | (1 << bit));
        let packet = power_packet(flags, -321, crank);
        let has_crank = flags & (1 << CRANK_BIT) != 0;
        let expected = CyclingPower {
            watts: -321,
            crank: has_crank.then_some(crank),
        };
        assert_eq!(cycling_power(&packet), Ok(expected), "flags {flags:#06x}");
        let short = &packet[..packet.len() - 1];
        assert_eq!(
            cycling_power(short),
            Err(DecodeError::Short {
                needed: packet.len(),
                len: short.len()
            }),
            "flags {flags:#06x} one byte short"
        );
    }
}

#[test]
fn csc_reads_wheel_and_crank_by_their_flags() {
    let none = CscMeasurement {
        wheel: None,
        crank: None,
    };
    assert_eq!(csc(&[0x00]), Ok(none), "shortest valid packet");
    let wheel = WheelData {
        revolutions: 0x0102_0304,
        event_time: 0x0506,
    };
    let crank = CrankData {
        revolutions: 0x0708,
        event_time: 0x090A,
    };
    let wheel_bytes = [0x04, 0x03, 0x02, 0x01, 0x06, 0x05];
    let crank_bytes = [0x08, 0x07, 0x0A, 0x09];

    let mut only_wheel = vec![0x01];
    only_wheel.extend(wheel_bytes);
    assert_eq!(
        csc(&only_wheel),
        Ok(CscMeasurement {
            wheel: Some(wheel),
            crank: None
        })
    );

    let mut only_crank = vec![0x02];
    only_crank.extend(crank_bytes);
    assert_eq!(
        csc(&only_crank),
        Ok(CscMeasurement {
            wheel: None,
            crank: Some(crank)
        })
    );

    let mut both = vec![0x03];
    both.extend(wheel_bytes);
    both.extend(crank_bytes);
    assert_eq!(
        csc(&both),
        Ok(CscMeasurement {
            wheel: Some(wheel),
            crank: Some(crank)
        })
    );
    assert_eq!(
        csc(&both[..10]),
        Err(DecodeError::Short {
            needed: 11,
            len: 10
        })
    );
    assert_eq!(
        csc(&only_crank[..4]),
        Err(DecodeError::Short { needed: 5, len: 4 })
    );
    assert_eq!(csc(&[0x01]), Err(DecodeError::Short { needed: 5, len: 1 }));
    assert_eq!(csc(&[]), Err(DecodeError::Empty));
}

#[test]
fn machine_status_names_the_codes_a_ride_needs() {
    assert_eq!(
        machine_status(&[0x08, 0x2C, 0x01]),
        Ok(MachineStatus::TargetPowerChanged(300))
    );
    assert_eq!(
        machine_status(&[0x08, 0xF6, 0xFF]),
        Ok(MachineStatus::TargetPowerChanged(-10))
    );
    assert_eq!(
        machine_status(&[0x08, 0x2C]),
        Err(DecodeError::Short { needed: 3, len: 2 })
    );
    assert_eq!(machine_status(&[]), Err(DecodeError::Empty));
}

#[test]
fn machine_status_reads_stop_start_and_unknown_codes() {
    assert_eq!(machine_status(&[0x01]), Ok(MachineStatus::Reset));
    assert_eq!(
        machine_status(&[0x02, 0x01]),
        Ok(MachineStatus::StoppedByUser(StopKind::Stop))
    );
    assert_eq!(
        machine_status(&[0x02, 0x02]),
        Ok(MachineStatus::StoppedByUser(StopKind::Pause))
    );
    assert_eq!(
        machine_status(&[0x02, 0x07]),
        Ok(MachineStatus::StoppedByUser(StopKind::Other(7)))
    );
    assert_eq!(
        machine_status(&[0x02]),
        Err(DecodeError::Short { needed: 2, len: 1 })
    );
    assert_eq!(
        machine_status(&[0x03]),
        Ok(MachineStatus::StoppedBySafetyKey)
    );
    assert_eq!(machine_status(&[0x04]), Ok(MachineStatus::StartedOrResumed));
    assert_eq!(
        machine_status(&[0xFF]),
        Ok(MachineStatus::ControlPermissionLost)
    );
    assert_eq!(
        machine_status(&[0x05, 0x10, 0x00]),
        Ok(MachineStatus::Other(0x05))
    );
}
