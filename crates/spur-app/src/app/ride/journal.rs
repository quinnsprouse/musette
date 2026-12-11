use crate::log;
use serde::Serialize;
use spur_core::ride::{
    Certainty, Event, LogLine, NumbersOnly, OverlayRequest, Phase, RiderAction, Sensor, Snapshot,
    Trim,
};
use spur_core::zwift_log::{CivilDate, SECONDS_PER_DAY};
use spur_platform::journal::{Journal as File, JournalError};
use std::path::Path;

// why: steps 2 and 6 compare what Musette showed with a recording of Zwift, so the journal is on for live launches until the owner's rides are done; false switches it off.
pub const JOURNAL_ON: bool = true;
// why: a folder of its own beside the preferences, under the app's data folder.
pub const JOURNAL_FOLDER: &str = "rides";
// why: raised when a line's fields change meaning, so an old file is never read with new rules.
pub const JOURNAL_VERSION: u32 = 1;
// why: a stream of bad packets could arrive many times a second; the count is written at most this often.
pub const MALFORMED_EVERY_MS: u64 = 1_000;

// why: the line format, one JSON object per line. Every line has `at_ms` (wall clock, milliseconds since 1970, the same clock as the log stamps and the readings) and `kind`. A reading's `at_ms` is when it arrived and `settled_ms` when the overlay took the snapshot that shows it, which the next frame draws; `changed` says whether the pill changed. `showing` is written whenever the phase, block, whole seconds left or certainty changes. `rider` is every press, `log` every Zwift log line acted on with its own `stamp_s`, and `workout-name`, `workout-hash` and `workout-file` what Zwift logged about the workout, kept out of the clock. `malformed` is the ride's running count of sensor packets that did not decode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Entry {
    Opened {
        version: u32,
    },
    Reading {
        sensor: &'static str,
        value: u32,
        settled_ms: u64,
        changed: bool,
    },
    Dropped {
        sensor: &'static str,
    },
    Target {
        watts: u32,
    },
    Showing {
        phase: &'static str,
        block: Option<usize>,
        blocks: Option<usize>,
        left_s: Option<u64>,
        certainty: &'static str,
    },
    Rider {
        action: &'static str,
    },
    Log {
        line: &'static str,
        stamp_s: u64,
    },
    WorkoutName {
        name: String,
        stamp_s: u64,
    },
    WorkoutHash {
        hash: String,
        stamp_s: u64,
    },
    WorkoutFile {
        name: String,
        stamp_s: u64,
    },
    Zwift {
        running: bool,
    },
    Plan {
        name: Option<String>,
    },
    Overlay {
        hidden: bool,
    },
    Malformed {
        count: u64,
    },
}

// why: when the malformed count reaches the journal: whenever it has changed, and no sooner than MALFORMED_EVERY_MS after the last such line, so a ride that drops packets shows it without flooding the file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MalformedNote {
    count: u64,
    at_ms: Option<u64>,
}

impl MalformedNote {
    pub fn due(&mut self, count: u64, now_ms: u64) -> Option<Entry> {
        let early = self
            .at_ms
            .is_some_and(|at_ms| now_ms < at_ms.saturating_add(MALFORMED_EVERY_MS));
        if count == self.count || early {
            return None;
        }
        *self = MalformedNote {
            count,
            at_ms: Some(now_ms),
        };
        Some(Entry::Malformed { count })
    }
}

#[derive(Serialize)]
struct Line<'a> {
    at_ms: u64,
    #[serde(flatten)]
    entry: &'a Entry,
}

pub fn line(at_ms: u64, entry: &Entry) -> String {
    serde_json::to_string(&Line { at_ms, entry }).unwrap_or_default()
}

pub fn sensor_name(sensor: Sensor) -> &'static str {
    match sensor {
        Sensor::Power => "power",
        Sensor::HeartRate => "heart-rate",
        Sensor::Cadence => "cadence",
    }
}

pub fn action_name(action: RiderAction) -> &'static str {
    match action {
        RiderAction::Start => "start",
        RiderAction::NextBlock => "next-block",
        RiderAction::PreviousBlock => "previous-block",
        RiderAction::Trim(Trim::Ahead) => "trim-ahead",
        RiderAction::Trim(Trim::Behind) => "trim-back",
        RiderAction::Confirm => "confirm",
    }
}

fn log_name(line: LogLine) -> &'static str {
    match line {
        LogLine::WorkoutStarted => "workout-started",
        LogLine::Split { .. } => "split",
        LogLine::Skip => "skip",
        LogLine::PauseRequested => "pause",
        LogLine::ResumeRequested => "resume",
        LogLine::WorkoutFinished => "finished",
        LogLine::TargetSet { .. } => "target",
    }
}

