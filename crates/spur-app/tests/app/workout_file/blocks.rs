use super::{blocks_of, wrap};
use spur_core::workout::Block;

#[test]
fn a_steady_block_holds_one_power() {
    let text = wrap(r#"<SteadyState Duration="300" Power="0.88"/>"#);
    assert_eq!(blocks_of(&text), vec![Block::steady(300, 880)]);
}

#[test]
fn a_warm_up_runs_from_low_to_high() {
    let text = wrap(r#"<Warmup Duration="600" PowerLow="0.25" PowerHigh="0.75"/>"#);
    assert_eq!(blocks_of(&text), vec![Block::warm_up(600, 250, 750)]);
}

#[test]
fn a_cool_down_runs_down_from_the_higher_power_either_way_round() {
    let written_high_first = wrap(r#"<Cooldown Duration="300" PowerLow="0.75" PowerHigh="0.25"/>"#);
    let written_low_first = wrap(r#"<Cooldown Duration="300" PowerLow="0.25" PowerHigh="0.75"/>"#);
    let expected = vec![Block::cool_down(300, 750, 250)];
    assert_eq!(blocks_of(&written_high_first), expected);
    assert_eq!(blocks_of(&written_low_first), expected);
}

#[test]
fn a_ramp_keeps_its_written_direction() {
    let up = wrap(r#"<Ramp Duration="120" PowerLow="0.6" PowerHigh="1.2"/>"#);
    let down = wrap(r#"<Ramp Duration="120" PowerLow="1.2" PowerHigh="0.6"/>"#);
    assert_eq!(blocks_of(&up), vec![Block::ramp(120, 600, 1_200)]);
    assert_eq!(blocks_of(&down), vec![Block::ramp(120, 1_200, 600)]);
}

#[test]
fn a_ramp_with_one_power_is_flat() {
    let text = wrap(r#"<Ramp Duration="60" Power="0.7"/>"#);
    assert_eq!(blocks_of(&text), vec![Block::ramp(60, 700, 700)]);
}

#[test]
fn free_ride_and_max_effort_have_no_target() {
    let text = wrap(r#"<FreeRide Duration="600" FlatRoad="1"/><MaxEffort Duration="30"/>"#);
    assert_eq!(
        blocks_of(&text),
        vec![Block::free_ride(600), Block::free_ride(30)]
    );
}

#[test]
fn intervals_flatten_into_on_and_off_blocks_with_set_places() {
    let text = wrap(
        r#"<IntervalsT Repeat="3" OnDuration="60" OffDuration="30" OnPower="1.2" OffPower="0.5" Cadence="100" CadenceResting="85"/>"#,
    );
    let on = Block::steady(60, 1_200).with_cadence(100);
    let off = Block::steady(30, 500).with_cadence(85);
    assert_eq!(
        blocks_of(&text),
        vec![
            on.in_set(1, 3),
            off,
            on.in_set(2, 3),
            off,
            on.in_set(3, 3),
            off,
        ]
    );
}

#[test]
fn cadence_is_read_from_one_value_or_the_middle_of_a_range() {
    let text = wrap(
        r#"<SteadyState Duration="60" Power="0.6" Cadence="95"/><SteadyState Duration="60" Power="0.6" CadenceLow="80" CadenceHigh="91"/><SteadyState Duration="60" Power="0.6" Cadence="0"/>"#,
    );
    assert_eq!(
        blocks_of(&text),
        vec![
            Block::steady(60, 600).with_cadence(95),
            Block::steady(60, 600).with_cadence(85),
            Block::steady(60, 600),
        ]
    );
}

#[test]
fn text_events_and_unknown_children_are_ignored() {
    let text = wrap(
        r#"<textevent timeoffset="0" message="hi"/><SteadyState Duration="60" Power="0.5"><textevent timeoffset="10" message="Go" locIndex="1"/><TextEvent message="x"/></SteadyState>"#,
    );
    assert_eq!(blocks_of(&text), vec![Block::steady(60, 500)]);
}

#[test]
fn block_names_match_without_regard_to_case() {
    let text = wrap(r#"<steadystate Duration="60" Power="0.5"/><freeride Duration="30"/>"#);
    assert_eq!(
        blocks_of(&text),
        vec![Block::steady(60, 500), Block::free_ride(30)]
    );
}

#[test]
fn fractional_durations_end_each_block_on_the_second_at_or_before_its_end() {
    let text = wrap(
        r#"<SteadyState Duration="29.9999" Power="0.5"/><SteadyState Duration="30.5" Power="0.6"/><SteadyState Duration="30.5" Power="0.7"/>"#,
    );
    assert_eq!(
        blocks_of(&text),
        vec![
            Block::steady(29, 500),
            Block::steady(31, 600),
            Block::steady(30, 700),
        ]
    );
}

#[test]
fn a_steady_block_with_matching_low_and_high_reads_as_that_power() {
    let text = wrap(r#"<SteadyState Duration="60" PowerLow="0.8" PowerHigh="0.80"/>"#);
    assert_eq!(blocks_of(&text), vec![Block::steady(60, 800)]);
}
