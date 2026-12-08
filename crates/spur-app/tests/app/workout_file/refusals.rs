use super::wrap;
use spur::app::ride::workout_file::{
    Field, MAX_DESCRIPTION_CHARS, MAX_ID_CHARS, MAX_REPEATS, MAX_TEXT_BYTES, MAX_XML_NODES,
    ReadError, decode,
};
use spur_core::workout::{MAX_BLOCKS, MAX_WORKOUT_NAME_CHARS, NumbersOnlyReason, Plan};
use std::sync::Arc;

fn plan_of(text: &str) -> Option<Plan> {
    decode(text).ok().map(|file| file.plan)
}

fn numbers_only(name: &str, reason: NumbersOnlyReason) -> Option<Plan> {
    Some(Plan::NumbersOnly {
        name: Arc::from(name),
        reason,
    })
}

#[test]
fn a_distance_block_is_numbers_only_by_name() {
    let text = wrap(
        r#"<SteadyState Duration="60" Power="0.5"/><SteadyState Distance="1000" Power="0.8"/>"#,
    );
    assert_eq!(
        plan_of(&text),
        numbers_only("Test", NumbersOnlyReason::DistanceBlock)
    );
}

#[test]
fn a_distance_duration_type_is_numbers_only_by_name() {
    let text = "<workout_file><name>Far</name><durationType>distance</durationType>\
        <workout><SteadyState Duration=\"1000\" Power=\"0.5\"/></workout></workout_file>";
    assert_eq!(
        plan_of(text),
        numbers_only("Far", NumbersOnlyReason::DistanceBlock)
    );
    let timed = text.replace(">distance<", ">time<");
    assert!(matches!(plan_of(&timed), Some(Plan::Timed(_))));
    let odd = text.replace(">distance<", ">laps<");
    assert_eq!(decode(&odd), Err(ReadError::UnknownDurationType));
}