fn certainty_name(certainty: Certainty) -> &'static str {
    match certainty {
        Certainty::Known => "known",
        Certainty::Estimated => "estimated",
        Certainty::Unknown => "unknown",
    }
}

fn phase_name(phase: &Phase) -> &'static str {
    match phase {
        Phase::WaitingForZwift => "waiting-for-zwift",
        Phase::Reconnecting => "reconnecting",
        Phase::Connected => "connected",
        Phase::NumbersOnly(NumbersOnly::NoPlan) => "no-plan",
        Phase::NumbersOnly(NumbersOnly::NotStarted) => "not-started",
        Phase::NumbersOnly(NumbersOnly::CannotFollow { .. }) => "cannot-follow",
        Phase::Workout(_) => "workout",
        Phase::Paused(_) => "paused",
        Phase::Finished(_) => "finished",
        Phase::FreeRide(_) => "free-ride",
    }
}

pub fn showing(snapshot: &Snapshot) -> Entry {
    let view = snapshot.workout();
    Entry::Showing {
        phase: phase_name(&snapshot.phase),
        block: view.map(|view| view.block),
        blocks: view.map(spur_core::ride::WorkoutView::blocks),
        left_s: view.map(|view| view.block_left_shown_s),
        certainty: certainty_name(snapshot.certainty()),
    }
}

// why: what a ride event adds to the journal, on its own time; readings are written by the overlay, which knows when they settled.
pub fn entry_for(event: &Event) -> Option<(u64, Entry)> {
    let entry = match event {
        Event::Reading { .. }
        | Event::Bar { .. }
        | Event::Overlay {
            request: OverlayRequest::Peek,
            ..
        } => return None,
        Event::SensorDropped { sensor, .. } => Entry::Dropped {
            sensor: sensor_name(*sensor),
        },
        Event::PlanChosen { plan, .. } => Entry::Plan {
            name: plan.workout().map(|workout| workout.name().to_string()),
        },
        Event::PlanCleared { .. } => Entry::Plan { name: None },
        Event::Rider { action, .. } => Entry::Rider {
            action: action_name(*action),
        },
        Event::Log { line, stamp_s, .. } => Entry::Log {
            line: log_name(*line),
            stamp_s: *stamp_s,
        },
        Event::TrainerTarget { watts, .. } => Entry::Target { watts: *watts },
        Event::ZwiftConnected { .. } => Entry::Zwift { running: true },
        Event::ZwiftDisconnected { .. } => Entry::Zwift { running: false },
        Event::Overlay { request, .. } => Entry::Overlay {
            hidden: *request == OverlayRequest::Hide,
        },
    };
    Some((event.at_ms(), entry))
}

// why: named by the local time it opened, as `ride-2026-12-07-194817.jsonl`, so the owner finds a ride by its date.
pub fn file_name(now_ms: u64, offset_s: i32) -> String {
    let local = i64::try_from(now_ms / 1_000)
        .unwrap_or(0)
        .saturating_add(i64::from(offset_s));
    let day = i64::from(SECONDS_PER_DAY);
    let seconds = local.rem_euclid(day);
    let date = CivilDate::from_days_since_epoch(local.div_euclid(day));
    let (year, month, of_month) = date.map_or((0, 0, 0), |d| (d.year(), d.month(), d.day()));
    format!(
        "ride-{year:04}-{month:02}-{of_month:02}-{:02}{:02}{:02}.jsonl",
        seconds / 3_600,
        seconds % 3_600 / 60,
        seconds % 60
    )
}

// why: the journal the overlay writes to; a failed line is counted by the file and noted in the log once, never retried.
pub struct Journal {
    file: File,
    told: bool,
}

impl Journal {
    pub fn open(folder: &Path, now_ms: u64, offset_s: i32) -> Result<Journal, JournalError> {
        let file = File::create(folder, &file_name(now_ms, offset_s))?;
        let mut journal = Journal { file, told: false };
        journal.write(
            now_ms,
            &Entry::Opened {
                version: JOURNAL_VERSION,
            },
        );
        Ok(journal)
    }

    pub fn write(&mut self, at_ms: u64, entry: &Entry) {
        if let Err(error) = self.file.write_line(&line(at_ms, entry))
            && !self.told
        {
            self.told = true;
            log::event(
                "journal",
                format_args!(
                    "a line was not written, and later failures are only counted: {error:?}"
                ),
            );
        }
    }

    pub fn failures(&self) -> u64 {
        self.file.failures()
    }
}
