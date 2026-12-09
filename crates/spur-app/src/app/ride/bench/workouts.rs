use crate::app::ride::pill::rides::{
    CHANGE, EFFORTS, FINISH, FREE, LONG, MISSING, RAMP, ROUTE, SHORT,
};
use crate::app::ride::replay::Script;
use crate::app::ride::scripts::{DEMO, FLOOR, FOUND, NUMBERS, WAITING};

// why: a scripted ride as the Workout row offers it: its chip and one line on what it shows.
pub struct Workout {
    pub script: &'static Script,
    pub chip: &'static str,
    pub about: &'static str,
}

const fn workout(script: &'static Script, chip: &'static str, about: &'static str) -> Workout {
    Workout {
        script,
        chip,
        about,
    }
}

// why: every script in `SCRIPTS`, in the order the bench offers them; the first is the one a launch plays.
pub const WORKOUTS: [Workout; 14] = [
    workout(
        &CHANGE,
        "Block change",
        "A recovery ends: the bar opens, the next set starts, the bar folds, then a nudge",
    ),
    workout(
        &EFFORTS,
        "Every effort",
        "One block in each of the seven efforts",
    ),
    workout(&RAMP, "Ramp", "A target that climbs through the block"),
    workout(
        &SHORT,
        "Short blocks",
        "Thirty-second blocks, too short for the bar",
    ),
    workout(
        &LONG,
        "Long block",
        "A two-hour block, so the countdown passes 99:59",
    ),
    workout(
        &FINISH,
        "Finish",
        "The last block, the finish bar, Done, then free ride",
    ),
    workout(
        &FREE,
        "Leaving early",
        "Quitting the workout goes straight to free ride",
    ),
    workout(
        &MISSING,
        "Dropouts",
        "Cadence, heart rate and power each stop in turn",
    ),
    workout(
        &DEMO,
        "Whole ride",
        "A pause, two dropouts, the finish and Zwift quitting",
    ),
    workout(
        &FLOOR,
        "Hand start",
        "The rider starts it, so the position is estimated",
    ),
    workout(
        &NUMBERS,
        "No workout",
        "Zwift and sensors, nothing to follow",
    ),
    workout(&ROUTE, "Route", "A workout Musette can name but not time"),
    workout(&WAITING, "No Zwift", "Zwift is not running"),
    workout(
        &FOUND,
        "Zwift found",
        "Waiting, then Zwift connected, then the numbers",
    ),
];

pub fn of(script: &Script) -> Option<(usize, &'static Workout)> {
    WORKOUTS
        .iter()
        .enumerate()
        .find(|(_, workout)| workout.script.name == script.name)
}
