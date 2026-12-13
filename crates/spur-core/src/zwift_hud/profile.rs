use super::{Instruction, Label, digits, seconds, unique, watts};
use crate::workout::{MAX_BLOCK_SECONDS, MAX_BLOCKS};

// why: Zwift scrolls a short list as the workout progresses. A partial list never enters the workout library, drives the clock or supplies an unseen block.
const MAX_VISIBLE: usize = 15;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub seconds: u16,
    pub watts: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    bars: [Block; MAX_VISIBLE],
    pub current: usize,
    pub position: Option<(u16, u16)>,
}

impl Profile {
    pub fn blocks(&self) -> impl Iterator<Item = Block> + '_ {
        self.bars.iter().copied().take_while(|b| b.seconds > 0)
    }
}

#[derive(Clone, Copy)]
struct Row {
    center: f64,
    height: f64,
    seconds: u16,
    watts: Option<u16>,
    kind: Instruction,
}

fn duration(text: &str) -> Option<u16> {
    let value = if let Some(minutes) = text.strip_suffix("min") {
        digits(minutes)?.checked_mul(60)?
    } else {
        seconds(text)?
    };
    (1..=MAX_BLOCK_SECONDS)
        .contains(&value)
        .then_some(u16::try_from(value).ok()?)
}

