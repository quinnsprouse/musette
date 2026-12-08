use super::{blocks_of, wrap};
use spur::app::ride::workout_file::{ReadError, decode};
use spur_core::workout::Block;

fn steady(power: &str) -> String {
    wrap(&format!(r#"<SteadyState Duration="60" Power="{power}"/>"#))
}

fn power_of(power: &str) -> Option<u32> {
    blocks_of(&steady(power))
        .first()
        .and_then(|block| block.target)
        .map(|target| target.start_permille)
}

#[test]
fn decimals_become_thousandths_of_ftp_exactly() {
    assert_eq!(power_of("1"), Some(1_000));
    assert_eq!(power_of(".5"), Some(500));
    assert_eq!(power_of("2."), Some(2_000));
    assert_eq!(power_of("0.955"), Some(955));
    assert_eq!(power_of("0.57"), Some(570));
    assert_eq!(power_of(" 0.88 "), Some(880));
    assert_eq!(power_of("0"), Some(0));
}

#[test]
fn digits_past_the_third_round_to_the_nearest_thousandth() {
    assert_eq!(power_of("1.2000001"), Some(1_200));
    assert_eq!(power_of("0.9995"), Some(1_000));
    assert_eq!(power_of("0.12349"), Some(123));
}

#[test]
fn text_that_is_not_a_plain_decimal_is_refused() {
    for bad in ["-0.5", "+0.5", "abc", "", ".", "1.2.3", "1e3", "0,5", "NaN"] {
        assert_eq!(
            decode(&steady(bad)),
            Err(ReadError::BadNumber {
                block: 0,
                attribute: "Power"
            }),
            "{bad}"
        );
    }
}

#[test]
fn a_power_over_the_core_limit_is_out_of_range() {
    assert_eq!(
        decode(&steady("4.0005")),
        Err(ReadError::PowerOutOfRange { block: 0 })
    );
    assert_eq!(
        decode(&steady("250")),
        Err(ReadError::PowerOutOfRange { block: 0 })
    );
    assert_eq!(power_of("4"), Some(4_000));
}

#[test]
fn a_number_too_long_to_hold_is_refused() {
    assert_eq!(
        decode(&steady("99999999999999999999999")),
        Err(ReadError::BadNumber {
            block: 0,
            attribute: "Power"
        })
    );
}

#[test]
fn a_repeat_must_be_a_whole_number() {
    let text = wrap(
        r#"<IntervalsT Repeat="2.5" OnDuration="60" OffDuration="30" OnPower="1" OffPower="0.5"/>"#,
    );
    assert_eq!(
        decode(&text),
        Err(ReadError::BadNumber {
            block: 0,
            attribute: "Repeat"
        })
    );
}

#[test]
fn a_duration_with_a_trailing_point_is_whole_seconds() {
    let text = wrap(r#"<FreeRide Duration="45."/>"#);
    assert_eq!(blocks_of(&text), vec![Block::free_ride(45)]);
}
