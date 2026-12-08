use super::CivilDate;

pub const SECONDS_PER_DAY: u32 = 86_400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line<'a> {
    Stamped { seconds: u32, rest: &'a str },
    // why: a line without a stamp continues the one before it, such as the tail of a multi-line message.
    Continuation(&'a str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogStart {
    pub date: CivilDate,
    pub seconds: u32,
}

const LOG_TIME: &str = "Log Time: ";

pub fn split_stamp(line: &str) -> Line<'_> {
    stamped(line).unwrap_or(Line::Continuation(line))
}

fn stamped(line: &str) -> Option<Line<'_>> {
    let (inside, rest) = line.strip_prefix('[')?.split_once(']')?;
    let seconds = clock_seconds(inside)?;
    let rest = rest.strip_prefix(' ').unwrap_or(rest);
    Some(Line::Stamped { seconds, rest })
}

// why: Zwift writes `%d:%02d:%02d`, so the hour has one digit before 10 a.m. and two after.
fn clock_seconds(text: &str) -> Option<u32> {
    let mut parts = text.split(':');
    let hour = digits(parts.next()?, 1, 2)?;
    let minute = digits(parts.next()?, 2, 2)?;
    let second = digits(parts.next()?, 2, 2)?;
    if parts.next().is_some() || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    hour.checked_mul(3600)?
        .checked_add(minute.checked_mul(60)?)?
        .checked_add(second)
}

fn digits(text: &str, min: usize, max: usize) -> Option<u32> {
    let fits = (min..=max).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit());
    fits.then(|| text.parse().ok()).flatten()
}

// why: the top line is `Log Time: %d:%02d:%02d %d-%02d-%02d`; it may or may not carry a stamp of its own.
pub fn parse_log_time(line: &str) -> Option<LogStart> {
    let rest = match split_stamp(line) {
        Line::Stamped { rest, .. } | Line::Continuation(rest) => rest,
    };
    let (time, date) = rest.strip_prefix(LOG_TIME)?.trim_end().split_once(' ')?;
    let seconds = clock_seconds(time)?;
    let mut parts = date.split('-');
    let year = digits(parts.next()?, 4, 4)?;
    let month = digits(parts.next()?, 2, 2)?;
    let day = digits(parts.next()?, 2, 2)?;
    if parts.next().is_some() {
        return None;
    }
    let date = CivilDate::new(
        u16::try_from(year).ok()?,
        u8::try_from(month).ok()?,
        u8::try_from(day).ok()?,
    )?;
    Some(LogStart { date, seconds })
}
