use super::Overlay;
use crate::app::ride::journal::Entry;
use crate::app::ride::library::{Finder, Library};
use crate::app::ride::log::{Note, Told};
use rune::Tx;
use spur_core::ride::Event;
use spur_core::workout::{NumbersOnlyReason, Plan};
use std::sync::Arc;

// why: what Zwift's log said about the workout it started. The name is what the overlay finds the workout by; the hash and the file are kept beside it for the journal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Logged {
    pub name: Option<String>,
    pub hash: Option<String>,
    pub file: Option<String>,
}

// why: when the rider made a choice by hand. One made now, by a press, leads over the workout Zwift named before it; one remembered from earlier, sent again when the list loads, does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picked {
    Earlier,
    Now,
}

// why: how long a live launch leaves Zwift's log unread while it waits for the list of workouts. A ride joined part-way is read from the top, and its workout has to be found before its start, pause and skip lines are applied, or the clock would miss them.
pub const WORKOUTS_WAIT_MS: u64 = 2_000;

// why: which workout the overlay follows and why: what Zwift named, where to find it, and what the rider chose by hand.
#[derive(Default)]
pub(super) struct Follow {
    logged: Logged,
    library: Library,
    hand: Plan,
    // why: true while a choice the rider made by hand is newer than the name Zwift logged.
    overridden: bool,
    wait_until: Option<u64>,
}

impl Follow {
    // why: the workout Zwift names is the one running, so it leads when a readable workout has that name, until the rider chooses another by hand. A name nothing has leaves an earlier choice alone; with no choice either, the overlay shows numbers and says which workout it could not find.
    fn plan(&self) -> Plan {
        // why: a choice that led and is gone, as when its file was deleted and the list read again, leads no longer.
        let by_hand = self.overridden && self.hand != Plan::None;
        let named = self.logged.name.as_deref().filter(|_| !by_hand);
        let Some(name) = named else {
            return self.hand.clone();
        };
        match self.library.find(name) {
            Some(found) => found,
            None if self.hand != Plan::None => self.hand.clone(),
            None => Plan::NumbersOnly {
                name: Arc::from(name),
                reason: NumbersOnlyReason::NotFound,
            },
        }
    }

    pub(super) fn waits(&self) -> Option<u64> {
        self.wait_until
    }
}

impl Overlay {
    pub fn logged(&self) -> &Logged {
        &self.follow.logged
    }

    // why: only a live launch waits: its workouts arrive from a read of the rider's folder that starts after the overlay does.
    pub fn awaiting_workouts(mut self, now_ms: u64) -> Overlay {
        self.follow.wait_until = Some(now_ms.saturating_add(WORKOUTS_WAIT_MS));
        self
    }

    // why: a source's workouts arrived, the first time or after a reload. The log is read now if it was waiting, and a name Zwift logged is looked up again, so a workout that has just appeared is followed.
    pub fn offer_workouts(
        &mut self,
        origin: &'static str,
        finder: Arc<dyn Finder>,
        tx: &mut Tx,
    ) -> bool {
        self.follow.library.offer(origin, finder);
        self.follow.wait_until = None;
        let now = self.now();
        self.read_batch(now);
        if self.follow.logged.name.is_some() {
            self.follow_plan(now);
        }
        self.refresh(now, tx)
    }

    // why: the seam for the Workouts screen: the rider's own choice, or none. Clearing a choice hands the lead back to the workout Zwift named.
    pub fn choose(&mut self, plan: Plan, picked: Picked, tx: &mut Tx) -> bool {
        match picked {
            Picked::Now => self.follow.overridden = plan != Plan::None,
            Picked::Earlier => {}
        }
        self.follow.hand = plan;
        let now = self.now();
        self.follow_plan(now);
        self.refresh(now, tx)
    }

    // why: the ride is told only when the answer changed, so a reload that finds the same workout never restarts a finished one.
    fn follow_plan(&mut self, at_ms: u64) {
        let plan = self.follow.plan();
        if plan != *self.ride.plan() {
            self.apply(Event::PlanChosen { plan, at_ms });
        }
    }

    fn noted(&mut self, note: Note, now_ms: u64) {
        let (entry, stamp_s) = match note {
            Note::WorkoutName { name, stamp_s } => {
                self.follow.logged.name = Some(name.clone());
                self.follow.overridden = false;
                (Entry::WorkoutName { name, stamp_s }, stamp_s)
            }
            Note::WorkoutHash { hash, stamp_s } => {
                self.follow.logged.hash = Some(hash.clone());
                (Entry::WorkoutHash { hash, stamp_s }, stamp_s)
            }
            Note::WorkoutFile { name, stamp_s } => {
                self.follow.logged.file = Some(name.clone());
                (Entry::WorkoutFile { name, stamp_s }, stamp_s)
            }
        };
        let named = matches!(entry, Entry::WorkoutName { .. });
        self.note(stamp_s.saturating_mul(1_000), &entry);
        if named {
            self.follow_plan(now_ms);
        }
    }

    // why: called by the file watch on the main thread; one bounded batch, and a quick wake for the rest so a backlog never holds the thread.
    pub fn read_log(&mut self, tx: &mut Tx) -> bool {
        let now = self.now();
        self.read_batch(now);
        self.refresh(now, tx)
    }

    // why: each line's note and event are taken in the log's order, so a name is followed before the start line after it.
    pub(super) fn read_batch(&mut self, now_ms: u64) {
        self.rest_until = None;
        if self.follow.wait_until.is_some_and(|until| now_ms < until) {
            return;
        }
        self.follow.wait_until = None;
        let Some((log, _)) = &mut self.log else {
            return;
        };
        let read = log.read();
        self.log_more = read.more;
        for told in read.told {
            match told {
                Told::Note(note) => self.noted(note, now_ms),
                Told::Event(event) => self.apply(event),
            }
        }
    }
}
