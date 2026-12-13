use super::pill::sheet::Sheet;
use super::pill::words;
use spur_core::clock_text::{ClockParts, MISSING, clock_parts};
use spur_core::ride::{Certainty, Nudge, NumbersOnly, Phase, Shown, Snapshot};
use spur_core::workout::{NumbersOnlyReason, Plan};
use spur_core::zone::Effort;

// why: what the pill and the bar show, worked out from the snapshot alone; the view draws it, and the overlay compares it to decide whether to draw again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    pub hidden: bool,
    pub mark: Mark,
    pub lead: Lead,
    // why: the countdown's last seconds, drawn black on white.
    pub inverted: bool,
    pub estimated: bool,
    pub numbers: Option<(Number, Number)>,
    pub nudge: Option<Nudge>,
    // why: why a ride shows numbers only, in a few words after them.
    pub note: Option<String>,
    // why: the open bar's contents; None while it is shut.
    pub bar: Option<Sheet>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Effort(Effort),
    Riding,
    Paused,
    Waiting,
    Reconnecting,
    Connected,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lead {
    Clock(Time),
    Words(&'static str),
    None,
}

// why: from 100 minutes a time reads as hours and minutes, and the view sets the units smaller than the digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Time {
    Minutes(String),
    Hours { hours: String, minutes: String },
}

pub const HOURS_UNIT: &str = "h";
pub const MINUTES_UNIT: &str = "m";

impl Time {
    pub fn of(seconds: u64) -> Time {
        match clock_parts(seconds) {
            parts @ ClockParts::MinutesSeconds { .. } => Time::Minutes(parts.to_string()),
            ClockParts::HoursMinutes { hours, minutes } => Time::Hours {
                hours: hours.to_string(),
                minutes: minutes.to_string(),
            },
        }
    }

    // why: the words as drawn, units included and no space between digits and unit: "1h 42m".
    pub fn text(&self) -> String {
        match self {
            Time::Minutes(text) => text.clone(),
            Time::Hours { hours, minutes } => {
                format!("{hours}{HOURS_UNIT} {minutes}{MINUTES_UNIT}")
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Fresh,
    Held,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Number {
    pub text: String,
    pub tone: Tone,
}

impl Number {
    pub fn of(shown: Shown) -> Number {
        match shown {
            Shown::Fresh(value) => Number {
                text: value.to_string(),
                tone: Tone::Fresh,
            },
            Shown::Held(value) => Number {
                text: value.to_string(),
                tone: Tone::Held,
            },
            Shown::Missing => Number {
                text: MISSING.to_owned(),
                tone: Tone::Held,
            },
        }
    }

    pub fn of_average(average: Option<u32>) -> Number {
        Number::of(average.map_or(Shown::Missing, Shown::Fresh))
    }
}

pub const PAUSED: &str = "Paused";
pub const WAITING: &str = "Waiting for Zwift";
pub const RECONNECTING: &str = "Reconnecting";
pub const CONNECTED: &str = "Zwift connected";
pub const DONE: &str = "Done";

fn mark_and_lead(phase: &Phase) -> (Mark, Lead) {
    match phase {
        Phase::Workout(view) => (
            Mark::Effort(view.effort),
            Lead::Clock(Time::of(view.block_left_shown_s)),
        ),
        Phase::Paused(_) => (Mark::Paused, Lead::Words(PAUSED)),
        Phase::FreeRide(ride) => (
            ride.effort.map_or(Mark::Riding, Mark::Effort),
            Lead::Clock(Time::of(ride.ridden_shown_s)),
        ),
        Phase::Finished(_) => (Mark::Done, Lead::Words(DONE)),
        Phase::NumbersOnly(_) => (Mark::Riding, Lead::None),
        Phase::WaitingForZwift => (Mark::Waiting, Lead::Words(WAITING)),
        Phase::Reconnecting => (Mark::Reconnecting, Lead::Words(RECONNECTING)),
        Phase::Connected => (Mark::Connected, Lead::Words(CONNECTED)),
    }
}

impl Face {
    pub fn of(snapshot: &Snapshot) -> Face {
        Face::with_plan(snapshot, &Plan::None)
    }

    // why: the finish bar fills the workout's profile, which the snapshot no longer carries once the ride is done; the plan does, and it does not change while the bar shows.
    pub fn with_plan(snapshot: &Snapshot, plan: &Plan) -> Face {
        let phase = &snapshot.phase;
        let (mark, lead) = match snapshot.interval {
            Some(interval) => (
                if interval.paused {
                    Mark::Paused
                } else {
                    Mark::Riding
                },
                Lead::Clock(Time::of(u64::from(interval.left_s))),
            ),
            None => mark_and_lead(phase),
        };
        // why: with no Zwift the overlay is one line, as the ride model keeps it; a pause shows only that it is paused (the quiet-pill board).
        let numbers = match phase {
            Phase::NumbersOnly(_)
                if snapshot.interval.is_some_and(|interval| interval.paused)
                    && snapshot.power == Shown::Missing
                    && snapshot.heart_rate == Shown::Missing =>
            {
                None
            }
            Phase::WaitingForZwift | Phase::Reconnecting | Phase::Connected | Phase::Paused(_) => {
                None
            }
            Phase::Workout(_) | Phase::FreeRide(_) | Phase::Finished(_) | Phase::NumbersOnly(_) => {
                Some((Number::of(snapshot.power), Number::of(snapshot.heart_rate)))
            }
        };
        let inverted = match phase {
            Phase::Workout(view) => view.inverted,
            Phase::Paused(_)
            | Phase::FreeRide(_)
            | Phase::Finished(_)
            | Phase::NumbersOnly(_)
            | Phase::WaitingForZwift
            | Phase::Reconnecting
            | Phase::Connected => false,
        };
        let note = note(snapshot);
        let bar = snapshot
            .bar
            .is_open()
            .then(|| Sheet::of(snapshot, plan))
            .flatten();
        Face {
            hidden: snapshot.hidden,
            mark,
            lead,
            inverted,
            estimated: snapshot.certainty() == Certainty::Estimated,
            numbers,
            nudge: snapshot.nudge,
            note,
            bar,
        }
    }
}

fn note(snapshot: &Snapshot) -> Option<String> {
    match &snapshot.phase {
        Phase::NumbersOnly(why) => Some(match (snapshot.interval, snapshot.erg_watts, why) {
            (Some(interval), _, _) => format!("Target {} W", interval.target_watts),
            (None, Some(watts), _) => words::erg(watts),
            (
                None,
                None,
                NumbersOnly::CannotFollow {
                    name,
                    reason: NumbersOnlyReason::NotFound,
                },
            ) => name.to_string(),
            (None, None, _) => words::numbers_only(why).to_owned(),
        }),
        Phase::Workout(_)
        | Phase::Paused(_)
        | Phase::FreeRide(_)
        | Phase::Finished(_)
        | Phase::WaitingForZwift
        | Phase::Reconnecting
        | Phase::Connected => None,
    }
}
