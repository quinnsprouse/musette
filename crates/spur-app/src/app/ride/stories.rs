use super::panel::spec;
use super::pill::rides::{CHANGE, EFFORTS, FINISH, FREE, LONG, MISSING, RAMP, ROUTE, SHORT};
use super::replay::{Script, fixture_with};
use super::scripts::{DEMO, FLOOR, FOUND, NUMBERS, WAITING};
use crate::tokens::{BOARD_FTP_WATTS, BOARD_MAX_HEART_RATE};
use rune::{Playground, Story};
use spur_core::ride::Config;
use spur_core::zone::{Ftp, HrZones};

#[cfg(feature = "dev")]
mod synced;

// why: `recipes/` may not import core, so the overlay keeps its own story list; each story is a scripted ride frozen at one second, ridden with the boards' FTP and heart zones.
pub struct Fixture {
    pub name: &'static str,
    pub script: &'static Script,
    pub second: u32,
}

const fn at(name: &'static str, script: &'static Script, second: u32) -> Fixture {
    Fixture {
        name,
        script,
        second,
    }
}

pub fn board_config() -> Config {
    Config {
        ftp: Ftp::new(BOARD_FTP_WATTS).unwrap_or_default(),
        heart_zones: HrZones::from_max(BOARD_MAX_HEART_RATE).ok(),
        ..Config::default()
    }
}

pub const STORIES: &[Fixture] = &[
    at("Overlay/Quiet/Recovery", &EFFORTS, 50),
    at("Overlay/Quiet/Endurance", &EFFORTS, 150),
    at("Overlay/Quiet/Tempo", &EFFORTS, 250),
    at("Overlay/Quiet/Sweet spot", &EFFORTS, 350),
    at("Overlay/Quiet/Threshold", &EFFORTS, 450),
    at("Overlay/Quiet/VO2 max", &EFFORTS, 550),
    at("Overlay/Quiet/Anaerobic", &EFFORTS, 650),
    at("Overlay/Change/1 Recovering", &CHANGE, 1100),
    at("Overlay/Change/2 Bar opens", &CHANGE, 1133),
    at("Overlay/Change/3 Next block starts", &CHANGE, 1143),
    at("Overlay/Change/4 Bar folds away", &CHANGE, 1160),
    at("Overlay/Change/5 Nudge up", &CHANGE, 1230),
    at("Overlay/Blocks/Ramp", &RAMP, 150),
    at("Overlay/Blocks/Ramp in the bar", &RAMP, 210),
    at("Overlay/Blocks/Over 99:59", &LONG, 1000),
    at("Overlay/Blocks/Over 99:59 in the bar", &LONG, 1060),
    at("Overlay/Blocks/Short block", &SHORT, 75),
    at("Overlay/Blocks/Short block, last three seconds", &SHORT, 88),
    at("Overlay/Missing/Cadence held", &MISSING, 101),
    at("Overlay/Missing/Cadence gone", &MISSING, 110),
    at("Overlay/Missing/Heart rate held", &MISSING, 201),
    at("Overlay/Missing/Heart rate gone", &MISSING, 210),
    at("Overlay/Missing/Power held", &MISSING, 301),
    at("Overlay/Missing/No power", &MISSING, 310),
    at("Overlay/Zwift/Paused", &DEMO, 110),
    at("Overlay/Zwift/Waiting for Zwift", &WAITING, 0),
    at("Overlay/Zwift/Zwift connected", &FOUND, 4),
    at("Overlay/Zwift/Reconnecting", &DEMO, 432),
    at("Overlay/Estimated/Pill", &FLOOR, 40),
    at("Overlay/Estimated/Bar", &FLOOR, 55),
    at("Overlay/Finish/1 Last seconds", &FINISH, 565),
    at("Overlay/Finish/2 Tally", &FINISH, 571),
    at("Overlay/Finish/3 Finish bar", &FINISH, 585),
    at("Overlay/Finish/4 Done", &FINISH, 600),
    at("Overlay/Free ride/Pill", &FREE, 300),
    at("Overlay/Free ride/Bar", &FREE, 405),
    at("Overlay/Free ride/After the finish", &FINISH, 640),
    at("Overlay/Numbers only/No workout", &NUMBERS, 20),
    at("Overlay/Numbers only/Not started", &FLOOR, 2),
    at("Overlay/Numbers only/Route workout", &ROUTE, 30),
];

pub fn names() -> impl Iterator<Item = &'static str> {
    let names = STORIES
        .iter()
        .map(|story| story.name)
        .chain(super::placed_stories::names())
        .chain(super::offer_stories::names())
        .chain(super::motion_stories::names());
    #[cfg(feature = "dev")]
    let names = names.chain(synced::names());
    names
}

pub fn playground<S: 'static>(playground: Playground<S>) -> Playground<S> {
    let playground = STORIES.iter().fold(playground, |playground, story| {
        let make = move || fixture_with(story.script, story.second, board_config());
        playground.story(Story::overlay(story.name, &spec(), make))
    });
    #[cfg(feature = "dev")]
    let playground = synced::playground(playground);
    let placed = super::placed_stories::playground(playground);
    super::motion_stories::playground(super::offer_stories::playground(placed))
}
