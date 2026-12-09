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
use spur_core::numeric_text::Rolling;
use spur_core::ride::{Config, Event, Ride, Snapshot};
use spur_platform::on_main::OnMain;
use spur_platform::status_item::{MenuEntry, StatusItem};
use std::sync::Arc;
use std::time::Duration;

mod bench_seam;
mod carry;
mod clock;
mod hint;
mod live;
mod measure;
mod motion_seam;
mod reach;
mod roll;

pub use clock::poll;
use hint::Hint;
pub use hint::{CLICK_TO_CLOSE, CLICK_TO_OPEN, HintLine};
pub use measure::MEASURE_RIDE;
use reach::Pointer;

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
    // why: which glyphs of the countdown the last change brought and took away, so the view rolls exactly those.
    clock: Rolling,
    // why: the screen the strip stands on, the pill while it is held, and the strip's window on its way after a drop.
    screen: Screen,
    mover: Option<Mover>,
    carry: Option<Carry>,
    settle: Option<Settle>,
    // why: the moment on Rune's clock the last poll asked to be woken at; until then nothing here changes by time alone. None once anything outside a poll touched the ride or asked for a wake.
    rest_until: Option<f64>,
    pointer: Pointer,
    hint: Hint,
    // why: when the next measurement report is due on Rune's clock; None on every launch but `cargo xtask ride`'s.
    report_at: Option<f64>,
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
            clock: Rolling::default(),
            screen: STAGE,
            mover: None,
            carry: None,
            settle: None,
            rest_until: None,
            pointer: Pointer::default(),
            hint: Hint::default(),
            report_at: None,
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
        self.rest_until = None;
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
        self.rest_until = None;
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
        self.rest_until = None;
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
            self.roll(&was, &now);
        }
        self.snapshot = snapshot;
        self.taken_ms = now_ms;
        self.after_settle(now_ms);
        changed
    }
}
