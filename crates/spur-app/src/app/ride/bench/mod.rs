mod act;
mod clock;
mod kind;
mod moments;
mod poke;
mod run;
mod state;
mod timeline;
mod tune;
mod view;
mod workouts;

pub use act::{Act, OFF_TARGET_WATTS, apply, hold_at_end};
pub use clock::{BenchClock, Speed};
pub use kind::{BarKind, Kind, Presence, Said};
pub use moments::{LEAD_S, MAX_WALK_S, Moment, TURN_WINDOW_S, changes, chip_name, moments, turn};
pub use poke::{Zwift, zwift};
pub use run::{SHIFT_STEP_S, STEP_S, key, key_act, poll, run, wall_ms};
pub use state::{Bench, SENSORS};
pub use timeline::{MIN_LENGTH_S, Timeline};
pub use tune::{Tune, loop_at};
pub use view::{status, view};
pub use workouts::{WORKOUTS, Workout};

use super::overlay::Overlay;
use super::replay::REPLAY_EPOCH_MS;
use super::stories::board_config;
use rune::{Playground, Stage, Story};

// why: the bench as a story in the Playground, so `look` renders it and a recording can play it headless.
pub const BENCH_STORY: &str = "Overlay/Test bench";
pub const TITLE: &str = "Musette test bench";
// why: the bench is a tool for building Musette, never shipped; a release build says so and stops.
pub const AVAILABLE: bool = cfg!(debug_assertions);
pub const NEEDS_DEBUG: &str = "The test bench needs a debug build: run cargo run -- --bench";

// why: the bench's overlay: the boards' settings, its own clock, and the first workout playing into its first moment. `origin_ms` is the ride time the script's second 0 stands at, so the bar's clock times read from it.
pub fn overlay(origin_ms: u64) -> Overlay {
    let mut overlay = Overlay::new(board_config(), origin_ms).with_bench(Bench::new(origin_ms));
    apply(&mut overlay, Act::Workout(0), 0);
    overlay.tick(overlay.clock_at(0));
    if let Some(bench) = overlay.bench_mut() {
        bench.anchored = false;
    }
    overlay
}

// why: a window's bench reads clock times from the time of day it opened.
pub fn init() -> Overlay {
    overlay(super::now_ms())
}

// why: a story rides at the stories' fixed epoch, so every render is the same.
fn story() -> Overlay {
    overlay(REPLAY_EPOCH_MS)
}

pub fn names() -> impl Iterator<Item = &'static str> {
    std::iter::once(BENCH_STORY)
}

pub fn playground<S: 'static>(playground: Playground<S>) -> Playground<S> {
    playground.story(
        Story::new(BENCH_STORY, story, view)
            .stage(Stage::Fill)
            .poll(poll),
    )
}
