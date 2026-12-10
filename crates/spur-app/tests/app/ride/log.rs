use crate::support::Folder;
use spur::app::ride::{LogSource, MAX_NOTE_CHARS, Note, Told, event_for, note_for};
use spur_core::ride::{Event, LogLine};
use spur_core::zwift_log::{CivilDate, ErgSource, LogEvent};
use std::fs::OpenOptions;
use std::io::Write;

const ARRIVED: u64 = 5_000;

fn line(event: &LogEvent) -> Option<LogLine> {
    let made = event_for(event, 1_000, ARRIVED)?;
    assert!(
        matches!(made, Event::Log { .. }),
        "{event:?} became {made:?}"
    );
    let Event::Log {
        line,
        stamp_s,
        arrived_ms,
    } = made
    else {
        return None;
    };
    assert_eq!((stamp_s, arrived_ms), (1_000, ARRIVED), "{event:?}");
    Some(line)
}

#[test]
fn each_log_event_becomes_the_ride_event_it_names() {
    let text = |value: &str| value.to_owned();
    let cases = [
        (
            LogEvent::SplitStarted { split: 3 },
            Some(LogLine::Split { number: 3 }),
        ),
        (
            LogEvent::WorkoutStarted { hash: text("42") },
            Some(LogLine::WorkoutStarted),
        ),
        (LogEvent::SkipSection, Some(LogLine::Skip)),
        (
            LogEvent::WorkoutFinished {
                name: text("Made up"),
            },
            Some(LogLine::WorkoutFinished),
        ),
        (LogEvent::PauseRequest, Some(LogLine::PauseRequested)),
        (LogEvent::ResumeRequest, Some(LogLine::ResumeRequested)),
        (
            LogEvent::ErgTarget {
                watts: 245,
                source: ErgSource::Ftms,
            },
            Some(LogLine::TargetSet { watts: 245 }),
        ),
        (
            LogEvent::ErgTarget {
                watts: -1,
                source: ErgSource::Kickr,
            },
            None,
        ),
        (
            LogEvent::WorkoutFile {
                path: text("a.zwo"),
            },
            None,
        ),
        (
            LogEvent::WorkoutNamed {
                name: text("Made up"),
            },
            None,
        ),
        (LogEvent::Fps, None),
        (LogEvent::Other, None),
    ];
    for (event, expected) in cases {
        assert_eq!(line(&event), expected, "{event:?}");
    }
    assert_eq!(event_for(&LogEvent::SkipSection, -1, ARRIVED), None);
}

fn day_start_s() -> i64 {
    let date = CivilDate::new(2026, 12, 7).and_then(CivilDate::days_since_epoch);
    assert!(date.is_some());
    date.unwrap_or_default().saturating_mul(86_400)
}

fn stamps(source: &mut LogSource) -> Vec<(LogLine, u64)> {
    let read = source.read();
    assert!(!read.more);
    read.told
        .into_iter()
        .filter_map(|told| {
            if let Told::Event(Event::Log { line, stamp_s, .. }) = told {
                Some((line, stamp_s))
            } else {
                None
            }
        })
        .collect()
}

fn seconds(hours: i64, minutes: i64, seconds: i64) -> u64 {
    let at = day_start_s()
        .saturating_add(hours.saturating_mul(3_600))
        .saturating_add(minutes.saturating_mul(60))
        .saturating_add(seconds);
    u64::try_from(at).unwrap_or_default()
}

// why: made-up lines in Zwift's format; with Zwift running the reader starts at the top, and the date comes from the `Log Time:` line.
#[test]
fn a_log_read_from_the_top_takes_its_date_from_the_first_line() {
    let folder = Folder::new("ride-log-top");
    folder.write(
        "Log.txt",
        "[6:00:00] Log Time: 6:00:00 2026-12-07\n[6:05:10] GAME_StartWorkout hash: 12345\n[6:05:11] FPS 60\n[6:06:00] Trying to skip workout section...\n",
    );
    let mut source = LogSource::open(folder.path(), true, 0, 0);
    assert_eq!(
        stamps(&mut source),
        vec![
            (LogLine::WorkoutStarted, seconds(6, 5, 10)),
            (LogLine::Skip, seconds(6, 6, 0)),
        ]
    );
}