#[test]
fn a_route_based_or_dynamic_workout_is_numbers_only_by_name() {
    let markers = [
        "<routeHash>12345</routeHash>",
        "<EnableForceFollowRoute>1</EnableForceFollowRoute>",
        "<dynamicEvents/>",
        "<WORLDID>1</WORLDID>",
        "<ROUTEHASH>9</ROUTEHASH>",
    ];
    for marker in markers {
        let text = format!(
            "<workout_file><name>Crit</name>{marker}<workout><SteadyState Duration=\"60\" Power=\"0.5\"/></workout></workout_file>"
        );
        assert_eq!(
            plan_of(&text),
            numbers_only("Crit", NumbersOnlyReason::RouteBased),
            "{marker}"
        );
    }
    let attribute = wrap(r#"<SteadyState Duration="60" Power="0.5" routeHash="7"/>"#);
    assert_eq!(
        plan_of(&attribute),
        numbers_only("Test", NumbersOnlyReason::RouteBased)
    );
}

#[test]
fn a_run_workout_is_refused() {
    let text = "<workout_file><name>Run</name><sportType>run</sportType>\
        <workout><SteadyState Duration=\"60\" Power=\"0.5\"/></workout></workout_file>";
    assert_eq!(decode(text), Err(ReadError::NotCycling));
}

#[test]
fn text_that_is_not_a_workout_is_refused() {
    assert_eq!(decode(""), Err(ReadError::Empty));
    assert_eq!(decode("  \n "), Err(ReadError::Empty));
    assert_eq!(decode("{\"name\": 1}"), Err(ReadError::NotXml));
    assert_eq!(decode("<workout_file><name>"), Err(ReadError::NotXml));
    assert_eq!(decode("<gpx><trk/></gpx>"), Err(ReadError::NotAWorkout));
    let dtd = "<!DOCTYPE x [<!ENTITY a \"aaaa\">]><workout_file/>";
    assert_eq!(decode(dtd), Err(ReadError::NotXml));
}

#[test]
fn a_workout_without_blocks_is_refused() {
    assert_eq!(
        decode("<workout_file><name>None</name></workout_file>"),
        Err(ReadError::NoBlocks)
    );
    assert_eq!(decode(&wrap("")), Err(ReadError::NoBlocks));
    assert_eq!(
        decode(&wrap(r#"<textevent message="only words"/>"#)),
        Err(ReadError::NoBlocks)
    );
}

#[test]
fn an_unknown_block_refuses_the_file_and_names_the_element() {
    let text = wrap(r#"<SteadyState Duration="60" Power="0.5"/><IntervalsD Repeat="2"/>"#);
    assert_eq!(
        decode(&text),
        Err(ReadError::UnknownBlock {
            block: 1,
            element: Arc::from("IntervalsD")
        })
    );
}

#[test]
fn an_attribute_that_could_change_the_timing_refuses_the_file() {
    let text = wrap(
        r#"<IntervalsT Repeat="2" OnDuration="60" OffDuration="30" OnPower="1" OffPower="0.5" OverUnder="3"/>"#,
    );
    assert_eq!(
        decode(&text),
        Err(ReadError::Unsupported {
            block: 0,
            attribute: "OverUnder"
        })
    );
}

#[test]
fn a_steady_block_with_two_different_powers_is_unclear() {
    let text = wrap(r#"<SteadyState Duration="60" PowerLow="0.5" PowerHigh="0.7"/>"#);
    assert_eq!(decode(&text), Err(ReadError::UnclearTarget { block: 0 }));
}

#[test]
fn a_missing_value_is_named() {
    let text = wrap(r#"<SteadyState Power="0.5"/>"#);
    assert_eq!(
        decode(&text),
        Err(ReadError::Missing {
            block: 0,
            attribute: "Duration"
        })
    );
    let warm = wrap(r#"<Warmup Duration="60" PowerLow="0.5"/>"#);
    assert_eq!(
        decode(&warm),
        Err(ReadError::Missing {
            block: 0,
            attribute: "PowerHigh"
        })
    );
}

#[test]
fn blocks_shorter_than_a_second_or_longer_than_the_limit_are_refused() {
    let short = wrap(r#"<SteadyState Duration="0.5" Power="0.5"/>"#);
    let long = wrap(r#"<SteadyState Duration="21601" Power="0.5"/>"#);
    assert_eq!(decode(&short), Err(ReadError::TooShort { block: 0 }));
    assert_eq!(decode(&long), Err(ReadError::TooLong { block: 0 }));
}

#[test]
fn a_cadence_out_of_range_is_refused() {
    let text = wrap(r#"<SteadyState Duration="60" Power="0.5" Cadence="400"/>"#);
    assert_eq!(
        decode(&text),
        Err(ReadError::CadenceOutOfRange { block: 0 })
    );
}

#[test]
fn every_limit_is_enforced() {
    let block = r#"<FreeRide Duration="1"/>"#;
    let too_many = wrap(&block.repeat(MAX_BLOCKS.saturating_add(1)));
    assert_eq!(decode(&too_many), Err(ReadError::TooManyBlocks));
    assert!(matches!(
        decode(&wrap(&block.repeat(MAX_BLOCKS))).map(|file| file.plan),
        Ok(Plan::Timed(_))
    ));

    let repeats = format!(
        r#"<IntervalsT Repeat="{}" OnDuration="1" OffDuration="1" OnPower="1" OffPower="0.5"/>"#,
        MAX_REPEATS.saturating_add(1)
    );
    assert_eq!(
        decode(&wrap(&repeats)),
        Err(ReadError::TooManyRepeats { block: 0 })
    );
    let sets =
        r#"<IntervalsT Repeat="100" OnDuration="1" OffDuration="1" OnPower="1" OffPower="0.5"/>"#;
    assert_eq!(
        decode(&wrap(&sets.repeat(3))),
        Err(ReadError::TooManyBlocks)
    );

    let name = "n".repeat(MAX_WORKOUT_NAME_CHARS.saturating_add(1));
    let named =
        format!("<workout_file><name>{name}</name><workout>{block}</workout></workout_file>");
    assert_eq!(decode(&named), Err(ReadError::FieldTooLong(Field::Name)));

    let text = "d".repeat(MAX_DESCRIPTION_CHARS.saturating_add(1));
    let described = format!(
        "<workout_file><description>{text}</description><workout>{block}</workout></workout_file>"
    );
    assert_eq!(
        decode(&described),
        Err(ReadError::FieldTooLong(Field::Description))
    );

    let id = "1".repeat(MAX_ID_CHARS.saturating_add(1));
    let hashed = format!(
        "<workout_file><legacyIdHash>{id}</legacyIdHash><workout>{block}</workout></workout_file>"
    );
    assert_eq!(decode(&hashed), Err(ReadError::FieldTooLong(Field::Id)));

    let huge = " ".repeat(MAX_TEXT_BYTES.saturating_add(1));
    assert_eq!(decode(&huge), Err(ReadError::TooBig));

    let nodes = usize::try_from(MAX_XML_NODES).unwrap_or(usize::MAX);
    let crowded = wrap(&"<textevent/>".repeat(nodes));
    assert_eq!(decode(&crowded), Err(ReadError::TooBig));
}
