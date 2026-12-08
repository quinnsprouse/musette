use super::event::{PerSensor, Sensor};
use std::sync::Arc;

// why: a gap longer than the dash delay is a dropout, so it is not counted as riding at the last value.
pub const MAX_GAP_MS: u64 = 3_000;
const MICROJOULES_PER_KILOJOULE: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Accum {
    last: Option<(u64, u32)>,
    weighted: u64,
    counted_ms: u64,
}

impl Accum {
    fn add(&mut self, at: u64, value: u32) -> Option<(u64, u32)> {
        let step = self.last.map(|(then, before)| {
            let span = at.saturating_sub(then).min(MAX_GAP_MS);
            (span, before)
        });
        if let Some((span, before)) = step {
            let part = u64::from(before).saturating_mul(span);
            self.weighted = self.weighted.saturating_add(part);
            self.counted_ms = self.counted_ms.saturating_add(span);
        }
        self.last = Some((at, value));
        step
    }

    fn average(&self) -> Option<u32> {
        let half = self.counted_ms / 2;
        let mean = self
            .weighted
            .saturating_add(half)
            .checked_div(self.counted_ms)?;
        u32::try_from(mean).ok()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Totals {
    each: PerSensor<Accum>,
    ridden_ms: u64,
}

impl Totals {
    pub fn reading(&mut self, sensor: Sensor, at: u64, value: u32, moving_above: u32) {
        let step = self.each.get_mut(sensor).add(at, value);
        if let (Sensor::Power, Some((span, before))) = (sensor, step)
            && before > moving_above
        {
            self.ridden_ms = self.ridden_ms.saturating_add(span);
        }
    }

    pub fn drop_out(&mut self, sensor: Sensor) {
        self.each.get_mut(sensor).last = None;
    }

    // why: counts the stretch since the last power reading too, so time ridden runs between readings.
    pub fn ridden_at(&self, now: u64, moving_above: u32) -> u64 {
        let open = self
            .open_since(moving_above)
            .map_or(0, |then| now.saturating_sub(then).min(MAX_GAP_MS));
        self.ridden_ms.saturating_add(open)
    }

    pub fn open_since(&self, moving_above: u32) -> Option<u64> {
        self.each
            .power
            .last
            .filter(|(_, watts)| *watts > moving_above)
            .map(|(then, _)| then)
    }

    pub fn average_power(&self) -> Option<u32> {
        self.each.power.average()
    }

    pub fn kilojoules(&self) -> u32 {
        u32::try_from(self.each.power.weighted / MICROJOULES_PER_KILOJOULE).unwrap_or(u32::MAX)
    }

    pub fn summary(&self, name: Arc<str>, blocks_done: usize, blocks: usize) -> Summary {
        Summary {
            name,
            average_power: self.each.power.average(),
            average_heart_rate: self.each.heart_rate.average(),
            average_cadence: self.each.cadence.average(),
            ridden_ms: self.ridden_ms,
            blocks_done,
            blocks,
            kilojoules: self.kilojoules(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub name: Arc<str>,
    pub average_power: Option<u32>,
    pub average_heart_rate: Option<u32>,
    pub average_cadence: Option<u32>,
    pub ridden_ms: u64,
    pub blocks_done: usize,
    pub blocks: usize,
    pub kilojoules: u32,
}
