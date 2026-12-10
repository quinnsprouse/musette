use super::builtin::{Places, places};
use super::replay::{Script, script};
use crate::app::zwift_workouts;
use std::path::{Path, PathBuf};

// why: how this process was started. Only a plain launch and `--replay` put the panel up, and `--bench` opens the bench's own window; every other argument, and a measurement run, starts exactly as Spur does, because the native and performance checks wait for a window.
#[derive(Clone, Copy)]
pub enum Launch<'a> {
    Spur,
    Live,
    Replay(&'static Script),
    UnknownReplay(&'a str),
    // why: the test bench: one window with the overlay's own view inside it, and no live source at all.
    Bench,
}

impl Launch<'_> {
    // why: only a live launch starts the live sources: Zwift's log, the watch for Zwift starting and quitting, Bluetooth and the ride journal. A replay and the bench feed the panel from scripts.
    pub fn starts_sources(self) -> bool {
        match self {
            Launch::Live => true,
            Launch::Spur | Launch::Replay(_) | Launch::UnknownReplay(_) | Launch::Bench => false,
        }
    }
}

pub const REPLAY_FLAG: &str = "--replay";
pub const BENCH_FLAG: &str = "--bench";

// why: `args` leaves out the program's own name; the gate matches the updater's in main.rs.
pub fn launch(args: &[String], measuring: bool) -> Launch<'_> {
    if measuring {
        return Launch::Spur;
    }
    match args {
        [] => Launch::Live,
        // why: what follows `--bench` is for Rune, so the bench renders headless like any app.
        [flag, ..] if flag == BENCH_FLAG => Launch::Bench,
        [flag, name] if flag == REPLAY_FLAG => {
            script(name).map_or(Launch::UnknownReplay(name), Launch::Replay)
        }
        _ => Launch::Spur,
    }
}

// why: only a live launch lists the rider's own Zwift folder, found under the home folder the caller passes; a replay, the bench, a scene, a story or a check keeps its fixtures and never reads the person's Documents.
pub fn workouts_folder(launch: Launch<'_>, home: Option<&Path>) -> Option<PathBuf> {
    match launch {
        Launch::Live => home.map(zwift_workouts),
        Launch::Spur | Launch::Replay(_) | Launch::UnknownReplay(_) | Launch::Bench => None,
    }
}

// why: the same rule for the workouts Zwift ships: only a live launch reads the person's Zwift install.
pub fn builtin_places(launch: Launch<'_>, home: Option<&Path>) -> Option<Places> {
    match launch {
        Launch::Live => home.map(places),
        Launch::Spur | Launch::Replay(_) | Launch::UnknownReplay(_) | Launch::Bench => None,
    }
}
