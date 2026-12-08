use super::clock::Hold;
use super::config::{HoldFrom, StopRule};

// why: power alone decides a stop; cadence from a crank goes stale for seconds after the pedals stop and would make every stop late.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct StopTracker {
    low_since: Option<u64>,
    above_since: Option<u64>,
}

impl StopTracker {
    fn deadline(&self, rule: &StopRule) -> Option<u64> {
        self.low_since
            .map(|low| low.saturating_add(rule.hold_after_ms))
    }

    fn release(&self, rule: &StopRule) -> Option<u64> {
        self.above_since
            .map(|above| above.saturating_add(rule.restart.after_ms()))
    }

    // why: a hold's end is known only once the restart rule is met, and it is then back-dated to the first reading above.
    pub fn hold(&self, rule: &StopRule, now: u64) -> Option<Hold> {
        let low = self.low_since?;
        let deadline = self.deadline(rule)?;
        if now < deadline {
            return None;
        }
        let start = match rule.hold_from {
            HoldFrom::FirstLowReading => low,
            HoldFrom::Deadline => deadline,
        };
        let released = self.release(rule).is_some_and(|release| now >= release);
        let end = self.above_since.filter(|_| released);
        Some(Hold { start, end })
    }

    // why: returns a hold that has ended, for the clock to fold in before the tracker forgets it.
    pub fn reading(&mut self, rule: &StopRule, watts: u32, at: u64) -> Option<Hold> {
        let ended = self.ended(rule, at);
        if watts <= rule.stopped_at_or_below_watts {
            self.low_since.get_or_insert(at);
            self.above_since = None;
            return ended;
        }
        let Some(deadline) = self.deadline(rule) else {
            return ended;
        };
        if at < deadline {
            self.low_since = None;
            return ended;
        }
        self.above_since.get_or_insert(at);
        self.ended(rule, at).or(ended)
    }

    pub fn ended(&mut self, rule: &StopRule, now: u64) -> Option<Hold> {
        let hold = self.hold(rule, now).filter(|hold| !hold.is_open())?;
        *self = StopTracker::default();
        Some(hold)
    }

    pub fn deadlines(&self, rule: &StopRule) -> [Option<u64>; 2] {
        [self.deadline(rule), self.release(rule)]
    }
}
