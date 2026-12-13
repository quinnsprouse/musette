mod profile;
pub use profile::{Block, Profile};

// why: coordinates are fractions of the game window, measured from the upper left. The live number, requested watts and the rider's four configurable metrics can all use the same unit.
#[derive(Clone, Copy, Debug)]
pub struct Label<'a> {
    pub text: &'a str,
    pub center_x: f64,
    pub center_y: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Instruction {
    WarmUp,
    CoolDown,
    #[default]
    Interval,
}

// why: one observed interval, never a synthetic workout or a trainer command. A paused HUD replaces the large live number with words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    pub instruction: Instruction,
    pub paused: bool,
    pub left_s: u32,
    pub target_watts: u32,
    pub power: Option<u32>,
    pub workout_left_s: Option<u32>,
    pub profile: Option<Profile>,
}

const MAX_WATTS: u32 = 3_000;
const MAX_SECONDS: u32 = 24 * 60 * 60;
const MAX_LABELS: usize = 96;
const MAX_TEXT_BYTES: usize = 96;

fn digits(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn watts(text: &str) -> Option<u32> {
    // why: Vision often reads the small W next to the large digits as a won sign.
    let value = text.strip_suffix(['w', 'W', '₩'])?;
    digits(value.trim_end()).filter(|watts| *watts <= MAX_WATTS)
}

fn seconds(text: &str) -> Option<u32> {
    let text = text.trim();
    if let Some(number) = text
        .strip_suffix("sec")
        .or_else(|| text.strip_suffix("sed"))
        .or_else(|| text.strip_suffix('s'))
    {
        return digits(number.trim_end()).filter(|seconds| *seconds < 60);
    }
    let (minutes, seconds) = text.rsplit_once(':')?;
    let (hours, minutes) = match minutes.split_once(':') {
        Some((hours, rest)) if rest.len() == 2 => {
            (digits(hours)?, digits(rest).filter(|m| *m < 60)?)
        }
        None if minutes.len() <= 3 => (0, digits(minutes)?),
        _ => return None,
    };
    if seconds.len() != 2 {
        return None;
    }
    let seconds = digits(seconds).filter(|s| *s < 60)?;
    let total = hours
        .checked_mul(60)?
        .checked_add(minutes)?
        .checked_mul(60)?
        .checked_add(seconds)?;
    (total <= MAX_SECONDS).then_some(total)
}

fn unique<T>(mut values: impl Iterator<Item = T>) -> Option<T> {
    let value = values.next()?;
    values.next().is_none().then_some(value)
}

// why: require a target and a distinct, adjacent countdown. The top ribbon's elapsed time, left list, distant riders and right-hand averages are outside these regions. Never infer watts from a side field, even if it has a lightning bolt.
pub fn read<'a>(labels: impl IntoIterator<Item = Label<'a>>) -> Option<Interval> {
    let labels: Vec<_> = labels
        .into_iter()
        .take(MAX_LABELS)
        .filter(|label| label.text.len() <= MAX_TEXT_BYTES && label.height > 0.0)
        .collect();
    let (target, target_watts) = unique(labels.iter().filter_map(|label| {
        if !((0.30..=0.445).contains(&label.center_x)
            && (0.09..=0.30).contains(&label.center_y)
            && (0.010..=0.085).contains(&label.height))
        {
            return None;
        }
        Some((label, watts(label.text.trim())?))
    }))?;
    let (timer, left_s) = unique(labels.iter().filter_map(|label| {
        if !(0.485..=0.652).contains(&label.center_x)
            || !(0.005..=0.091).contains(&(target.center_y - label.center_y))
            || label.height > 0.058
        {
            return None;
        }
        Some((label, seconds(&label.text.to_ascii_lowercase())?))
    }))?;
    let central = || {
        labels.iter().filter(|label| {
            (0.447..=0.591).contains(&label.center_x)
                && label.center_y > timer.center_y
                && (label.center_y - target.center_y).abs() < 0.085
        })
    };
    let paused = central().any(|label| {
        let text = label.text.trim();
        text.eq_ignore_ascii_case("paused") || text.eq_ignore_ascii_case("workout paused")
    });
    let power = if paused {
        None
    } else {
        unique(central().filter_map(|label| {
            if label.height < 0.046 || label.height < target.height * 1.42 {
                return None;
            }
            watts(label.text.trim())
        }))
    };
    let instruction = instruction(&labels, target);
    Some(Interval {
        profile: profile::read(&labels, target, instruction, target_watts, left_s),
        instruction,
        paused,
        left_s,
        target_watts,
        power,
        workout_left_s: remaining(&labels, target.center_y, left_s),
    })
}

fn instruction(labels: &[Label<'_>], target: &Label<'_>) -> Instruction {
    labels
        .iter()
        .find_map(|label| {
            if (label.center_x - target.center_x).abs() > 0.055
                || !(0.0..=0.075).contains(&(target.center_y - label.center_y))
            {
                return None;
            }
            match label.text.trim().to_ascii_lowercase().as_str() {
                "warm up" | "warmup" => Some(Instruction::WarmUp),
                "cool down" | "cooldown" => Some(Instruction::CoolDown),
                _ => None,
            }
        })
        .unwrap_or_default()
}

fn remaining(labels: &[Label<'_>], target_y: f64, left_s: u32) -> Option<u32> {
    unique(labels.iter().filter_map(|label| {
        if label.center_x > 0.27 || label.center_y > target_y {
            return None;
        }
        let text = label.text.trim().to_ascii_lowercase();
        seconds(text.strip_prefix("finish in ")?).filter(|total| *total >= left_s)
    }))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowState {
    #[default]
    Unavailable,
    Off,
    On,
    Permission,
    NoWindow,
    NoInterval,
    Failed,
}

impl WindowState {
    pub fn enabled(self) -> bool {
        matches!(
            self,
            Self::On | Self::NoWindow | Self::NoInterval | Self::Failed
        )
    }
}
