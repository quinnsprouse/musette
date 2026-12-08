use super::overlay::Overlay;
use super::panel::{Spot, sized, spec};
use super::pill::rides::{CHANGE, EFFORTS, FINISH, SHORT};
use super::replay::{Cue, REPLAY_EPOCH_MS, Replay, Script};
use super::scripts::{DEMO, cadence, heart, power};
use super::stories::board_config;
use crate::tokens;
use rune::{Play, Playground, Story};
use spur_core::ride::{BarRequest, Event, LogLine, OverlayRequest};
use spur_core::workout::Block;
use std::time::Duration;

// why: one thing that happens to the ride during a motion story: the script played on to a second, the rider's bar hotkey, or the hide shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    To(u32),
    Bar(bool),
    Hide(bool),
}

// why: a motion story plays a real change on the overlay's own view and state, from a scripted ride frozen at `start`, each step at its time in milliseconds after the story opens; R replays it and a recording plays it.
pub struct Moving {
    pub name: &'static str,
    pub script: &'static Script,
    pub start: u32,
    pub spot: Spot,
    pub steps: &'static [(u16, Step)],
}

const fn moving(
    name: &'static str,
    script: &'static Script,
    start: u32,
    spot: Spot,
    steps: &'static [(u16, Step)],
) -> Moving {
    Moving {
        name,
        script,
        start,
        spot,
        steps,
    }
}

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

const OPEN_CLOSE: &[(u16, Step)] = &[(500, Step::Bar(true)), (2500, Step::Bar(false))];

pub const MOVING: &[Moving] = &[
    moving(
        "Overlay/Motion/Open and close, top centre",
        &EFFORTS,
        450,
        Spot::TopCentre,
        OPEN_CLOSE,
    ),
    moving(
        "Overlay/Motion/Open and close, top left",
        &EFFORTS,
        450,
        Spot::TopLeft,
        OPEN_CLOSE,
    ),
    moving(
        "Overlay/Motion/Open and close, top right",
        &EFFORTS,
        450,
        Spot::TopRight,
        OPEN_CLOSE,
    ),
    moving(
        "Overlay/Motion/Bar opens at a block's end",
        &CHANGE,
        1129,
        Spot::TopCentre,
        &[(500, Step::To(1130))],
    ),
    moving(
        "Overlay/Motion/Bar folds into the next block",
        &CHANGE,
        1147,
        Spot::TopCentre,
        &[(500, Step::To(1148))],
    ),
    moving(
        "Overlay/Motion/Digits in the bar",
        &CHANGE,
        1131,
        Spot::TopCentre,
        &[
            (500, Step::To(1132)),
            (1500, Step::To(1133)),
            (2500, Step::To(1134)),
        ],
    ),
    moving(
        "Overlay/Motion/Digits in the pill",
        &EFFORTS,
        438,
        Spot::TopCentre,
        &[
            (500, Step::To(439)),
            (1500, Step::To(440)),
            (2500, Step::To(441)),
        ],
    ),
    moving(
        "Overlay/Motion/Block change in the bar",
        &CHANGE,
        1138,
        Spot::TopCentre,
        &[
            (500, Step::To(1139)),
            (1500, Step::To(1140)),
            (2500, Step::To(1141)),
        ],
    ),
    moving(
        "Overlay/Motion/Effort change in the pill",
        &SHORT,
        88,
        Spot::TopCentre,
        &[
            (500, Step::To(89)),
            (1500, Step::To(90)),
            (2500, Step::To(91)),
        ],
    ),
    moving(
        "Overlay/Motion/Nudge in and out",
        &SAG,
        104,
        Spot::TopCentre,
        &[(500, Step::To(106)), (2000, Step::To(116))],
    ),
    moving(
        "Overlay/Motion/Number lost and regained",
        &DEMO,
        149,
        Spot::TopCentre,
        &[
            (500, Step::To(151)),
            (1500, Step::To(153)),
            (2500, Step::To(160)),
        ],
    ),
    moving(
        "Overlay/Motion/Hide and show",
        &EFFORTS,
        450,
        Spot::TopCentre,
        &[(500, Step::Hide(true)), (2000, Step::Hide(false))],
    ),
    moving(
        "Overlay/Motion/Pause and resume",
        &DEMO,
        99,
        Spot::TopCentre,
        &[(500, Step::To(100)), (2000, Step::To(122))],
    ),
    moving(
        "Overlay/Motion/Reconnecting",
        &DEMO,
        429,
        Spot::TopCentre,
        &[(500, Step::To(430))],
    ),
    moving(
        "Overlay/Motion/Finish",
        &FINISH,
        569,
        Spot::TopCentre,
        &[(500, Step::To(570)), (3500, Step::To(590))],
    ),
];

fn ms(second: u32) -> u64 {
    REPLAY_EPOCH_MS.saturating_add(u64::from(second).saturating_mul(1_000))
}

// why: the overlay with its script still to play, standing at `start`, so a step moves it on through the same tick a live ride uses and the morph is set where the snapshot is settled.
fn made(story: &Moving) -> Overlay {
    let mut overlay = Overlay::new(board_config(), REPLAY_EPOCH_MS)
        .with_replay(Replay::new(story.script, REPLAY_EPOCH_MS));
    overlay.set_spot(story.spot);
    overlay.tick(ms(story.start));
    overlay
}

pub fn apply(overlay: &mut Overlay, step: Step) {
    let at_ms = overlay.taken_ms();
    match step {
        Step::To(second) => {
            overlay.tick(ms(second));
        }
        Step::Bar(open) => {
            let request = if open {
                BarRequest::Open
            } else {
                BarRequest::Close
            };
            overlay.apply(Event::Bar { request, at_ms });
            overlay.settle(at_ms);
        }
        Step::Hide(hide) => {
            let request = if hide {
                OverlayRequest::Hide
            } else {
                OverlayRequest::Show
            };
            overlay.apply(Event::Overlay { request, at_ms });
            overlay.settle(at_ms);
        }
    }
}

// why: a step on the stage's clock is not input, so it asks for its motion, as the overlay's own timer commits have it.
fn play(_: &mut Overlay, play: &mut Play<'_, Overlay>, steps: &'static [(u16, Step)]) {
    for (at, step) in steps.iter().copied() {
        play.after(seconds(at).as_secs_f64(), move |overlay, play| {
            play.animated();
            apply(overlay, step);
        });
    }
}

pub fn names() -> impl Iterator<Item = &'static str> {
    MOVING.iter().map(|story| story.name)
}

// why: when each step of a story happens, in seconds after it opens, so a recording knows which frames hold motion.
pub fn times(story: &Moving) -> Vec<f32> {
    story
        .steps
        .iter()
        .map(|(at, _)| seconds(*at).as_secs_f32())
        .collect()
}

fn seconds(ms: u16) -> Duration {
    Duration::from_millis(u64::from(ms))
}

pub(super) fn stage(spot: Spot) -> rune::OverlaySpec<Overlay> {
    match spot {
        Spot::TopCentre => spec(),
        Spot::TopLeft | Spot::TopRight | Spot::BottomLeft | Spot::BottomRight => {
            sized(tokens::STORY_SIDE_PANEL)
        }
    }
}

pub fn playground<S: 'static>(playground: Playground<S>) -> Playground<S> {
    MOVING.iter().fold(playground, |playground, story| {
        let steps = story.steps;
        playground.story(
            Story::overlay(story.name, &stage(story.spot), move || made(story)).trigger(
                'r',
                "Run",
                move |o, p| play(o, p, steps),
            ),
        )
    })
}
