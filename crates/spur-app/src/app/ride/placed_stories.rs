use super::landing::{self, Landing};
use super::motion_stories::stage;
use super::overlay::Overlay;
use super::panel::{Row, Spot};
use super::pill::rides::{CHANGE, EFFORTS};
use super::replay::{Script, fixture_with};
use super::stories::board_config;
use crate::tokens;
use rune::{Playground, Story};

// why: what the rider's hand is doing to the pill: nothing, holding it, or resting the pointer on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    Away,
    Holding,
    Resting,
}

// why: the pill away from the top centre, the pill in the hand and the pill under a resting pointer, which no scripted ride reaches: a spot is the rider's choice, and a carry and a rest are their hand. Each is a ride frozen at one second, stood at its spot.
pub struct Placed {
    pub name: &'static str,
    pub script: &'static Script,
    pub second: u32,
    pub spot: Spot,
    pub hand: Hand,
}

const fn placed(
    name: &'static str,
    script: &'static Script,
    second: u32,
    spot: Spot,
    hand: Hand,
) -> Placed {
    Placed {
        name,
        script,
        second,
        spot,
        hand,
    }
}

pub const PLACED: &[Placed] = &[
    placed(
        "Overlay/Spots/Bottom left",
        &EFFORTS,
        450,
        Spot::BottomLeft,
        Hand::Away,
    ),
    placed(
        "Overlay/Spots/Bottom right, bar",
        &CHANGE,
        1133,
        Spot::BottomRight,
        Hand::Away,
    ),
    placed(
        "Overlay/Carried/Held",
        &EFFORTS,
        450,
        Spot::TopLeft,
        Hand::Holding,
    ),
    placed(
        "Overlay/Hint/Click to open",
        &EFFORTS,
        450,
        Spot::TopCentre,
        Hand::Resting,
    ),
    placed(
        "Overlay/Hint/Click to close",
        &CHANGE,
        1133,
        Spot::TopCentre,
        Hand::Resting,
    ),
    placed(
        "Overlay/Hint/Over a pill along the bottom",
        &EFFORTS,
        450,
        Spot::BottomLeft,
        Hand::Resting,
    ),
];

pub const LANDING_STORY: &str = "Overlay/Carried/Landing spot";

fn made(story: &Placed) -> Overlay {
    let mut overlay = fixture_with(story.script, story.second, board_config());
    overlay.set_spot(story.spot);
    match story.hand {
        Hand::Away => {}
        Hand::Holding => overlay.hold(tokens::LANDING_STORY_GLASS),
        Hand::Resting => overlay.rest_on(),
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
