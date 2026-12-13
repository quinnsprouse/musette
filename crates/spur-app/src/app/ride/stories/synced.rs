use super::{board_config, spec};
use crate::app::ride::{Overlay, now_ms};
use rune::{Playground, Story, Tx};
use spur_core::ride::{BarRequest, Event, LogLine, Sensor};
use spur_core::workout::{NumbersOnlyReason, Plan};
use spur_core::zwift_hud::{Instruction, Interval};
use std::sync::{Arc, OnceLock};

// why: the moments a synced workout needs to reproduce without a trainer, a workout file, a running game or permission to capture a window.
const ACTIVE: Interval = Interval {
    instruction: Instruction::Interval,
    paused: false,
    left_s: 18,
    target_watts: 171,
    power: Some(178),
    profile: None,
    workout_left_s: Some(3_859),
};
const PAUSE: Interval = Interval {
    instruction: Instruction::WarmUp,
    paused: true,
    left_s: 68,
    target_watts: 86,
    power: None,
    profile: None,
    workout_left_s: Some(5_289),
};

#[derive(Clone, Copy)]
struct Moment {
    name: &'static str,
    frame: Option<Interval>,
    bar: bool,
    sensor: Option<u32>,
}

const PILL: Moment = Moment {
    name: "Overlay/Synced/Live watts",
    frame: Some(ACTIVE),
    bar: false,
    sensor: None,
};
const CHART: &str = "Overlay/Synced/Workout profile";

fn chart() -> Option<Interval> {
    use spur_core::zwift_hud::{Label, read};
    // why: measured label positions in thousandths of the game frame. No screen or image fixture is needed.
    const SCALE: u16 = 1_000;
    let fraction = |value: u16| f64::from(value) / f64::from(SCALE);
    let word = |text, x, y, h| Label {
        text,
        center_x: fraction(x),
        center_y: fraction(y),
        height: fraction(h),
    };
    let row = |text, y| word(text, 145, y, 19);
    read([
        word("Finish in 49:10", 122, 124, 25),
        word("76w", 397, 220, 47),
        word("FOR 4 min", 398, 253, 26),
        word("2:09", 585, 170, 23),
        row("2min @ 76w", 154),
        row("4min @ 179w", 176),
        row("3min @ 171w", 200),
        row("1min @ 167w", 222),
        row("4min @ 76w", 245),
        row("4min @ 179w", 269),
        row("3min @ 171w", 291),
        row("1min @ 167w", 314),
        word("4 min @ 76w", 138, 350, 25),
        row("4min @ 179w", 387),
        row("3min @ 171w", 409),
        row("1min @ 167w", 433),
        row("4min @ 76w", 454),
        row("4min @ 179w", 475),
        row("3min @ 171w", 497),
        row("+10 more", 519),
        row("*15/32", 544),
    ])
}

const MOMENTS: &[Moment] = &[
    Moment {
        name: "Overlay/Synced/Name only",
        frame: None,
        ..PILL
    },
    Moment {
        name: "Overlay/Synced/Paused",
        frame: Some(PAUSE),
        ..PILL
    },
    PILL,
    Moment {
        name: "Overlay/Synced/Bar",
        bar: true,
        ..PILL
    },
    Moment {
        name: "Overlay/Synced/Bluetooth returns",
        sensor: Some(0),
        ..PILL
    },
];

fn make(moment: Moment) -> Overlay {
    let mut tx = Tx::default();
    let now = now_ms();
    let start = now.saturating_sub(120_000);
    let mut overlay = Overlay::new(board_config(), start);
    overlay.apply(Event::ZwiftConnected { at_ms: start });
    overlay.apply(Event::PlanChosen {
        plan: Plan::NumbersOnly {
            name: Arc::from("Ericsson +2"),
            reason: NumbersOnlyReason::NotFound,
        },
        at_ms: start,
    });
    overlay.apply(Event::Log {
        line: LogLine::WorkoutStarted,
        stamp_s: start / 1_000,
        arrived_ms: start,
    });
    if moment.bar {
        overlay.apply(Event::Bar {
            request: BarRequest::Open,
            at_ms: now,
        });
    }
    if moment.name == CHART {
        overlay.apply(Event::Reading {
            sensor: Sensor::Cadence,
            value: 82,
            at_ms: now,
        });
    }
    if let Some(value) = moment.sensor {
        overlay.apply(Event::Reading {
            sensor: Sensor::Power,
            value,
            at_ms: now,
        });
    }
    let sent = Arc::new(OnceLock::new());
    let received = Arc::clone(&sent);
    let capture = Arc::new(move |request| {
        sent.get_or_init(|| request);
    });
    overlay.attach_window(capture, moment.frame.is_some(), &mut tx);
    if let Some(request) = received.get() {
        overlay.receive_window(request, Ok(moment.frame), &mut tx);
    }
    overlay
}

pub(super) fn names() -> impl Iterator<Item = &'static str> {
    MOMENTS.iter().map(|moment| moment.name).chain([CHART])
}

pub(super) fn playground<S: 'static>(playground: Playground<S>) -> Playground<S> {
    let playground = playground.story(Story::overlay(CHART, &spec(), || {
        make(Moment {
            name: CHART,
            frame: chart(),
            bar: true,
            sensor: Some(90),
        })
    }));
    MOMENTS.iter().fold(playground, |playground, &moment| {
        playground.story(Story::overlay(moment.name, &spec(), move || make(moment)))
    })
}
