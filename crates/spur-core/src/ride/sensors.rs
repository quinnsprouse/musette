use super::config::PowerShown;
use std::collections::VecDeque;

// why: provisional; trainers and straps send at least once a second, so two seconds without one is a dropout.
pub const FRESH_MS: u64 = 2_000;
pub const HELD_MS: u64 = 3_000;
pub const THREE_SECOND_MS: u64 = 3_000;
pub const POWER_MEMORY_MS: u64 = 8_000;
pub const MAX_POWER_SAMPLES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shown {
    Fresh(u32),
    Held(u32),
    Missing,
}

impl Shown {
    pub fn value(self) -> Option<u32> {
        match self {
            Shown::Fresh(value) | Shown::Held(value) => Some(value),
            Shown::Missing => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Channel {
    last: Option<(u64, u32)>,
    dropped_at: Option<u64>,
}

impl Channel {
    pub fn record(&mut self, at: u64, value: u32) {
        self.last = Some((at, value));
        self.dropped_at = None;
    }

    pub fn drop_out(&mut self, at: u64) {
        self.dropped_at = Some(at);
    }

    pub fn heard(&self) -> bool {
        self.last.is_some()
    }

    fn stale_from(&self) -> Option<u64> {
        let (at, _) = self.last?;
        let natural = at.saturating_add(FRESH_MS);
        Some(
            self.dropped_at
                .map_or(natural, |drop| drop.max(at).min(natural)),
        )
    }

    pub fn shown_as(&self, now: u64, value: u32) -> Shown {
        let Some(stale) = self.stale_from() else {
            return Shown::Missing;
        };
        if now < stale {
            Shown::Fresh(value)
        } else if now < stale.saturating_add(HELD_MS) {
            Shown::Held(value)
        } else {
            Shown::Missing
        }
    }

    pub fn shown(&self, now: u64) -> Shown {
        self.last
            .map_or(Shown::Missing, |(_, value)| self.shown_as(now, value))
    }

    pub fn deadlines(&self) -> [Option<u64>; 2] {
        let stale = self.stale_from();
        [stale, stale.map(|stale| stale.saturating_add(HELD_MS))]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PowerSample {
    pub at: u64,
    pub instant: u32,
    pub three_second: u32,
}

impl PowerSample {
    pub fn watts(self, shown: PowerShown) -> u32 {
        match shown {
            PowerShown::Instant => self.instant,
            PowerShown::ThreeSecond => self.three_second,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PowerChannel {
    pub channel: Channel,
    samples: VecDeque<PowerSample>,
}

impl PowerChannel {
    pub fn record(&mut self, at: u64, watts: u32) {
        self.channel.record(at, watts);
        let window_start = at.saturating_sub(THREE_SECOND_MS);
        let (sum, count) = self
            .samples
            .iter()
            .filter(|sample| sample.at > window_start)
            .fold((u64::from(watts), 1_u64), |(sum, count), sample| {
                (
                    sum.saturating_add(u64::from(sample.instant)),
                    count.saturating_add(1),
                )
            });
        let mean = sum
            .saturating_add(count / 2)
            .checked_div(count)
            .unwrap_or(0);
        self.samples.push_back(PowerSample {
            at,
            instant: watts,
            three_second: u32::try_from(mean).unwrap_or(u32::MAX),
        });
        let forget_before = at.saturating_sub(POWER_MEMORY_MS);
        while self.samples.len() > MAX_POWER_SAMPLES
            || self
                .samples
                .front()
                .is_some_and(|sample| sample.at < forget_before)
        {
            self.samples.pop_front();
        }
    }

    pub fn latest(&self) -> Option<PowerSample> {
        self.samples.back().copied()
    }

    pub fn samples_newest_first(&self) -> impl Iterator<Item = &PowerSample> {
        self.samples.iter().rev()
    }

    pub fn shown(&self, now: u64, shown: PowerShown) -> Shown {
        self.latest().map_or(Shown::Missing, |sample| {
            self.channel.shown_as(now, sample.watts(shown))
        })
    }
}
