use std::fmt;

// why: shown in place of a reading the sensor has not sent; callers ask for it by name so every view shows the same mark.
pub const MISSING: &str = "–";

// why: from this many seconds (100 minutes) a time reads as hours and minutes, because "100:00" is too wide for the pill.
pub const HOURS_FROM_SECONDS: u64 = 6000;

const MINUTES_PER_DAY: u16 = 1440;
const MINUTES_PER_HALF_DAY: u16 = 720;

// why: how Zwift rounds its countdown is not yet known, and rounding the other way puts the two a full second apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rounding {
    Up,
    // why: until the probe ride settles it, rounding down can only show less time left than Zwift, never more, so it never trails.
    #[default]
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockParts {
    MinutesSeconds { minutes: u64, seconds: u8 },
    HoursMinutes { hours: u64, minutes: u8 },
}

impl fmt::Display for ClockParts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            ClockParts::MinutesSeconds { minutes, seconds } => write!(f, "{minutes}:{seconds:02}"),
            ClockParts::HoursMinutes { hours, minutes } => write!(f, "{hours}h {minutes}m"),
        }
    }
}

pub fn whole_seconds(millis: u64, rounding: Rounding) -> u64 {
    let seconds = millis / 1000;
    match rounding {
        Rounding::Down => seconds,
        Rounding::Up if millis.is_multiple_of(1000) => seconds,
        Rounding::Up => seconds.saturating_add(1),
    }
}

pub fn clock_parts(seconds: u64) -> ClockParts {
    if seconds < HOURS_FROM_SECONDS {
        ClockParts::MinutesSeconds {
            minutes: seconds / 60,
            seconds: below_sixty(seconds % 60),
        }
    } else {
        ClockParts::HoursMinutes {
            hours: seconds / 3600,
            minutes: below_sixty(seconds % 3600 / 60),
        }
    }
}

fn below_sixty(value: u64) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

pub fn clock(seconds: u64) -> String {
    clock_parts(seconds).to_string()
}

pub fn time_left(seconds: u64) -> String {
    format!("{} left", clock_parts(seconds))
}

// why: a workout can end after midnight, so minutes past the end of the day wrap round to the next morning.
fn twelve_hour(minutes_of_day: u16) -> (u16, u16, &'static str) {
    let minutes = minutes_of_day % MINUTES_PER_DAY;
    let suffix = if minutes < MINUTES_PER_HALF_DAY {
        "am"
    } else {
        "pm"
    };
    let hour = match minutes / 60 % 12 {
        0 => 12,
        hour => hour,
    };
    (hour, minutes % 60, suffix)
}

pub fn clock_of_day(minutes_of_day: u16) -> String {
    let (hour, minute, suffix) = twelve_hour(minutes_of_day);
    format!("{hour}:{minute:02} {suffix}")
}

// why: the same time with no am or pm, for a line with no room for it: a time a few hours off at most is not mistaken for the other half of the day.
pub fn clock_of_day_short(minutes_of_day: u16) -> String {
    let (hour, minute, _) = twelve_hour(minutes_of_day);
    format!("{hour}:{minute:02}")
}

pub fn watts(value: Option<i32>) -> String {
    value.map_or_else(|| MISSING.to_owned(), |watts| watts.to_string())
}
