use super::event::Trim;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Certainty {
    Known,
    Estimated,
    Unknown,
}

// why: a span the workout clock stood still; an open one has no end yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hold {
    pub start: u64,
    pub end: Option<u64>,
}

impl Hold {
    pub fn is_open(self) -> bool {
        self.end.is_none()
    }

    fn overlap(self, from: u64, now: u64) -> u64 {
        let end = self.end.map_or(now, |end| end.min(now));
        end.saturating_sub(self.start.max(from))
    }
}

// why: the workout clock is one anchor (this much workout time had passed at this wall moment) minus the time it stood still since.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Clock {
    anchor_wall: u64,
    anchor_elapsed: u64,
    folded_ms: u64,
    paused_from: Option<u64>,
    pub certainty: Certainty,
}

impl Clock {
    pub fn at(elapsed_ms: u64, wall_ms: u64, certainty: Certainty) -> Clock {
        Clock {
            anchor_wall: wall_ms,
            anchor_elapsed: elapsed_ms,
            folded_ms: 0,
            paused_from: None,
            certainty,
        }
    }

    pub fn elapsed(&self, now: u64, stop: Option<Hold>) -> u64 {
        let run = self
            .anchor_elapsed
            .saturating_add(now.saturating_sub(self.anchor_wall));
        let paused = self
            .pause_hold()
            .map_or(0, |hold| hold.overlap(self.anchor_wall, now));
        let stopped = stop.map_or(0, |hold| hold.overlap(self.anchor_wall, now));
        run.saturating_sub(self.folded_ms)
            .saturating_sub(paused)
            .saturating_sub(stopped)
    }

    pub fn set(&mut self, elapsed_ms: u64, wall_ms: u64, certainty: Certainty) {
        *self = Clock::at(elapsed_ms, wall_ms, certainty);
    }

    pub fn fold(&mut self, hold: Hold) {
        let end = hold.end.unwrap_or(hold.start);
        let held = hold.overlap(self.anchor_wall, end);
        self.folded_ms = self.folded_ms.saturating_add(held);
    }

    pub fn pause_hold(&self) -> Option<Hold> {
        self.paused_from.map(|start| Hold { start, end: None })
    }

    pub fn pause(&mut self, from: u64) {
        self.paused_from.get_or_insert(from);
    }

    pub fn resume(&mut self, at: u64) {
        if let Some(start) = self.paused_from.take() {
            self.fold(Hold {
                start,
                end: Some(at.max(start)),
            });
        }
    }

    pub fn is_paused_at(&self, now: u64) -> bool {
        self.paused_from.is_some_and(|start| start <= now)
    }

    pub fn paused_from(&self) -> Option<u64> {
        self.paused_from
    }

    // why: ahead means the clock gains a second, so the countdown shows one less.
    pub fn trim(&mut self, trim: Trim) {
        match trim {
            Trim::Ahead => self.anchor_elapsed = self.anchor_elapsed.saturating_add(1_000),
            Trim::Behind if self.anchor_elapsed >= 1_000 => {
                self.anchor_elapsed = self.anchor_elapsed.saturating_sub(1_000);
            }
            Trim::Behind => {
                let short = 1_000_u64.saturating_sub(self.anchor_elapsed);
                self.anchor_wall = self.anchor_wall.saturating_add(short);
                self.anchor_elapsed = 0;
            }
        }
        self.certainty = Certainty::Estimated;
    }
}
