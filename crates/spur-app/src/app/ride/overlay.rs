use super::bench::Bench;
use super::carry::{Carry, Settle};
use super::face::Face;
use super::feeds::Feeds;
use super::journal::{self, Entry, Journal, MalformedNote};
use super::landing::Mover;
use super::log::{LogSource, Note};
use super::menu::SensorsState;
use super::motion::{Morph, Tuning};
use super::panel::{DEFAULT_SPOT, STAGE, Screen, Spot};
use super::replay::Replay;
use rune::Tx;
use spur_core::ride::{Config, Event, Ride, Snapshot};
use spur_platform::on_main::OnMain;
use spur_platform::status_item::{MenuEntry, StatusItem};
use std::sync::Arc;
use std::time::Duration;

mod bench_seam;
mod carry;
mod live;
mod motion_seam;

pub type MenuItemLink = Arc<OnMain<StatusItem>>;

// why: what Zwift's log said about the workout it started, kept for matching it to a chosen file once the test ride shows which line to trust.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Logged {
    pub hash: Option<String>,
    pub file: Option<String>,
}

// why: the fallback when macOS will not watch the Logs folder: ask the follower four times a second.
pub const LOG_POLL: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LogPace {
    Watched,
    Polled,
}

// why: the overlay's own state. The view reads only `snapshot`, taken in `settle` with a fresh wall time, never in the view.
pub struct Overlay {
    ride: Ride,
    snapshot: Snapshot,
    taken_ms: u64,
    log: Option<(LogSource, LogPace)>,
    log_more: bool,
    replay: Option<Replay>,
    spot: Spot,
    feeds: Feeds,
    sensors: SensorsState,
    logged: Logged,
    journal: Option<Journal>,
    showing: Option<Entry>,
    malformed: MalformedNote,
    menu: Option<MenuItemLink>,
    menu_shown: Vec<MenuEntry>,
    // why: set only on the test bench, whose clock it owns; None everywhere else, where time is the wall clock.
    bench: Option<Bench>,
    // why: what kind of change the face last made, and the motion values the view draws it with.
    morph: Morph,
    tuning: Tuning,
    // why: the screen the strip stands on, the pill while it is held, and the strip's window on its way after a drop.
    screen: Screen,
    mover: Option<Mover>,
    carry: Option<Carry>,
    settle: Option<Settle>,
}

impl Overlay {
    pub fn new(config: Config, now_ms: u64) -> Overlay {
        let ride = Ride::new(config);
        let snapshot = ride.snapshot(now_ms);
        Overlay {
            ride,
            snapshot,
            taken_ms: now_ms,
            log: None,
            log_more: false,
            replay: None,
            spot: DEFAULT_SPOT,
            feeds: Feeds::default(),
            sensors: SensorsState::Unavailable,
            logged: Logged::default(),
            journal: None,
            showing: None,
            malformed: MalformedNote::default(),
            menu: None,
            menu_shown: Vec::new(),
            bench: None,
            morph: Morph::Within,
            tuning: Tuning::default(),
            screen: STAGE,
            mover: None,
            carry: None,
            settle: None,
        }
    }

    pub fn with_journal(mut self, journal: Journal) -> Overlay {
        self.journal = Some(journal);
        self
    }

    pub fn with_replay(mut self, replay: Replay) -> Overlay {
        self.replay = Some(replay);
        self
    }

    // why: `watched` says whether a file watch will call `read_log`; without one, `poll` reads it at LOG_POLL.
    pub fn with_log(mut self, log: LogSource, watched: bool) -> Overlay {
        let pace = if watched {
            LogPace::Watched
        } else {
            LogPace::Polled
        };
        self.log = Some((log, pace));
        self
    }

    // why: the file watch started, so the log is read when it changes and the poll stops asking.
    pub fn watch_log(&mut self) -> bool {
        if let Some((_, pace)) = &mut self.log {
            *pace = LogPace::Watched;
        }
        false
    }

    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    pub fn taken_ms(&self) -> u64 {
        self.taken_ms
    }

    pub fn spot(&self) -> Spot {
        self.spot
    }

    // why: Settings or the menu chose a spot: the pill takes its place in the strip, and the strip moves to the spot's row.
    pub fn set_spot(&mut self, spot: Spot) {
        let moved = self.spot != spot;
        self.spot = spot;
        if moved {
            self.set_screen(self.screen);
        }
    }

    pub fn ride(&self) -> &Ride {
        &self.ride
    }

    pub fn feeds(&self) -> &Feeds {
        &self.feeds
    }

    pub fn sensors(&self) -> SensorsState {
        self.sensors
    }

    pub fn logged(&self) -> &Logged {
        &self.logged
    }

