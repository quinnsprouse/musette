use super::Overlay;
use crate::app::ride::journal::Entry;
use crate::app::ride::library::{Finder, Library, name_key};
use crate::app::ride::log::{Note, Told};
use rune::Tx;
use spur_core::ride::{Event, LogLine};
use spur_core::workout::{NumbersOnlyReason, Plan};
use std::sync::Arc;

// why: what Zwift's log said about the workout it started. The overlay finds the workout by the hash, the number on the start line, or by the name; the file is kept beside them for the journal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Logged {
    pub name: Option<String>,
    pub hash: Option<String>,
    pub file: Option<String>,
}

// why: how long a live launch leaves Zwift's log unread while it waits for the list of workouts. A ride joined part-way is read from the top, and its workout has to be found before its start, pause and skip lines are applied, or the clock would miss them.
pub const WORKOUTS_WAIT_MS: u64 = 2_000;

// why: how the overlay asks for the workouts to be read again. It runs on the main thread and only starts the read; the answer comes back through `offer_workouts`.
pub type AskForWorkouts = Arc<dyn Fn(Option<String>) + Send + Sync>;

// why: Zwift may still be writing the file when it logs the name. Try once more after the initial read, then stop for in-memory workouts.
const FILE_GRACE_MS: u64 = 10_000;
pub const MAX_ASKED: usize = 16;

// why: which workout the overlay follows and why: what Zwift named, and where to find it. Nothing else decides the plan.
#[derive(Default)]
pub(super) struct Follow {
    logged: Logged,
    // why: the number on the last start line, dropped when Zwift names a different workout, so the number of the workout before is never asked for the one after.
    started: Option<String>,
    finished: bool,
    library: Library,
    wait_until: Option<u64>,
    pending: Option<std::vec::IntoIter<Told>>,
    lookup: Option<(String, u64)>,
    retry: Option<u64>,
    ask: Option<AskForWorkouts>,
    asked: Vec<String>,
}

impl Follow {
    // why: the workout Zwift starts is the one running. The number on the start line is asked first, because several of Zwift's own workouts share a name; then the name. A workout nothing has shows numbers and says which one could not be found; a number alone, with no name beside it, has nothing to say and leaves the pill as it was.
    fn plan(&self) -> Plan {
        let started = self.started.as_deref();
        if let Some(found) = started.and_then(|id| self.library.find_id(id)) {
            return found;
        }
        let Some(name) = self.logged.name.as_deref() else {
            return Plan::None;
        };
        let cannot_find = || Plan::NumbersOnly {
            name: Arc::from(name),
            reason: NumbersOnlyReason::NotFound,
        };
        self.library.find(name).unwrap_or_else(cannot_find)
    }

    fn knows_a_workout(&self) -> bool {
        !self.finished && (self.logged.name.is_some() || self.started.is_some())
    }

    pub(super) fn waits(&self) -> Option<u64> {
        self.wait_until.or(self.retry)
    }

    // why: the workout Zwift named or started that nothing on offer has, under the name it is remembered by: its name, or its number when the log gave no name. None before the first offer, when there is nothing yet to have missed it.
    fn missing(&self) -> Option<String> {
        if self.finished || self.library.is_empty() || self.wait_until.is_some() {
            return None;
        }
        let started = self.started.as_deref();
        if started.is_some_and(|id| self.library.find_id(id).is_some()) {
            return None;
        }
        match self.logged.name.as_deref() {
            Some(name) if self.library.find(name).is_some() => None,
            Some(name) => Some(name_key(name)),
            None => started.map(|id| format!("#{id}")),
        }
    }

