use super::landing::{self, Landing};
use super::motion_stories::stage;
use super::overlay::Overlay;
use super::panel::{Row, Spot};
use super::pill::rides::{CHANGE, EFFORTS};
use super::replay::{Script, fixture_with};
use super::stories::board_config;
use crate::tokens;
use rune::{Playground, Story};

// why: the pill away from the top centre and the pill in the hand, which no scripted ride reaches: a spot is the rider's choice and a carry is their hand. Each is a ride frozen at one second, stood at its spot.
pub struct Placed {
    pub name: &'static str,
    pub script: &'static Script,
    pub second: u32,
    pub spot: Spot,
    pub held: bool,
}

const fn placed(
    name: &'static str,
    script: &'static Script,
    second: u32,
    spot: Spot,
    held: bool,
) -> Placed {
    Placed {
        name,
        script,
        second,
        spot,
        held,
    }
}

pub const PLACED: &[Placed] = &[
    placed(
        "Overlay/Spots/Bottom left",
        &EFFORTS,
        450,
        Spot::BottomLeft,
        false,
    ),
    placed(
        "Overlay/Spots/Bottom right, bar",
        &CHANGE,
        1133,
        Spot::BottomRight,
        false,
    ),
    placed("Overlay/Carried/Held", &EFFORTS, 450, Spot::TopLeft, true),
];

pub const LANDING_STORY: &str = "Overlay/Carried/Landing spot";

fn made(story: &Placed) -> Overlay {
    let mut overlay = fixture_with(story.script, story.second, board_config());
    overlay.set_spot(story.spot);
    if story.held {
        overlay.hold(tokens::LANDING_STORY_GLASS);
    }
    overlay
}

pub fn names() -> impl Iterator<Item = &'static str> {
    PLACED.iter().map(|story| story.name).chain([LANDING_STORY])
}

pub fn playground<S: 'static>(playground: Playground<S>) -> Playground<S> {
    let playground = PLACED.iter().fold(playground, |playground, story| {
        playground.story(Story::overlay(story.name, &stage(story.spot), move || {
            made(story)
        }))
    });
    playground.story(Story::overlay(LANDING_STORY, &landing::spec(), || {
        Landing::marked(Row::Top, Spot::TopRight, tokens::LANDING_STORY_GLASS)
    }))
}
