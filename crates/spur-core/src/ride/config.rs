use crate::zone::{Ftp, HrZones};

// why: the plan expects a few tenths of a second; the probe ride measures the real spread and the owner approves it.
pub const PROVISIONAL_EARLY_MARGIN_MS: u64 = 300;

// why: Zwift's stop rule is unmeasured (its program names an auto-pause time and a minimum power, values unknown); these wait for the probe ride.
pub const PROVISIONAL_STOP_WATTS: u32 = 10;
pub const PROVISIONAL_STOP_HOLD_AFTER_MS: u64 = 3_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    Up,
    Down,
}

impl Rounding {
    pub fn seconds(self, ms: u64) -> u64 {
        match self {
            Rounding::Up => ms.saturating_add(999) / 1_000,
            Rounding::Down => ms / 1_000,
        }
    }

    // why: how long until the shown whole second changes, counting down from `ms`.
    pub fn ms_to_next_tick(self, ms: u64) -> Option<u64> {
        let shown = self.seconds(ms);
        match self {
            Rounding::Up => (shown > 0)
                .then(|| ms.saturating_sub(shown.saturating_sub(1).saturating_mul(1_000))),
            Rounding::Down => Some(
                ms.saturating_sub(shown.saturating_mul(1_000))
                    .saturating_add(1),
            )
            .filter(|step| *step <= ms),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerShown {
    Instant,
    ThreeSecond,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldFrom {
    FirstLowReading,
    Deadline,
}

// why: the release is always back-dated to the first reading above the threshold, so a restart is never late.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restart {
    FirstReadingAbove,
    AboveFor { ms: u64 },
}

impl Restart {
    pub fn after_ms(self) -> u64 {
        match self {
            Restart::FirstReadingAbove => 0,
            Restart::AboveFor { ms } => ms,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StopRule {
    pub stopped_at_or_below_watts: u32,
    pub hold_after_ms: u64,
    pub hold_from: HoldFrom,
    pub restart: Restart,
}

impl StopRule {
    pub const PROVISIONAL: StopRule = StopRule {
        stopped_at_or_below_watts: PROVISIONAL_STOP_WATTS,
        hold_after_ms: PROVISIONAL_STOP_HOLD_AFTER_MS,
        hold_from: HoldFrom::Deadline,
        restart: Restart::FirstReadingAbove,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub ftp: Ftp,
    // why: true when the rider has not set an FTP of their own. `ftp` is then only where the ride starts from, and the targets Zwift sets replace it (`Ride::ftp`).
    pub learn_ftp: bool,
    pub early_margin_ms: u64,
    pub rounding: Rounding,
    pub power_shown: PowerShown,
    pub stop: Option<StopRule>,
    pub auto_open_bar: bool,
    pub nudge: bool,
    pub heart_zones: Option<HrZones>,
}

impl Config {
    // why: pedalling after the finish is judged by the stop rule's threshold, or the provisional one when the rule is off.
    pub fn moving_above_watts(&self) -> u32 {
        self.stop.map_or(PROVISIONAL_STOP_WATTS, |rule| {
            rule.stopped_at_or_below_watts
        })
    }
}

// why: rounding down until the probe ride reads Zwift's own, because showing one second less is ahead, never behind.
impl Default for Config {
    fn default() -> Config {
        Config {
            ftp: Ftp::default(),
            learn_ftp: false,
            early_margin_ms: PROVISIONAL_EARLY_MARGIN_MS,
            rounding: Rounding::Down,
            power_shown: PowerShown::Instant,
            stop: Some(StopRule::PROVISIONAL),
            auto_open_bar: true,
            nudge: true,
            heart_zones: None,
        }
    }
}
