use crate::support::Folder;
use spur::app::ride::{
    Entry, Journal, MALFORMED_EVERY_MS, MalformedNote, entry_for, file_name, line, showing,
};
use spur_core::ride::{Config, Event, LogLine, Ride, RiderAction, Sensor, Trim};

#[test]
fn each_line_is_one_json_object_with_its_time_and_kind_first() {
    assert_eq!(
        line(
            1_000,
            &Entry::Reading {
                sensor: "power",
                value: 231,
                settled_ms: 1_004,
                changed: true
            }
        ),
        r#"{"at_ms":1000,"kind":"reading","sensor":"power","value":231,"settled_ms":1004,"changed":true}"#
    );
    assert_eq!(
        line(
            2_000,
            &Entry::Showing {
                phase: "workout",
                block: Some(3),
                blocks: Some(5),
                left_s: Some(237),
                certainty: "known"
            }
        ),
        r#"{"at_ms":2000,"kind":"showing","phase":"workout","block":3,"blocks":5,"left_s":237,"certainty":"known"}"#
    );
    assert_eq!(
        line(
            3_000,
            &Entry::WorkoutHash {
                hash: "12345".to_owned(),
                stamp_s: 2
            }
        ),
        r#"{"at_ms":3000,"kind":"workout-hash","hash":"12345","stamp_s":2}"#
    );
    assert_eq!(
        line(
            4_000,
            &Entry::WorkoutName {
                name: "Made up".to_owned(),
                stamp_s: 3
            }
        ),
        r#"{"at_ms":4000,"kind":"workout-name","name":"Made up","stamp_s":3}"#
    );
}

#[test]
fn presses_log_lines_and_drops_are_journalled_on_their_own_time() {
    let trim = Event::Rider {
        action: RiderAction::Trim(Trim::Behind),
        at_ms: 5,
    };
    assert_eq!(
        entry_for(&trim),
        Some((
            5,
            Entry::Rider {
                action: "trim-back"
            }
        ))
    );
    let skip = Event::Log {
        line: LogLine::Skip,
        stamp_s: 100,
        arrived_ms: 101_400,
    };
    assert_eq!(
        entry_for(&skip),
        Some((
            101_400,
            Entry::Log {
                line: "skip",
                stamp_s: 100
            }
        ))
    );
    let dropped = Event::SensorDropped {
        sensor: Sensor::HeartRate,
        at_ms: 9,
    };
    assert_eq!(
        entry_for(&dropped),
        Some((
            9,
            Entry::Dropped {
                sensor: "heart-rate"
            }
        ))
    );
    let reading = Event::Reading {
        sensor: Sensor::Power,
        value: 1,
        at_ms: 1,
    };
    assert_eq!(entry_for(&reading), None);
}

#[test]
fn what_is_showing_before_zwift_is_written_plainly() {
    let snapshot = Ride::new(Config::default()).snapshot(0);
    assert_eq!(
        showing(&snapshot),
        Entry::Showing {
            phase: "waiting-for-zwift",
            block: None,
            blocks: None,
            left_s: None,
            certainty: "unknown"
        }
    );
}

#[test]
fn a_journal_file_is_named_by_local_time_and_opens_with_its_version() {
    // why: 2026-12-07 19:48:17 UTC, and the same moment one hour east.
    let at_ms = 1_796_672_897_000;
    assert_eq!(file_name(at_ms, 0), "ride-2026-12-07-194817.jsonl");
    assert_eq!(file_name(at_ms, 3_600), "ride-2026-12-07-204817.jsonl");
    let folder = Folder::new("ride-journal");
    let journal = Journal::open(folder.path(), at_ms, 0);
    assert!(journal.is_ok());
    if let Ok(mut journal) = journal {
        journal.write(at_ms, &Entry::Zwift { running: true });
        assert_eq!(journal.failures(), 0);
    }
    let text = std::fs::read_to_string(folder.file("ride-2026-12-07-194817.jsonl"));
    assert_eq!(
        text.ok().as_deref(),
        Some(
            "{\"at_ms\":1796672897000,\"kind\":\"opened\",\"version\":1}\n{\"at_ms\":1796672897000,\"kind\":\"zwift\",\"running\":true}\n"
        )
    );
}

#[test]
fn the_malformed_count_is_journalled_when_it_changes_at_most_once_a_second() {
    let mut note = MalformedNote::default();
    assert_eq!(note.due(0, 1_000), None, "nothing dropped, nothing written");
    assert_eq!(note.due(1, 1_000), Some(Entry::Malformed { count: 1 }));
    assert_eq!(note.due(5, 1_500), None, "held back inside the second");
    assert_eq!(
        note.due(5, 1_000 + MALFORMED_EVERY_MS),
        Some(Entry::Malformed { count: 5 }),
        "the held-back count goes out once the second has passed"
    );
    assert_eq!(
        note.due(5, 9_000),
        None,
        "an unchanged count is not repeated"
    );
    assert_eq!(
        line(9_000, &Entry::Malformed { count: 5 }),
        r#"{"at_ms":9000,"kind":"malformed","count":5}"#
    );
}
