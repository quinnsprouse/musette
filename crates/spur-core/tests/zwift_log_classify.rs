#![forbid(unsafe_code)]

use spur_core::zwift_log::{ErgSource, LogClock, LogEvent, LogLine, MAX_TEXT_CHARS, classify};

fn erg(watts: i32, source: ErgSource) -> LogEvent {
    LogEvent::ErgTarget { watts, source }
}

fn hash(value: &str) -> LogEvent {
    LogEvent::WorkoutStarted {
        hash: value.to_owned(),
    }
}

fn file(value: &str) -> LogEvent {
    LogEvent::WorkoutFile {
        path: value.to_owned(),
    }
}

fn finished(value: &str) -> LogEvent {
    LogEvent::WorkoutFinished {
        name: value.to_owned(),
    }
}

fn split(split: u32) -> LogEvent {
    LogEvent::SplitStarted { split }
}

fn named(value: &str) -> LogEvent {
    LogEvent::WorkoutNamed {
        name: value.to_owned(),
    }
}

// why: the first line is from a live ride with Zwift 1.126; the name runs to the last bracket, whatever it holds.
#[test]
fn the_line_that_names_the_active_workout_gives_its_whole_name() {
    for (line, event) in [
        (
            "INFO LEVEL: [Workouts] WorkoutDatabase::SetActiveWorkout(Short Endurance with Beginner Cadence Intervals)",
            named("Short Endurance with Beginner Cadence Intervals"),
        ),
        (
            "WorkoutDatabase::SetActiveWorkout(Made Up (3 x 8) )\r",
            named("Made Up (3 x 8)"),
        ),
        (
            "WorkoutDatabase::SetActiveWorkout(ERG 120w --> 200w FPS)",
            named("ERG 120w --> 200w FPS"),
        ),
        ("WorkoutDatabase::SetActiveWorkout()", LogEvent::Other),
        ("WorkoutDatabase::SetActiveWorkout(Made Up", LogEvent::Other),
        (
            "WorkoutDatabase::GetActiveWorkout(Made Up)",
            LogEvent::Other,
        ),
    ] {
        assert_eq!(classify(line), event, "{line:?}");
    }
}

#[test]
fn each_workout_line_is_recognised_with_its_values() {
    for (line, event) in [
        ("[Splits] Cycling Split 3 started", split(3)),
        ("Cycling Split 12 started", split(12)),
        ("GAME_StartWorkout hash: 987654321", hash("987654321")),
        (
            "INFO LEVEL: [GameState] Starting Workout. {workoutID: 2325055092, workoutUniqueID: \"f8cab111-bece-4334-969e-f650239e4b80\"}",
            hash("2325055092"),
        ),
        (
            "[ZML] Opening workout file: Workouts/Made Up/a.zwo",
            file("Workouts/Made Up/a.zwo"),
        ),
        ("Trying to skip workout section...", LogEvent::SkipSection),
        ("Finished workout 'Made Up Ride'", finished("Made Up Ride")),
        ("Finished workout 'It's Tuesday'", finished("It's Tuesday")),
        ("PAUSE WORKOUT REQUEST", LogEvent::PauseRequest),
        ("[Phone] RESUME WORKOUT REQUEST", LogEvent::ResumeRequest),
    ] {
        assert_eq!(classify(line), event, "{line:?}");
    }
}

#[test]
fn each_target_and_noise_line_is_recognised() {
    for (line, event) in [
        ("ERG 120w --> 200w", erg(200, ErgSource::Ftms)),
        ("[BLE] ERG 0w --> 95w\r", erg(95, ErgSource::Ftms)),
        (
            "Setting ERG mode to 250 watts",
            erg(250, ErgSource::AntPlus),
        ),
        ("KICKR queuing ERG to 180", erg(180, ErgSource::Kickr)),
        (
            "INFO LEVEL: [ZwiftProtocol] Set ERG (85w)",
            erg(85, ErgSource::Zwift),
        ),
        ("FPS 59.8", LogEvent::Fps),
        ("[Render] avg FPS: 60, min 41", LogEvent::Fps),
    ] {
        assert_eq!(classify(line), event, "{line:?}");
    }
}

