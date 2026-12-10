use super::pill::rides::{CHANGE, EFFORTS, FINISH, FREE, LONG, MISSING, RAMP, ROUTE, SHORT};
use super::replay::{Cue, Script};
use spur_core::ride::{LogLine, RiderAction, Sensor};
use spur_core::workout::Block;

// why: made-up rides, data only, that drive the stories, the tests and `--replay`. Times are seconds from the start; nothing here comes from a real log.
pub const SCRIPTS: &[Script] = &[
    DEMO, FLOOR, NUMBERS, WAITING, FOUND, EFFORTS, CHANGE, RAMP, LONG, SHORT, FINISH, FREE, ROUTE,
    MISSING,
];

fn demo_blocks() -> Vec<Block> {
    vec![
        Block::warm_up(60, 450, 650),
        Block::steady(120, 950),
        Block::steady(60, 550),
        Block::steady(45, 1150),
        Block::cool_down(45, 600, 400),
    ]
}

pub fn none() -> Vec<Block> {
    Vec::new()
}

pub const fn power(value: u32, seconds: u32) -> Cue {
    Cue::Steady {
        sensor: Sensor::Power,
        value,
        seconds,
    }
}

pub const fn heart(value: u32, seconds: u32) -> Cue {
    Cue::Steady {
        sensor: Sensor::HeartRate,
        value,
        seconds,
    }
}

pub const fn cadence(value: u32, seconds: u32) -> Cue {
    Cue::Steady {
        sensor: Sensor::Cadence,
        value,
        seconds,
    }
}

// why: a five-block workout Zwift's log starts, with a pause from the menu, a strap that drops for ten seconds, a power meter that drops for ten, the finish, riding on past it, and Zwift quitting.
pub const DEMO: Script = Script {
    name: "demo",
    title: "Demo",
    cannot_follow: None,
    blocks: demo_blocks,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(140, 60)),
        (0, heart(118, 150)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (60, power(195, 140)),
        (100, Cue::Log(LogLine::PauseRequested)),
        (122, Cue::Log(LogLine::ResumeRequested)),
        (150, Cue::Drop(Sensor::HeartRate)),
        (160, heart(150, 290)),
        (200, Cue::Drop(Sensor::Power)),
        (210, power(120, 40)),
        (250, power(230, 200)),
        (430, Cue::Zwift(false)),
    ],
};

// why: the same workout started by the rider's own press, so the position is only estimated.
pub const FLOOR: Script = Script {
    name: "floor",
    title: "Demo",
    cannot_follow: None,
    blocks: demo_blocks,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(150, 120)),
        (0, heart(121, 120)),
        (0, cadence(88, 120)),
        (3, Cue::Press(RiderAction::Start)),
        (50, Cue::Bar(true)),
    ],
};

// why: Zwift running and the sensors talking, with no workout Musette can follow.
pub const NUMBERS: Script = Script {
    name: "numbers",
    title: "Numbers",
    cannot_follow: None,
    blocks: none,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, power(175, 60)),
        (0, heart(132, 60)),
    ],
};

pub const WAITING: Script = Script {
    name: "waiting",
    title: "Waiting",
    cannot_follow: None,
    blocks: none,
    cues: &[],
};

// why: Musette open first and Zwift opened a few seconds later, with the sensors talking from then on.
pub const FOUND: Script = Script {
    name: "found",
    title: "Found",
    cannot_follow: None,
    blocks: none,
    cues: &[
        (3, Cue::Zwift(true)),
        (3, power(120, 60)),
        (3, heart(104, 60)),
    ],
};

fn nudge_blocks() -> Vec<Block> {
    vec![Block::warm_up(60, 450, 650), Block::steady(600, 1000)]
}

// why: a rider who sags under the target for a dozen seconds and comes back, so the nudge chip comes and goes within one story.
pub const SAG: Script = Script {
    name: "sag",
    title: "Threshold",
    cannot_follow: None,
    blocks: nudge_blocks,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(140, 60)),
        (0, heart(131, 200)),
        (0, cadence(89, 200)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (60, power(246, 40)),
        (100, power(219, 12)),
        (112, power(246, 60)),
    ],
};
