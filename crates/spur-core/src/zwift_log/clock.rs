use super::CivilDate;
use super::stamp::{Line, LogStart, SECONDS_PER_DAY, parse_log_time, split_stamp};

// why: lines arrive in order, so a stamp more than half a day from the last one has crossed midnight; a few seconds out of order has not.
const HALF_DAY: i64 = 43_200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLine<'a> {
    Start {
        start: LogStart,
        at: Option<i64>,
    },
    Stamped {
        seconds: u32,
        at: Option<i64>,
        rest: &'a str,
    },
    Continuation(&'a str),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LogClock {
    utc_offset: i64,
    last_local: Option<i64>,
}

impl LogClock {
    // why: the log's stamps are local wall time; the caller passes the zone's offset east of UTC, and 0 gives local epoch seconds.
    pub fn new(utc_offset_seconds: i32) -> LogClock {
        LogClock {
            utc_offset: i64::from(utc_offset_seconds),
            last_local: None,
        }
    }

    pub fn start(&mut self, start: LogStart) -> Option<i64> {
        let midnight = start
            .date
            .days_since_epoch()?
            .checked_mul(i64::from(SECONDS_PER_DAY))?;
        let local = midnight.checked_add(i64::from(start.seconds))?;
        self.last_local = Some(local);
        local.checked_sub(self.utc_offset)
    }

    pub fn place(&mut self, seconds_of_day: u32) -> Option<i64> {
        let last = self.last_local?;
        let day = i64::from(SECONDS_PER_DAY);
        let midnight = last.div_euclid(day).checked_mul(day)?;
        let mut local = midnight.checked_add(i64::from(seconds_of_day))?;
        let step = local.checked_sub(last)?;
        if step < -HALF_DAY {
            local = local.checked_add(day)?;
        } else if step > HALF_DAY {
            local = local.checked_sub(day)?;
        }
        self.last_local = Some(local);
        local.checked_sub(self.utc_offset)
    }

    pub fn date(&self) -> Option<CivilDate> {
        let days = self.last_local?.div_euclid(i64::from(SECONDS_PER_DAY));
        CivilDate::from_days_since_epoch(days)
    }

    pub fn read<'a>(&mut self, line: &'a str) -> LogLine<'a> {
        if let Some(start) = parse_log_time(line) {
            return LogLine::Start {
                start,
                at: self.start(start),
            };
        }
        match split_stamp(line) {
            Line::Stamped { seconds, rest } => LogLine::Stamped {
                seconds,
                at: self.place(seconds),
                rest,
            },
            Line::Continuation(text) => LogLine::Continuation(text),
        }
    }
}
