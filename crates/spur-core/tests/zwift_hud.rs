#![forbid(unsafe_code)]

use spur_core::zwift_hud::{Instruction, Interval, Label, read};

fn word(text: &str, center_x: f64, center_y: f64, height: f64) -> Label<'_> {
    Label {
        text,
        center_x,
        center_y,
        height,
    }
}

// why: values and geometry are sufficient to reproduce the photographed pause without keeping the rider's image, name or account.
#[test]
fn paused_while_warming_up_with_an_average_and_no_live_power() {
    let observations = [
        word("Finish in 1:28:09", 0.123, 0.205, 0.023),
        word("3min @ 133w", 0.148, 0.264, 0.016),
        word("WARM UP", 0.383, 0.240, 0.020),
        word("86w", 0.385, 0.266, 0.031),
        word("FOR 3 min", 0.386, 0.292, 0.017),
        word("2:05", 0.615, 0.159, 0.036),
        word("1:08", 0.562, 0.223, 0.018),
        word("WORKOUT", 0.515, 0.260, 0.038),
        word("PAUSED", 0.516, 0.294, 0.030),
        word("71 $", 0.626, 0.249, 0.021),
        word("84", 0.631, 0.296, 0.018),
    ];
    assert_eq!(
        read(observations),
        Some(Interval {
            instruction: Instruction::WarmUp,
            paused: true,
            left_s: 68,
            target_watts: 86,
            power: None,
            profile: None,
            workout_left_s: Some(5289),
        })
    );
}

#[test]
fn average_target_power_and_clock_are_distinct() {
    let labels = [
        word("WARM UP", 0.382, 0.145, 0.024),
        word("170w", 0.383, 0.175, 0.020),
        word("66₩", 0.543, 0.194, 0.106),
        word("1:06", 0.571, 0.127, 0.021),
        word("260 W", 0.635, 0.131, 0.022),
        word("Finish in 15:07", 0.115, 0.086, 0.019),
        word("11:31", 0.604, 0.051, 0.043),
    ];
    assert_eq!(
        read(labels),
        Some(Interval {
            instruction: Instruction::WarmUp,
            paused: false,
            left_s: 66,
            target_watts: 170,
            power: Some(66),
            profile: None,
            workout_left_s: Some(907),
        })
    );
}

#[test]
fn a_zero_watt_sample_survives_and_a_pause_never_uses_power_on_a_transition_frame() {
    let mut labels = vec![
        word("236 W", 0.384, 0.170, 0.021),
        word("0W", 0.540, 0.199, 0.108),
        word("7 sec", 0.566, 0.127, 0.021),
    ];
    assert_eq!(
        read(labels.iter().copied()).map(|i| (i.left_s, i.power)),
        Some((7, Some(0)))
    );
    labels.push(word("Paused", 0.530, 0.195, 0.043));
    assert_eq!(
        read(labels).map(|i| (i.paused, i.power)),
        Some((true, None))
    );
}

#[test]
fn a_malformed_or_ambiguous_field_cannot_supply_a_result() {
    let target = word("205w", 0.381, 0.165, 0.021);
    let time = word("1:56", 0.566, 0.126, 0.021);
    let power = word("180w", 0.510, 0.192, 0.110);
    for invalid in [
        "4:69",
        "61 sec",
        "1200",
        "3000:11",
        "1:00:00:00",
        "Finish in 1:42",
        "5min @ 205w",
        "90 rpm",
        "2:00 ET",
    ] {
        assert_eq!(
            read([
                target,
                power,
                Label {
                    text: invalid,
                    ..time
                }
            ]),
            None
        );
    }
    assert_eq!(read([time, power]), None);
    assert_eq!(read([time, target, time, power]), None);
    assert_eq!(read([time, target, target]), None);
}

#[test]
fn ambiguous_and_out_of_range_watts_are_left_blank() {
    let target = word("205w", 0.381, 0.165, 0.021);
    let time = word("1:56", 0.566, 0.126, 0.021);
    let power = word("180w", 0.510, 0.192, 0.110);
    for invalid in [
        "4000W",
        "-5w",
        "180",
        "1.8w/kg",
        "147W AVERAGE",
        "180w 102",
        "2:05",
    ] {
        assert_eq!(
            read([
                time,
                target,
                Label {
                    text: invalid,
                    ..power
                }
            ])
            .map(|i| i.power),
            Some(None)
        );
    }
    assert_eq!(
        read([time, target, power, power]).map(|i| i.power),
        Some(None)
    );
    assert_eq!(
        read([
            time,
            target,
            Label {
                center_x: 0.638,
                ..power
            }
        ])
        .map(|i| i.power),
        Some(None)
    );
}

#[test]
fn cycling_with_a_short_timer_and_watts_distinct_from_the_instruction() {
    for countdown in ["18 sec", "18 sed"] {
        let fields = [
            word("RIDE AT", 0.328, 0.252, 0.016),
            word("171w", 0.328, 0.278, 0.031),
            word("FOR 3 min", 0.330, 0.303, 0.018),
            word(countdown, 0.497, 0.245, 0.018),
            word("178w", 0.455, 0.296, 0.089),
        ];
        assert_eq!(
            read(fields).map(|i| (i.paused, i.left_s, i.target_watts, i.power)),
            Some((false, 18, 171, Some(178)))
        );
    }
}
