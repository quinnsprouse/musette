use super::super::replay::{Cue, Script};
use super::super::scripts::{cadence, heart, none, power};
use spur_core::ride::{LogLine, Sensor};
use spur_core::workout::{Block, NumbersOnlyReason};

// why: made-up rides for the board's states, written for an FTP of 245 W so the targets read as the boards draw them. Times are seconds from the start; Zwift's start line lands at second 0.
fn efforts() -> Vec<Block> {
    vec![
        Block::steady(100, 500),
        Block::steady(100, 650),
        Block::steady(100, 820),
        Block::steady(100, 910),
        Block::steady(100, 1000),
        Block::steady(100, 1130),
        Block::steady(100, 1300),
    ]
}

// why: one block of each effort, ridden on target, so each quiet pill can be frozen mid-block.
pub const EFFORTS: Script = Script {
    name: "efforts",
    title: "Every effort",
    cannot_follow: None,
    blocks: efforts,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(123, 100)),
        (0, heart(112, 700)),
        (0, cadence(88, 700)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (100, power(159, 100)),
        (200, power(201, 100)),
        (300, power(223, 100)),
        (400, power(245, 100)),
        (500, power(277, 100)),
        (600, power(319, 100)),
    ],
};

fn change() -> Vec<Block> {
    vec![
        Block::warm_up(60, 450, 650),
        Block::steady(240, 1000).in_set(1, 5),
        Block::steady(120, 500),
        Block::steady(240, 1000).in_set(2, 5),
        Block::steady(120, 500),
        Block::steady(240, 1000).in_set(3, 5),
        Block::steady(120, 500),
        Block::steady(240, 1000).in_set(4, 5),
        Block::steady(120, 500),
        Block::steady(240, 1000).in_set(5, 5),
        Block::cool_down(120, 600, 400),
    ]
}

// why: the board's block change: recovery, the bar opening ten seconds out, the fourth threshold set starting, the bar folding away, then the rider sagging under target until the nudge.
pub const CHANGE: Script = Script {
    name: "change",
    title: "Five by four",
    cannot_follow: None,
    blocks: change,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(140, 60)),
        (0, heart(121, 1140)),
        (0, cadence(86, 1140)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (60, power(246, 240)),
        (300, power(126, 120)),
        (420, power(246, 240)),
        (660, power(126, 120)),
        (780, power(246, 240)),
        (1020, power(126, 120)),
        (1140, power(238, 8)),
        (1140, heart(134, 60)),
        (1140, cadence(92, 160)),
        (1148, power(244, 50)),
        (1198, power(221, 102)),
        (1200, heart(149, 100)),
    ],
};

fn ramp() -> Vec<Block> {
    vec![
        Block::warm_up(60, 450, 600),
        Block::ramp(300, 612, 1061).with_cadence(95),
        Block::cool_down(120, 600, 400),
    ]
}

// why: a target that climbs through the block, so the bar reads "150 to 260 W" and the profile draws a slope.
pub const RAMP: Script = Script {
    name: "ramp",
    title: "Ramp",
    cannot_follow: None,
    blocks: ramp,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(130, 60)),
        (0, heart(118, 480)),
        (0, cadence(92, 480)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (60, power(162, 60)),
        (120, power(184, 60)),
        (180, power(205, 60)),
        (200, Cue::Bar(true)),
        (240, power(228, 60)),
        (300, power(250, 60)),
    ],
};

fn long() -> Vec<Block> {
    vec![
        Block::warm_up(60, 450, 650),
        Block::steady(7200, 700),
        Block::cool_down(120, 600, 400),
    ]
}

// why: a two-hour block, so the countdown passes 99:59 and reads in hours and minutes.
pub const LONG: Script = Script {
    name: "long",
    title: "Long endurance",
    cannot_follow: None,
    blocks: long,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(140, 60)),
        (0, heart(124, 1200)),
        (0, cadence(87, 1200)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (60, power(172, 1140)),
        (1050, Cue::Bar(true)),
    ],
};