    // why: Zwift can write the name and start in separate batches. A start during an existing lookup shares its original deadline.
    fn ask_if_missing(&mut self, now: u64) -> Option<u64> {
        let Some(missing) = self.missing() else {
            self.retry = None;
            return None;
        };
        let ask = self.ask.as_ref()?;
        if self.asked.contains(&missing) {
            if self.retry.is_none_or(|due| now < due) {
                let (key, until) = self.lookup.as_ref()?;
                return (*key == missing && now < *until).then_some(*until);
            }
            self.retry = None;
        } else {
            if self.asked.len() >= MAX_ASKED {
                self.asked.remove(0);
            }
            self.asked.push(missing.clone());
            self.retry = Some(now.saturating_add(FILE_GRACE_MS));
        }
        let until = now.saturating_add(WORKOUTS_WAIT_MS);
        self.lookup = Some((missing, until));
        ask(self.logged.name.clone());
        Some(until)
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

    // why: a source's workouts arrived, the first time or after a reread. The log is read now if it was waiting, and a name Zwift logged is looked up again, so a workout that has just appeared is followed.
    pub fn offer_workouts(
        &mut self,
        origin: &'static str,
        finder: Arc<dyn Finder>,
        tx: &mut Tx,
    ) -> bool {
        self.follow.library.offer(origin, finder);
        self.follow.lookup = None;
        self.follow.wait_until = None;
        let now = self.now();
        if self.follow.knows_a_workout() {
            self.follow_plan(now);
        }
        self.read_batch(now);
        self.refresh(now, tx)
    }

    // why: the door the workouts' reader comes in by on a live launch; until it has, the overlay only remembers what it would have asked for.
    pub fn ask_for_workouts_with(&mut self, ask: AskForWorkouts) -> bool {
        self.follow.ask = Some(ask);
        false
    }

    // why: a rider can add the Mac app or a workout file after the automatic retry. A manual reload keeps the existing clock, sensor connection and current fallback while the worker runs.
    pub fn reload_workout(&mut self) -> bool {
        if let (Some(ask), Some(name)) = (&self.follow.ask, &self.follow.logged.name)
            && !self.follow.finished
            && matches!(
                self.ride.plan(),
                Plan::NumbersOnly {
                    reason: NumbersOnlyReason::NotFound,
                    ..
                }
            )
        {
            self.follow.retry = None;
            ask(Some(name.clone()));
        }
        false
    }

    // why: Zwift's game has just launched, so a workout made since the last read is found before the rider starts it. A new session of Zwift also forgets which workouts were asked for.
    pub fn zwift_launched(&mut self) -> bool {
        self.follow.asked.clear();
        self.follow.lookup = None;
        self.follow.retry = None;
        if let Some(ask) = &self.follow.ask {
            ask(None);
        }
        false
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
                let held = self.follow.logged.name.as_deref();
                if held.is_none_or(|held| name_key(held) != name_key(&name)) {
                    self.follow.started = None;
                }
                self.follow.logged.name = Some(name.clone());
                (Entry::WorkoutName { name, stamp_s }, stamp_s)
            }
            Note::WorkoutHash { hash, stamp_s } => {
                self.follow.logged.hash = Some(hash.clone());
                self.follow.started = Some(hash.clone());
                (Entry::WorkoutHash { hash, stamp_s }, stamp_s)
            }
            Note::WorkoutFile { name, stamp_s } => {
                self.follow.logged.file = Some(name.clone());
                (Entry::WorkoutFile { name, stamp_s }, stamp_s)
            }
        };
        let follows = matches!(entry, Entry::WorkoutName { .. } | Entry::WorkoutHash { .. });
        self.note(stamp_s.saturating_mul(1_000), &entry);
        if follows {
            self.follow.finished = false;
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
        let mut batch = if let Some(pending) = self.follow.pending.take() {
            // why: a file-change notification may already have arrived during the lookup. Check for another batch even on a watched log.
            self.log_more = true;
            pending
        } else {
            let read = log.read();
            self.log_more = read.more;
            read.told.into_iter()
        };
        while let Some(told) = batch.next() {
            match told {
                Told::Note(note) => self.noted(note, now_ms),
                Told::Event(event) => {
                    // why: on a mid-ride launch the rest of this bounded batch can already contain skips, trainer targets and pauses. Keep them in order until the named lookup answers or the startup wait expires.
                    if matches!(
                        event,
                        Event::Log {
                            line: LogLine::WorkoutStarted,
                            ..
                        }
                    ) && let Some(until) = self.follow.ask_if_missing(now_ms)
                    {
                        self.apply(event);
                        self.follow.pending = Some(batch);
                        self.follow.wait_until = Some(until);
                        self.log_more = false;
                        return;
                    }
                    if matches!(
                        event,
                        Event::Log {
                            line: LogLine::WorkoutFinished,
                            ..
                        }
                    ) {
                        self.follow.finished = true;
                    }
                    self.apply(event);
                }
            }
        }
        self.follow.ask_if_missing(now_ms);
    }
}
