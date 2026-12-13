use super::{Block, MAX_BLOCKS, Workout};

// why: course points are absolute seconds and whole percentages of FTP. The same second may appear twice, once on either side of a change. Rounding each duration instead would move all later changes.
const MAX_TEXT: usize = 32 * 1024;
const MAX_POINTS: usize = MAX_BLOCKS * 2 + 2;

#[derive(Clone, Copy, Eq, PartialEq, PartialOrd, Ord)]
struct Time {
    seconds: u32,
    fraction: u64,
}

const SCALE: u64 = 1_000_000_000_000_000;

impl Time {
    fn parse(s: &str) -> Option<Self> {
        let (whole, digits) = s.split_once('.').unwrap_or((s, ""));
        if digits.len() > 15 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let divisor = 10_u64.checked_pow(u32::try_from(digits.len()).ok()?)?;
        let fraction = if digits.is_empty() {
            0
        } else {
            digits
                .parse::<u64>()
                .ok()?
                .checked_mul(SCALE.checked_div(divisor)?)?
        };
        Some(Self {
            seconds: whole.parse().ok()?,
            fraction,
        })
    }

    fn rounded(self) -> Option<u32> {
        self.seconds
            .checked_add(u32::from(self.fraction >= SCALE / 2))
    }
}

fn point(text: &str) -> Option<(Time, u32)> {
    let (at, percent) = text.split_once(',')?;
    let target = percent.parse::<u32>().ok()?.checked_mul(10)?;
    (target > 0 && target <= super::MAX_TARGET_PERMILLE).then_some((Time::parse(at)?, target))
}

// why: a segment can be level or sloping. A vertical edge sets the next start power and takes no time. Ignore ambiguous or incomplete rides, including tests with free or zero-power segments.
pub fn trainerroad_workout(name: &str, duration_ms: u64, points: &str) -> Option<Workout> {
    if name.trim().is_empty() || points.len() > MAX_TEXT {
        return None;
    }
    let mut values = points.split(';');
    let (mut start, mut from) = point(values.next()?)?;
    if start.seconds != 0 || start.fraction != 0 {
        return None;
    }
    let mut blocks = Vec::new();
    let mut vertical = false;
    for (index, pair) in values.enumerate() {
        if index >= MAX_POINTS.saturating_sub(1) {
            return None;
        }
        let (end, to) = point(pair)?;
        if end < start || (end == start && vertical) {
            return None;
        }
        vertical = end == start;
        if !vertical {
            let seconds = end.rounded()?.checked_sub(start.rounded()?)?;
            if seconds == 0 || blocks.len() >= MAX_BLOCKS {
                return None;
            }
            let mut block = if from == to {
                Block::steady(seconds, from)
            } else {
                Block::ramp(seconds, from, to)
            };
            block.target.as_mut()?.whole_watts = true;
            blocks.push(block);
        }
        (start, from) = (end, to);
    }
    if vertical || start.fraction != 0 {
        return None;
    }
    let workout = Workout::new(name, blocks).ok()?;
    (workout.total_ms() == duration_ms).then_some(workout)
}