fn short() -> Vec<Block> {
    vec![
        Block::warm_up(60, 450, 650),
        Block::steady(30, 1300).in_set(1, 4),
        Block::steady(30, 500),
        Block::steady(30, 1300).in_set(2, 4),
        Block::steady(30, 500),
        Block::steady(30, 1300).in_set(3, 4),
        Block::steady(30, 500),
        Block::steady(30, 1300).in_set(4, 4),
        Block::cool_down(60, 600, 400),
    ]
}

// why: thirty-second blocks are too short for the bar, so only the pill inverts, for the last three seconds.
pub const SHORT: Script = Script {
    name: "short",
    title: "Thirty thirties",
    cannot_follow: None,
    blocks: short,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(140, 60)),
        (0, heart(126, 360)),
        (0, cadence(90, 360)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (60, power(318, 30)),
        (90, power(124, 30)),
        (120, power(320, 30)),
        (150, power(125, 30)),
    ],
};

fn finish() -> Vec<Block> {
    vec![
        Block::warm_up(60, 450, 650),
        Block::steady(60, 1000).in_set(1, 5),
        Block::steady(30, 500),
        Block::steady(60, 1000).in_set(2, 5),
        Block::steady(30, 500),
        Block::steady(60, 1000).in_set(3, 5),
        Block::steady(30, 500),
        Block::steady(60, 1000).in_set(4, 5),
        Block::steady(30, 500),
        Block::steady(60, 1000).in_set(5, 5),
        Block::steady(30, 500),
        Block::cool_down(60, 600, 400),
    ]
}

// why: the whole workout ridden to its end at 9:30, then on past it: the finish bar, the Done pill, and a minute later free ride.
pub const FINISH: Script = Script {
    name: "finish",
    title: "Five by one",
    cannot_follow: None,
    blocks: finish,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(135, 60)),
        (0, heart(128, 720)),
        (0, cadence(91, 720)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (60, power(247, 60)),
        (120, power(124, 30)),
        (150, power(246, 60)),
        (210, power(126, 30)),
        (240, power(244, 60)),
        (300, power(122, 30)),
        (330, power(245, 60)),
        (390, power(125, 30)),
        (420, power(243, 60)),
        (480, power(123, 30)),
        (510, power(143, 10)),
        (520, power(135, 10)),
        (530, power(127, 10)),
        (540, power(119, 10)),
        (550, power(111, 10)),
        (560, power(103, 10)),
        (570, power(120, 150)),
    ],
};

fn free() -> Vec<Block> {
    vec![
        Block::warm_up(60, 450, 650),
        Block::steady(600, 650),
        Block::cool_down(60, 600, 400),
    ]
}

// why: the rider leaves the workout early, which is a quit, so it goes straight to free ride with no celebration.
pub const FREE: Script = Script {
    name: "free",
    title: "Endurance",
    cannot_follow: None,
    blocks: free,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(140, 60)),
        (0, heart(122, 600)),
        (0, cadence(89, 600)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (60, power(178, 540)),
        (240, Cue::Log(LogLine::WorkoutFinished)),
        (400, Cue::Bar(true)),
    ],
};

// why: a route workout, which Musette can name but not time.
pub const ROUTE: Script = Script {
    name: "route",
    title: "Island loop",
    cannot_follow: Some(NumbersOnlyReason::RouteBased),
    blocks: none,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(182, 120)),
        (0, heart(131, 120)),
        (0, cadence(90, 120)),
    ],
};

// why: each reading stops in turn, cadence with the bar open, then heart rate and power in the quiet pill, so every held and every dash can be frozen.
pub const MISSING: Script = Script {
    name: "missing",
    title: "Tempo",
    cannot_follow: None,
    blocks: long,
    cues: &[
        (0, Cue::Zwift(true)),
        (0, Cue::Choose),
        (0, power(140, 60)),
        (0, heart(132, 200)),
        (0, cadence(90, 100)),
        (2, Cue::Log(LogLine::WorkoutStarted)),
        (60, power(171, 240)),
        (90, Cue::Bar(true)),
        (100, Cue::Drop(Sensor::Cadence)),
        (150, Cue::Bar(false)),
        (200, Cue::Drop(Sensor::HeartRate)),
        (300, Cue::Drop(Sensor::Power)),
    ],
};
