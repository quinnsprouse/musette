use spur_core::ride::{Event, LogLine};
use spur_core::zwift_log::{self, CivilDate, LogClock, LogEvent, LogStart, SECONDS_PER_DAY};
use spur_platform::follow::{Follower, Start};
use std::path::{Path, PathBuf};

// why: where Zwift writes its live log, under the home folder found at run time.
pub const LOG_FOLDER: &str = "Documents/Zwift/Logs";

pub fn log_folder() -> Option<PathBuf> {
    std::env::home_dir().map(|home| home.join(LOG_FOLDER))
}

// why: the log's stamps are local wall time; Rune reads the zone's offset east of UTC, daylight saving included, for the moment given. UTC is the stand-in when the moment is out of range.
pub fn local_offset(now_ms: u64) -> i32 {
    i64::try_from(now_ms).map_or(0, |ms| rune::LocalTime::at(ms).offset)
}

// why: a log line Musette acts on, as a ride event stamped by the line's own second; lines that move nothing are None. A workout's name, hash or file never moves the clock; `note_for` keeps them.
pub fn event_for(event: &LogEvent, stamp_s: i64, arrived_ms: u64) -> Option<Event> {
    let line = match *event {
        LogEvent::SplitStarted { split } => LogLine::Split { number: split },
        LogEvent::WorkoutStarted { .. } => LogLine::WorkoutStarted,
        LogEvent::SkipSection => LogLine::Skip,
        LogEvent::WorkoutFinished { .. } => LogLine::WorkoutFinished,
        LogEvent::PauseRequest => LogLine::PauseRequested,
        LogEvent::ResumeRequest => LogLine::ResumeRequested,
        LogEvent::ErgTarget { watts, .. } => LogLine::TargetSet {
            watts: u32::try_from(watts).ok()?,
        },
        LogEvent::WorkoutNamed { .. }
        | LogEvent::WorkoutFile { .. }
        | LogEvent::Fps
        | LogEvent::Other => return None,
    };
    Some(Event::Log {
        line,
        stamp_s: u64::try_from(stamp_s).ok()?,
        arrived_ms,
    })
}

// why: the longest workout name, hash or file name kept; Zwift's are far shorter, and a longer one is not a name.
pub const MAX_NOTE_CHARS: usize = 128;

// why: what Zwift logged about which workout it started. It never moves the clock; it is journalled, and the name is what the overlay finds the workout by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    WorkoutName { name: String, stamp_s: u64 },
    WorkoutHash { hash: String, stamp_s: u64 },
    WorkoutFile { name: String, stamp_s: u64 },
}

// why: only the file's own name is kept, never the folders above it, which hold the home folder's name.
pub fn note_for(event: &LogEvent, stamp_s: i64) -> Option<Note> {
    let stamp_s = u64::try_from(stamp_s).ok()?;
    let short = |text: &str| text.chars().take(MAX_NOTE_CHARS).collect::<String>();
    match event {
        LogEvent::WorkoutNamed { name } => Some(Note::WorkoutName {
            name: short(name),
            stamp_s,
        }),
        LogEvent::WorkoutStarted { hash } => Some(Note::WorkoutHash {
            hash: short(hash),
            stamp_s,
        }),
        LogEvent::WorkoutFile { path } => {
            let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
            (!name.is_empty()).then(|| Note::WorkoutFile {
                name: short(name),
                stamp_s,
            })
        }
        LogEvent::SplitStarted { .. }
        | LogEvent::SkipSection
        | LogEvent::WorkoutFinished { .. }
        | LogEvent::PauseRequest
        | LogEvent::ResumeRequest
        | LogEvent::ErgTarget { .. }
        | LogEvent::Fps
        | LogEvent::Other => None,
    }
}

// why: what one line told, kept in the log's own order, so the workout Zwift names is chosen before its start line is applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    Note(Note),
    Event(Event),
}

#[derive(Debug, Default)]
pub struct Read {
    pub told: Vec<Told>,
    pub more: bool,
}

// why: Zwift's log, followed and turned into ride events; it lives in the overlay's state so the watch and the fallback poll share one reader.
pub struct LogSource {
    follower: Follower,
    clock: LogClock,
    offset_s: i32,
}

// why: a follower that starts at the end of a file never sees its `Log Time:` line, so the clock starts from the local date and time now, which lines written from here on follow.
fn today(now_ms: u64, offset_s: i32) -> Option<LogStart> {
    let local = i64::try_from(now_ms / 1_000)
        .ok()?
        .checked_add(i64::from(offset_s))?;
    let day = i64::from(SECONDS_PER_DAY);
    let date = CivilDate::from_days_since_epoch(local.div_euclid(day))?;
    let seconds = u32::try_from(local.rem_euclid(day)).ok()?;
    Some(LogStart { date, seconds })
}

impl LogSource {
    // why: from the top only while Zwift runs, so today's ride is read from its start; a log left from an earlier ride is skipped, or it would replay a finished workout.
    pub fn open(folder: &Path, zwift_running: bool, now_ms: u64, offset_s: i32) -> LogSource {
        let start = if zwift_running {
            Start::Top
        } else {
            Start::End
        };
        let mut clock = LogClock::new(offset_s);
        if start == Start::End
            && let Some(today) = today(now_ms, offset_s)
        {
            clock.start(today);
        }
        LogSource {
            follower: Follower::new(folder, start),
            clock,
            offset_s,
        }
    }

    pub fn read(&mut self) -> Read {
        let batch = self.follower.read();
        if batch.restarted {
            self.clock = LogClock::new(self.offset_s);
        }
        let mut read = Read {
            more: batch.more,
            ..Read::default()
        };
        for line in &batch.lines {
            if let zwift_log::LogLine::Stamped {
                at: Some(at), rest, ..
            } = self.clock.read(&line.text)
            {
                let event = zwift_log::classify(rest);
                read.told.extend(note_for(&event, at).map(Told::Note));
                let event = event_for(&event, at, line.read_at_ms);
                read.told.extend(event.map(Told::Event));
            }
        }
        read
    }
}
