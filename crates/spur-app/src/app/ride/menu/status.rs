use super::MenuInput;
use spur_core::clock_text::{clock, clock_of_day};
use spur_core::ride::{NumbersOnly, Phase};
use spur_core::workout::{NumbersOnlyReason, Plan};
use spur_core::zwift_log::SECONDS_PER_DAY;

fn plan_name(plan: &Plan) -> Option<String> {
    match plan {
        Plan::None => None,
        Plan::Timed(workout) => Some(workout.name().to_string()),
        Plan::NumbersOnly { name, .. } => Some(name.to_string()),
    }
}

fn ends_at(ends_at_ms: u64, offset_s: i32) -> String {
    let local = i64::try_from(ends_at_ms / 1_000)
        .unwrap_or(0)
        .saturating_add(i64::from(offset_s));
    let minutes = local.rem_euclid(i64::from(SECONDS_PER_DAY)) / 60;
    clock_of_day(u16::try_from(minutes).unwrap_or(0))
}

fn interval_status(interval: spur_core::zwift_hud::Interval) -> String {
    let state = if interval.paused {
        "Paused"
    } else {
        "Interval"
    };
    let time = clock(u64::from(interval.left_s));
    let target = interval.target_watts;
    format!("{state} · {time} · target {target} W")
}

// why: two lines that say only what Musette knows, never more.
pub fn status(input: &MenuInput<'_>) -> (String, String) {
    let name = plan_name(input.plan);
    let chosen = || {
        name.clone()
            .unwrap_or_else(|| "No workout running".to_owned())
    };
    if let Some(interval) = input.snapshot.interval {
        return (
            name.unwrap_or_else(|| "Zwift workout".to_owned()),
            interval_status(interval),
        );
    }
    let text = |line: &str| line.to_owned();
    match &input.snapshot.phase {
        Phase::WaitingForZwift => (text("Waiting for Zwift"), chosen()),
        Phase::Reconnecting => (text("Zwift closed"), text("Waiting for it to open again")),
        Phase::Connected => (text("Zwift connected"), chosen()),
        Phase::NumbersOnly(NumbersOnly::NoPlan) => (chosen(), text("Live numbers only")),
        Phase::NumbersOnly(NumbersOnly::NotStarted) => (chosen(), text("Not started")),
        Phase::NumbersOnly(NumbersOnly::CannotFollow { name, reason }) => {
            let why = match reason {
                NumbersOnlyReason::DistanceBlock => "Numbers only: it has distance blocks",
                NumbersOnlyReason::RouteBased => "Numbers only: it follows a route",
                NumbersOnlyReason::NotFound => "No local plan · live readings still available",
                NumbersOnlyReason::Unsupported => {
                    "Numbers only: Musette can't read this workout yet"
                }
            };
            (name.to_string(), text(why))
        }
        Phase::Workout(view) => {
            let estimated = match view.certainty {
                spur_core::ride::Certainty::Estimated => " · estimated",
                spur_core::ride::Certainty::Known | spur_core::ride::Certainty::Unknown => "",
            };
            let block = format!(
                "Block {} of {} · ends {}{estimated}",
                view.block.saturating_add(1),
                view.blocks(),
                ends_at(view.ends_at_ms, input.offset_s)
            );
            (view.workout.name().to_string(), block)
        }
        Phase::Paused(view) => {
            let block = format!(
                "Paused · block {} of {}",
                view.block.saturating_add(1),
                view.blocks()
            );
            (view.workout.name().to_string(), block)
        }
        Phase::Finished(_) => (chosen(), text("Finished")),
        Phase::FreeRide(ride) => (
            text("Free ride"),
            format!("{} ridden", clock(ride.ridden_shown_s)),
        ),
    }
}

// why: what Settings shows above the overlay's switches: whether Zwift is there, then what Musette follows. It says less than the menu's lines, and nothing a clock moves, because the window is told each time it changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub connected: bool,
    pub title: String,
    pub detail: String,
}

impl Default for Status {
    fn default() -> Status {
        Status {
            connected: false,
            title: "Waiting for Zwift".to_owned(),
            detail: "Connects when Zwift opens.".to_owned(),
        }
    }
}

fn following(input: &MenuInput<'_>) -> String {
    if let Some(interval) = input.snapshot.interval {
        let name = plan_name(input.plan).unwrap_or_else(|| "Zwift workout".to_owned());
        return if interval.paused {
            format!("{name}, paused")
        } else {
            format!("{name}, following Zwift’s display")
        };
    }
    let name = || plan_name(input.plan).unwrap_or_else(|| "No workout running".to_owned());
    match &input.snapshot.phase {
        Phase::WaitingForZwift | Phase::Reconnecting => String::new(),
        Phase::Connected | Phase::NumbersOnly(NumbersOnly::NoPlan) => name(),
        Phase::NumbersOnly(NumbersOnly::NotStarted) => format!("{}, not started", name()),
        Phase::NumbersOnly(NumbersOnly::CannotFollow { name, .. }) => {
            format!("{name}, live numbers only")
        }
        Phase::Workout(view) => format!(
            "{}, block {} of {}",
            view.workout.name(),
            view.block.saturating_add(1),
            view.blocks()
        ),
        Phase::Paused(view) => format!("{}, paused", view.workout.name()),
        Phase::Finished(_) => format!("{}, finished", name()),
        Phase::FreeRide(_) => "Free ride".to_owned(),
    }
}

pub fn card(input: &MenuInput<'_>) -> Status {
    match &input.snapshot.phase {
        Phase::WaitingForZwift => Status::default(),
        Phase::Reconnecting => Status {
            connected: false,
            title: "Zwift closed".to_owned(),
            detail: "Waiting for it to open again.".to_owned(),
        },
        Phase::Connected
        | Phase::NumbersOnly(_)
        | Phase::Workout(_)
        | Phase::Paused(_)
        | Phase::Finished(_)
        | Phase::FreeRide(_) => Status {
            connected: true,
            title: "Zwift connected".to_owned(),
            detail: following(input),
        },
    }
}