// why: the centre panel repeats the current duration. A partially legible warmup in the list can use this value without guessing which digit was lost.
fn prescribed(labels: &[Label<'_>], target: &Label<'_>) -> Option<u16> {
    unique(labels.iter().filter_map(|label| {
        if (label.center_x - target.center_x).abs() > 0.055
            || !(0.005..=0.080).contains(&(label.center_y - target.center_y))
        {
            return None;
        }
        let text = label
            .text
            .split_whitespace()
            .collect::<String>()
            .to_ascii_lowercase();
        duration(text.strip_prefix("for")?)
    }))
}

fn parse(label: &Label<'_>, active: Instruction, prescribed: Option<u16>) -> Option<Row> {
    if !(0.04..=0.225).contains(&label.center_x)
        || !(0.05..=0.77).contains(&label.center_y)
        || !(0.007..=0.055).contains(&label.height)
    {
        return None;
    }
    let text = label
        .text
        .split_whitespace()
        .collect::<String>()
        .to_ascii_lowercase();
    let text = text.trim_end_matches('.');
    let (length, target, kind) = if let Some((length, value)) = text.split_once('@') {
        (
            length,
            Some(u16::try_from(watts(value)?).ok()?),
            Instruction::Interval,
        )
    } else if let Some(length) = text.strip_suffix("warmup") {
        (length, None, Instruction::WarmUp)
    } else {
        (text.strip_suffix("cooldown")?, None, Instruction::CoolDown)
    };
    Some(Row {
        center: label.center_y,
        height: label.height,
        seconds: duration(length).or_else(|| {
            if kind == active && target.is_none() {
                prescribed
            } else {
                None
            }
        })?,
        watts: target,
        kind,
    })
}

fn median(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut values: Vec<_> = values.collect();
    values.sort_by(f64::total_cmp);
    values.get(values.len().saturating_sub(1) / 2).copied()
}

fn spacing(rows: &[Row]) -> Option<f64> {
    median(rows.windows(2).filter_map(|pair| {
        let [a, b] = pair else { return None };
        let gap = b.center - a.center;
        (0.010..=0.045).contains(&gap).then_some(gap)
    }))
}

// why: the selected row is larger with extra space on either side. Watts alone often match several recoveries. Require its duration to fit the live countdown as well.
fn selected(rows: &[Row], pitch: f64, kind: Instruction, target: u16, left: u32) -> Option<usize> {
    let typical = median(rows.iter().map(|row| row.height))?;
    unique(rows.iter().enumerate().filter_map(|(i, row)| {
        let before = i.checked_sub(1).and_then(|n| rows.get(n));
        let after = rows.get(i.saturating_add(1));
        let separated = |other: &Row| (row.center - other.center).abs() > pitch * 1.20;
        (row.kind == kind
            && row.watts.is_none_or(|watts| watts == target)
            && u32::from(row.seconds) >= left
            && row.height > typical * 1.10
            && before.is_none_or(separated)
            && after.is_none_or(separated))
        .then_some(i)
    }))
}

// why: stars count successful efforts. Show an ordinal only when counting backwards from the total, the overflow and every visible future row corroborates it.
fn position(labels: &[Label<'_>], last: f64, future: usize, pitch: f64) -> Option<(u16, u16)> {
    let footer = || {
        labels
            .iter()
            .filter(|l| l.center_x < 0.24 && l.center_y > last)
    };
    let (earned, total, y) = unique(footer().filter_map(|l| {
        let (a, b) = l.text.trim().split_once('/')?;
        let a = a.trim_start_matches(|c: char| !c.is_ascii_digit());
        Some((digits(a.trim())?, digits(b.trim())?, l.center_y))
    }))?;
    let spill = unique(footer().filter_map(|l| {
        let text = l.text.trim().strip_prefix('+')?.strip_suffix("more")?;
        Some((digits(text.trim())?, l.center_y))
    }));
    let more = match spill {
        Some((n, at)) if at < y && at - last < pitch * 1.55 => n,
        None if y - last < pitch * 1.60 => 0,
        _ => return None,
    };
    let number = total
        .checked_sub(more)?
        .checked_sub(u32::try_from(future).ok()?)?;
    if number != earned.checked_add(1)? || usize::try_from(total).ok()? > MAX_BLOCKS {
        return None;
    }
    Some((u16::try_from(number).ok()?, u16::try_from(total).ok()?))
}

// why: stop at a gap, compound repeat or unreadable row. Connecting across it would put the wrong effort immediately after the current one.
fn span(rows: &[Row], current: usize, pitch: f64) -> Option<(usize, usize)> {
    let adjacent = |i: usize| {
        let j = i.saturating_add(1);
        let (Some(a), Some(b)) = (rows.get(i), rows.get(j)) else {
            return false;
        };
        if (i != current && a.watts.is_none()) || (j != current && b.watts.is_none()) {
            return false;
        }
        let gap = (b.center - a.center) / pitch;
        if i == current || j == current {
            (1.20..=2.05).contains(&gap)
        } else {
            (0.65..=1.40).contains(&gap)
        }
    };
    let mut first = current;
    while first > 0 && adjacent(first.saturating_sub(1)) {
        first = first.saturating_sub(1);
    }
    let mut last = current;
    while adjacent(last) {
        last = last.saturating_add(1);
    }
    (first != last).then_some((first, last))
}

pub(super) fn read(
    labels: &[Label<'_>],
    target_label: &Label<'_>,
    kind: Instruction,
    watts: u32,
    left: u32,
) -> Option<Profile> {
    let target = u16::try_from(watts).ok()?;
    let prescribed = prescribed(labels, target_label);
    let mut rows: Vec<_> = labels
        .iter()
        .filter_map(|label| parse(label, kind, prescribed))
        .collect();
    rows.sort_by(|a, b| a.center.total_cmp(&b.center));
    // why: a short list may have no pair of ordinary neighbours. Its smaller text still gives an upper bound on the normal row pitch.
    let mut pitch = spacing(&rows)?;
    if rows.len() < 5 {
        pitch = pitch.min(median(rows.iter().map(|row| row.height))? * 1.25);
    }
    let at = selected(&rows, pitch, kind, target, left)?;
    if prescribed.is_some_and(|seconds| seconds != rows.get(at).map_or(0, |row| row.seconds)) {
        return None;
    }
    let (first, last) = span(&rows, at, pitch)?;
    let start = first.max(
        at.saturating_sub(MAX_VISIBLE / 2)
            .min(last.saturating_add(1).saturating_sub(MAX_VISIBLE)),
    );
    let mut profile = Profile {
        current: at.checked_sub(start)?,
        ..Profile::default()
    };
    let mut count = 0usize;
    for (i, row) in rows.get(start..=last)?.iter().enumerate().take(MAX_VISIBLE) {
        *profile.bars.get_mut(i)? = Block {
            seconds: row.seconds,
            watts: row.watts.unwrap_or(target),
        };
        count = count.saturating_add(1);
    }
    if count < 2 || profile.current >= count {
        return None;
    }
    if last.checked_add(1)? == rows.len() {
        profile.position = position(labels, rows.get(last)?.center, last.checked_sub(at)?, pitch)
            .filter(|(number, _)| usize::from(*number) > at);
    }
    Some(profile)
}
