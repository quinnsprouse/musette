use super::overlay::Overlay;
use spur_core::ride::{BarRequest, Config, Event, LogLine, OverlayRequest, RiderAction, Sensor};
use spur_core::workout::{Block, NumbersOnlyReason, Plan, Workout};
use std::collections::VecDeque;
use std::sync::Arc;

// why: a script expands to at most this many events, whatever its spans say.
pub const MAX_REPLAY_EVENTS: usize = 12_000;
// why: a scripted log line lands this long after the second it is stamped with, as the log looked about two seconds behind on this Mac.
pub const LOG_LATE_S: u32 = 2;
// why: stories and tests play a script from this fixed whole second, so every render is the same.
pub const REPLAY_EPOCH_MS: u64 = 1_800_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Zwift(bool),
    Choose,
    // why: arrives at its second, stamped LOG_LATE_S earlier.
    Log(LogLine),
    Press(RiderAction),
    // why: one reading a second, starting at its second, for this many seconds.
    Steady {
        sensor: Sensor,
        value: u32,
        seconds: u32,
    },
    Drop(Sensor),
    // why: the rider's hotkey opening (true) or shutting the bar.
    Bar(bool),
}

pub struct Script {
    pub name: &'static str,
    // why: the workout's own name, as Zwift's file would give it; `name` is what `--replay` takes.
    pub title: &'static str,
    // why: a route or distance workout, which Musette names but cannot follow by the clock.
    pub cannot_follow: Option<NumbersOnlyReason>,
    pub blocks: fn() -> Vec<Block>,
    pub cues: &'static [(u32, Cue)],
}

impl Script {
    pub fn plan(&self) -> Plan {
        if let Some(reason) = self.cannot_follow {
            return Plan::NumbersOnly {
                name: Arc::from(self.title),
                reason,
            };
        }
        Workout::new(self.title, (self.blocks)())
            .map_or(Plan::None, |workout| Plan::Timed(Arc::new(workout)))
    }
}

fn ms(second: u32) -> u64 {
    u64::from(second).saturating_mul(1_000)
}

fn expand(script: &Script, start_ms: u64, (second, cue): (u32, Cue), out: &mut Vec<(u64, Event)>) {
    let at_ms = start_ms.saturating_add(ms(second));
    let event = match cue {
        Cue::Zwift(true) => Event::ZwiftConnected { at_ms },
        Cue::Zwift(false) => Event::ZwiftDisconnected { at_ms },
        Cue::Choose => Event::PlanChosen {
            plan: script.plan(),
            at_ms,
        },
        Cue::Log(line) => Event::Log {
            line,
            stamp_s: (start_ms / 1_000)
                .saturating_add(u64::from(second.saturating_sub(LOG_LATE_S))),
            arrived_ms: at_ms,
        },
        Cue::Press(action) => Event::Rider { action, at_ms },
        Cue::Drop(sensor) => Event::SensorDropped { sensor, at_ms },
        Cue::Bar(open) => Event::Bar {
            request: if open {
                BarRequest::Open
            } else {
                BarRequest::Close
            },
            at_ms,
        },
        Cue::Steady {
            sensor,
            value,
            seconds,
        } => {
            for offset in 0..seconds {
                let at_ms = at_ms.saturating_add(ms(offset));
                out.push((
                    at_ms,
                    Event::Reading {
                        sensor,
                        value,
                        at_ms,
                    },
                ));
            }
            return;
        }
    };
    out.push((at_ms, event));
}

// why: the script as timed events in order; events at the same moment keep the script's order.
pub fn events(script: &Script, start_ms: u64) -> Vec<(u64, Event)> {
    let mut out = Vec::new();
    for cue in script.cues {
        expand(script, start_ms, *cue, &mut out);
    }
    out.sort_by_key(|(at, _)| *at);
    out.truncate(MAX_REPLAY_EVENTS);
    out
}

// why: plays a script on the real clock through the same `apply` as live events.
pub struct Replay {
    events: VecDeque<(u64, Event)>,
}

impl Replay {
    pub fn new(script: &Script, start_ms: u64) -> Replay {
        Replay {
            events: events(script, start_ms).into(),
        }
    }

    pub fn due(&mut self, now_ms: u64) -> Vec<Event> {
        let mut due = Vec::new();
        while self.events.front().is_some_and(|(at, _)| *at <= now_ms) {
            if let Some((_, event)) = self.events.pop_front() {
                due.push(event);
            }
        }
        due
    }

    pub fn next_at(&self) -> Option<u64> {
        self.events.front().map(|(at, _)| *at)
    }
}

// why: the overlay as the script leaves it `second` seconds in, frozen there: a story's fixture. Its pill is one the rider asked to see, so a story with Zwift closed draws the pill it is about.
pub fn fixture(script: &Script, second: u32) -> Overlay {
    fixture_with(script, second, Config::default())
}

pub fn fixture_with(script: &Script, second: u32, config: Config) -> Overlay {
    let now = REPLAY_EPOCH_MS.saturating_add(ms(second));
    let mut overlay = Overlay::new(config, REPLAY_EPOCH_MS);
    let mut replay = Replay::new(script, REPLAY_EPOCH_MS);
    for event in replay.due(now) {
        overlay.apply(event);
    }
    overlay.apply(Event::Overlay {
        request: OverlayRequest::Show,
        at_ms: now,
    });
    overlay.settle(now);
    overlay
}

pub use super::scripts::SCRIPTS;

pub fn script(name: &str) -> Option<&'static Script> {
    SCRIPTS.iter().find(|script| script.name == name)
}
