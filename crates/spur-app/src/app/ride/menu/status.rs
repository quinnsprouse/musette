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

// why: two lines that say only what Musette knows, never more.
pub fn status(input: &MenuInput<'_>) -> (String, String) {
    let name = plan_name(input.plan);
    let chosen = || {
        name.clone()
            .unwrap_or_else(|| "No workout running".to_owned())
    };
    let text = |line: &str| line.to_owned();
    match &input.snapshot.phase {
        Phase::WaitingForZwift => (text("Waiting for Zwift"), chosen()),
        Phase::Reconnecting => (
            text("Zwift has closed"),
            text("Waiting for it to open again"),
        ),
        Phase::Connected => (text("Zwift connected"), chosen()),
        Phase::NumbersOnly(NumbersOnly::NoPlan) => (chosen(), text("Live numbers only")),
        Phase::NumbersOnly(NumbersOnly::NotStarted) => (chosen(), text("Not started")),
        Phase::NumbersOnly(NumbersOnly::CannotFollow { name, reason }) => {
            let why = match reason {
                NumbersOnlyReason::DistanceBlock => "Numbers only: it has distance blocks",
                NumbersOnlyReason::RouteBased => "Numbers only: it follows a route",
                NumbersOnlyReason::NotFound => "Numbers only: Musette can't find it",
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