#[test]
fn near_misses_and_garbage_are_other() {
    for line in [
        "",
        "   ",
        "[GameState] ZSF_PAIRING_SCREEN -> ZSF_RIDING",
        "Cycling Split started",
        "Cycling Split three started",
        "Cycling Split -1 started",
        "Cycling Split 4 finished",
        "GAME_StartWorkout hash: ",
        "[ZML] Opening workout file: ",
        "ERG 120w --> w",
        "ERG mode enabled",
        "KICKR queuing ERG to lots",
        "Setting ERG mode to 250",
        "pause workout request",
        "\u{0}\u{7f}\u{fffd}",
    ] {
        assert_eq!(classify(line), LogEvent::Other, "{line:?}");
    }
}

#[test]
fn kept_text_is_bounded() {
    let long = "é".repeat(MAX_TEXT_CHARS * 3);
    let event = classify(&format!("[ZML] Opening workout file: {long}"));
    let LogEvent::WorkoutFile { path } = event else {
        panic!("a workout file line, got {event:?}");
    };
    assert_eq!(path.chars().count(), MAX_TEXT_CHARS);
    let event = classify(&format!("Finished workout '{long}'"));
    assert!(
        matches!(event, LogEvent::WorkoutFinished { name } if name.chars().count() == MAX_TEXT_CHARS)
    );
    let event = classify(&format!("WorkoutDatabase::SetActiveWorkout({long})"));
    assert!(
        matches!(event, LogEvent::WorkoutNamed { name } if name.chars().count() == MAX_TEXT_CHARS)
    );
}

#[test]
fn a_made_up_workout_log_reads_as_a_sequence_of_events() {
    let log = [
        "Log Time: 7:58:02 2027-03-14",
        "[7:58:03] [GameState] ZSF_PAIRING_SCREEN -> ZSF_RIDING",
        "    a stray continuation line",
        "[8:01:01] [Workouts] WorkoutDatabase::SetActiveWorkout(Made Up Ride)",
        "[8:01:10] GAME_StartWorkout hash: 1234567890",
        "[8:01:10] [ZML] Opening workout file: Workouts/Made Up/a.zwo",
        "[8:01:11] FPS 59.8",
        "[8:06:11] [Splits] Cycling Split 1 started",
        "[8:06:11] ERG 0w --> 180w",
        "[9:59:59] Trying to skip workout section...",
        "[10:00:00] KICKR queuing ERG to 210",
        "[10:30:00] Finished workout 'Made Up Ride'",
        "@@ garbage ##",
    ];
    let mut clock = LogClock::new(0);
    let events: Vec<(Option<i64>, LogEvent)> = log
        .iter()
        .filter_map(|line| match clock.read(line) {
            LogLine::Stamped { at, rest, .. } => Some((at, classify(rest))),
            LogLine::Start { .. } | LogLine::Continuation(_) => None,
        })
        .filter(|(_, event)| !matches!(event, LogEvent::Fps | LogEvent::Other))
        .collect();
    let at = |hour: i64, minute: i64, second: i64| {
        Some(20_891 * 86_400 + hour * 3600 + minute * 60 + second)
    };
    assert_eq!(
        events,
        [
            (at(8, 1, 1), named("Made Up Ride")),
            (at(8, 1, 10), hash("1234567890")),
            (at(8, 1, 10), file("Workouts/Made Up/a.zwo")),
            (at(8, 6, 11), split(1)),
            (at(8, 6, 11), erg(180, ErgSource::Ftms)),
            (at(9, 59, 59), LogEvent::SkipSection),
            (at(10, 0, 0), erg(210, ErgSource::Kickr)),
            (at(10, 30, 0), finished("Made Up Ride")),
        ]
    );
}