    pub fn apply(&mut self, event: Event) {
        if let Some((at_ms, entry)) = journal::entry_for(&event) {
            self.note(at_ms, &entry);
        }
        self.ride.apply(event);
    }

    fn note(&mut self, at_ms: u64, entry: &Entry) {
        if let Some(journal) = &mut self.journal {
            journal.write(at_ms, entry);
        }
    }

    fn noted(&mut self, note: Note) {
        let (entry, at_ms) = match note {
            Note::WorkoutHash { hash, stamp_s } => {
                self.logged.hash = Some(hash.clone());
                (Entry::WorkoutHash { hash, stamp_s }, stamp_s)
            }
            Note::WorkoutFile { name, stamp_s } => {
                self.logged.file = Some(name.clone());
                (Entry::WorkoutFile { name, stamp_s }, stamp_s)
            }
        };
        self.note(at_ms.saturating_mul(1_000), &entry);
    }

    // why: the seam for Settings: a changed FTP, rounding or stop rule reaches the ride here.
    pub fn set_config(&mut self, config: Config, tx: &mut Tx) -> bool {
        self.ride.set_config(config);
        self.refresh(self.now(), tx)
    }

    pub fn take(&mut self, event: Event, tx: &mut Tx) -> bool {
        self.apply(event);
        self.refresh(self.now(), tx)
    }

    // why: called by the file watch on the main thread; one bounded batch, and a quick wake for the rest so a backlog never holds the thread.
    pub fn read_log(&mut self, tx: &mut Tx) -> bool {
        self.read_batch();
        self.refresh(self.now(), tx)
    }

    fn read_batch(&mut self) {
        let Some((log, _)) = &mut self.log else {
            return;
        };
        let read = log.read();
        self.log_more = read.more;
        for note in read.notes {
            self.noted(note);
        }
        for event in read.events {
            self.apply(event);
        }
    }

    // why: everything that time alone moves on, then a fresh snapshot; true when what the pill shows changed.
    pub fn tick(&mut self, now_ms: u64) -> bool {
        if let Some(replay) = &mut self.replay {
            for event in replay.due(now_ms) {
                self.ride.apply(event);
            }
        }
        if let Some(bench) = &mut self.bench {
            for event in bench.due(now_ms) {
                self.ride.apply(event);
            }
        }
        let polled = matches!(self.log, Some((_, LogPace::Polled)));
        if polled || self.log_more {
            self.read_batch();
        }
        self.settle(now_ms)
    }

    pub fn settle(&mut self, now_ms: u64) -> bool {
        let snapshot = self.ride.snapshot(now_ms);
        let (was, now) = (Face::of(&self.snapshot), Face::of(&snapshot));
        let changed = now != was;
        if changed {
            self.morph = Morph::of(&was, &now);
        }
        self.snapshot = snapshot;
        self.taken_ms = now_ms;
        self.after_settle(now_ms);
        changed
    }

    // why: the next moment anything on the pill can change: the ride's own next change, the next scripted event, or the log's next read. None means only an outside event can change it.
    pub fn wake_in(&self, now_ms: u64) -> Option<Duration> {
        let ride = self.ride.next_change(now_ms);
        let replay = self.replay.as_ref().and_then(Replay::next_at);
        let scripted = self.bench.as_ref().and_then(Bench::next_at);
        let due = ride.into_iter().chain(replay).chain(scripted).min();
        let mut wait = due.map(|due| Duration::from_millis(due.saturating_sub(now_ms)));
        let log = match &self.log {
            Some(_) if self.log_more => Some(Duration::ZERO),
            Some((_, LogPace::Polled)) => Some(LOG_POLL),
            Some((_, LogPace::Watched)) | None => None,
        };
        let settle = self
            .settle
            .map(|_| Duration::from_millis(crate::tokens::SETTLE_STEP_MS));
        for sooner in log.into_iter().chain(settle) {
            wait = Some(wait.map_or(sooner, |wait| wait.min(sooner)));
        }
        wait
    }

    fn refresh(&mut self, now_ms: u64, tx: &mut Tx) -> bool {
        let changed = self.settle(now_ms);
        self.ask_wake(now_ms, tx);
        changed
    }

    // why: the bench asks for its own wakes, scaled to its clock (bench/run.rs).
    pub(super) fn ask_wake(&self, now_ms: u64, tx: &mut Tx) {
        if let Some(wait) = self.wake_in(now_ms) {
            tx.wake_after(wait);
        }
    }
}

// why: the overlay's clock. Rune has no repeating tick for an overlay, so each poll takes the time fresh and asks to be woken exactly when the ride says the next thing changes.
pub fn poll(s: &mut Overlay, _: f64, tx: &mut Tx) -> bool {
    s.settle_step(super::now_ms());
    let now = s.now();
    let changed = s.tick(now);
    s.ask_wake(now, tx);
    changed
}
