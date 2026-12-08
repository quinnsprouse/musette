use crate::zone::PowerZone;

// why: a short surge must not make the free-ride icon flicker.
pub const EFFORT_SETTLE_MS: u64 = 5_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct EffortTracker {
    shown: Option<PowerZone>,
    candidate: Option<(PowerZone, u64)>,
}

impl EffortTracker {
    pub fn settle(&mut self, now: u64) {
        if let Some((zone, since)) = self.candidate
            && now >= since.saturating_add(EFFORT_SETTLE_MS)
        {
            self.shown = Some(zone);
            self.candidate = None;
        }
    }

    pub fn observe(&mut self, zone: PowerZone, at: u64) {
        self.settle(at);
        if self.shown.is_none_or(|shown| shown == zone) {
            self.shown = Some(zone);
            self.candidate = None;
        } else if self.candidate.is_none_or(|(waiting, _)| waiting != zone) {
            self.candidate = Some((zone, at));
        }
    }

    pub fn shown(&self) -> Option<PowerZone> {
        self.shown
    }

    pub fn deadline(&self) -> Option<u64> {
        self.candidate
            .map(|(_, since)| since.saturating_add(EFFORT_SETTLE_MS))
    }
}
