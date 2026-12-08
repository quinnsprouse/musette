// why: a hash, a workout name or a file path from the log is kept to this many characters, whatever the line holds.
pub const MAX_TEXT_CHARS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErgSource {
    // why: `ERG %dw --> %dw`, from Zwift's code for the standard trainer protocol.
    Ftms,
    // why: `Setting ERG mode to %d watts`, among Zwift's ANT+ messages.
    AntPlus,
    // why: `KICKR queuing ERG to %d`, Wahoo's own protocol.
    Kickr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogEvent {
    SplitStarted { split: u32 },
    WorkoutStarted { hash: String },
    WorkoutFile { path: String },
    SkipSection,
    WorkoutFinished { name: String },
    PauseRequest,
    ResumeRequest,
    ErgTarget { watts: i32, source: ErgSource },
    Fps,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Split,
    WorkoutHash,
    WorkoutFile,
    Skip,
    Finished,
    Pause,
    Resume,
    ErgChange,
    ErgMode,
    KickrErg,
    Fps,
}

struct Pattern {
    before: &'static str,
    after: &'static str,
    shape: Shape,
}

const fn pattern(before: &'static str, after: &'static str, shape: Shape) -> Pattern {
    Pattern {
        before,
        after,
        shape,
    }
}

// why: UNVERIFIED. These come from the text inside Zwift's program, not from a real workout log; edit this table after the probe ride.
// why: a line matches by the text around its one value, anywhere in the line, so a leading tag such as `[Splits] ` does not matter.
// why: the first pattern whose value parses wins, so the ERG change (it also contains "ERG ") follows the other ERG lines, and FPS goes last.
const PATTERNS: [Pattern; 11] = [
    pattern("Cycling Split ", " started", Shape::Split),
    pattern("GAME_StartWorkout hash: ", "", Shape::WorkoutHash),
    pattern("Opening workout file: ", "", Shape::WorkoutFile),
    pattern("Trying to skip workout section", "", Shape::Skip),
    pattern("Finished workout '", "'", Shape::Finished),
    pattern("PAUSE WORKOUT REQUEST", "", Shape::Pause),
    pattern("RESUME WORKOUT REQUEST", "", Shape::Resume),
    pattern("Setting ERG mode to ", " watts", Shape::ErgMode),
    pattern("KICKR queuing ERG to ", "", Shape::KickrErg),
    pattern("ERG ", "w", Shape::ErgChange),
    pattern("FPS", "", Shape::Fps),
];

pub fn classify(text: &str) -> LogEvent {
    let text = text.trim_end();
    PATTERNS
        .iter()
        .find_map(|pattern| matched(pattern, text))
        .unwrap_or(LogEvent::Other)
}

fn matched(pattern: &Pattern, text: &str) -> Option<LogEvent> {
    let (_, tail) = text.split_once(pattern.before)?;
    let value = tail.strip_suffix(pattern.after)?.trim();
    let event = match pattern.shape {
        Shape::Fps => LogEvent::Fps,
        Shape::Split => LogEvent::SplitStarted {
            split: number(value)?,
        },
        Shape::WorkoutHash => LogEvent::WorkoutStarted {
            hash: bounded(nonempty(value)?),
        },
        Shape::WorkoutFile => LogEvent::WorkoutFile {
            path: bounded(nonempty(value)?),
        },
        Shape::Skip => LogEvent::SkipSection,
        Shape::Finished => LogEvent::WorkoutFinished {
            name: bounded(value),
        },
        Shape::Pause => LogEvent::PauseRequest,
        Shape::Resume => LogEvent::ResumeRequest,
        Shape::ErgMode => erg(value, ErgSource::AntPlus)?,
        Shape::KickrErg => erg(value, ErgSource::Kickr)?,
        Shape::ErgChange => {
            let (_, to) = value.split_once("w --> ")?;
            erg(to, ErgSource::Ftms)?
        }
    };
    Some(event)
}

fn erg(value: &str, source: ErgSource) -> Option<LogEvent> {
    Some(LogEvent::ErgTarget {
        watts: number(value)?,
        source,
    })
}

fn number<T: std::str::FromStr>(value: &str) -> Option<T> {
    let digits = value.strip_prefix('-').unwrap_or(value);
    let plain = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
    plain.then(|| value.parse().ok()).flatten()
}

fn nonempty(value: &str) -> Option<&str> {
    (!value.is_empty()).then_some(value)
}

fn bounded(value: &str) -> String {
    value.chars().take(MAX_TEXT_CHARS).collect()
}