// why: with Zwift not running, an old log's lines are skipped, and new ones are dated from the moment Musette started.
#[test]
fn a_log_joined_at_its_end_dates_new_lines_from_now() {
    let folder = Folder::new("ride-log-end");
    folder.write(
        "Log.txt",
        "[6:00:00] Log Time: 6:00:00 2026-12-07\n[6:05:10] GAME_StartWorkout hash: 12345\n",
    );
    let now_ms = seconds(7, 0, 0).saturating_mul(1_000);
    let mut source = LogSource::open(folder.path(), false, now_ms, 0);
    assert_eq!(stamps(&mut source), vec![]);
    let file = OpenOptions::new().append(true).open(folder.file("Log.txt"));
    assert!(file.is_ok());
    if let Ok(mut file) = file {
        assert!(file.write_all(b"[7:00:05] PAUSE WORKOUT REQUEST\n").is_ok());
    }
    assert_eq!(
        stamps(&mut source),
        vec![(LogLine::PauseRequested, seconds(7, 0, 5))]
    );
}

// why: a stamp is local wall time, so the offset east of UTC moves it back to UTC.
#[test]
fn the_offset_turns_local_stamps_into_utc() {
    let folder = Folder::new("ride-log-offset");
    folder.write(
        "Log.txt",
        "[6:00:00] Log Time: 6:00:00 2026-12-07\n[9:00:00] RESUME WORKOUT REQUEST\n",
    );
    let mut source = LogSource::open(folder.path(), true, 0, 3_600);
    assert_eq!(
        stamps(&mut source),
        vec![(LogLine::ResumeRequested, seconds(8, 0, 0))]
    );
}

#[test]
fn a_workout_name_hash_and_file_are_noted_but_never_move_the_clock() {
    let named = LogEvent::WorkoutNamed {
        name: "Made up".to_owned(),
    };
    assert_eq!(
        note_for(&named, 1_000),
        Some(Note::WorkoutName {
            name: "Made up".to_owned(),
            stamp_s: 1_000
        })
    );
    assert_eq!(event_for(&named, 1_000, ARRIVED), None);
    let hash = LogEvent::WorkoutStarted {
        hash: "12345".to_owned(),
    };
    assert_eq!(
        note_for(&hash, 1_000),
        Some(Note::WorkoutHash {
            hash: "12345".to_owned(),
            stamp_s: 1_000
        })
    );
    let file = LogEvent::WorkoutFile {
        path: "~/Documents/Zwift/Workouts/1/made-up.zwo".to_owned(),
    };
    assert_eq!(
        note_for(&file, 1_000),
        Some(Note::WorkoutFile {
            name: "made-up.zwo".to_owned(),
            stamp_s: 1_000
        })
    );
    assert_eq!(event_for(&file, 1_000, ARRIVED), None);
    assert_eq!(note_for(&LogEvent::SkipSection, 1_000), None);
    assert_eq!(note_for(&hash, -1), None);
    let long = LogEvent::WorkoutStarted {
        hash: "9".repeat(MAX_NOTE_CHARS.saturating_add(5)),
    };
    let kept = note_for(&long, 1);
    assert!(
        matches!(&kept, Some(Note::WorkoutHash { hash, .. }) if hash.chars().count() == MAX_NOTE_CHARS)
    );
}

// why: the name comes before the start line it belongs to, and a later name after it, so the overlay can choose each workout before its own start.
#[test]
fn a_read_hands_on_the_notes_and_the_events_in_the_log_s_order() {
    let folder = Folder::new("ride-log-notes");
    folder.write(
        "Log.txt",
        "[6:00:00] Log Time: 6:00:00 2026-12-07\n[6:05:01] [Workouts] WorkoutDatabase::SetActiveWorkout(Made Up (2 x 20))\n[6:05:09] Opening workout file: Workouts/1/made-up.zwo\n[6:05:10] GAME_StartWorkout hash: 12345\n[7:00:00] WorkoutDatabase::SetActiveWorkout(Another)\n",
    );
    let mut source = LogSource::open(folder.path(), true, 0, 0);
    let read = source.read();
    let named = |name: &str, stamp_s: u64| {
        Told::Note(Note::WorkoutName {
            name: name.to_owned(),
            stamp_s,
        })
    };
    assert_eq!(read.told.len(), 5);
    assert_eq!(
        read.told.first(),
        Some(&named("Made Up (2 x 20)", seconds(6, 5, 1)))
    );
    assert_eq!(
        read.told.get(1),
        Some(&Told::Note(Note::WorkoutFile {
            name: "made-up.zwo".to_owned(),
            stamp_s: seconds(6, 5, 9)
        }))
    );
    assert_eq!(
        read.told.get(2),
        Some(&Told::Note(Note::WorkoutHash {
            hash: "12345".to_owned(),
            stamp_s: seconds(6, 5, 10)
        }))
    );
    let started = read.told.get(3);
    assert!(
        matches!(
            started,
            Some(Told::Event(Event::Log {
                line: LogLine::WorkoutStarted,
                ..
            }))
        ),
        "{started:?}"
    );
    assert_eq!(read.told.get(4), Some(&named("Another", seconds(7, 0, 0))));
}
