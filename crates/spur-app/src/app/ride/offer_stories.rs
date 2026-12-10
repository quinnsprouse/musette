use super::motion_stories::stage;
use super::overlay::Overlay;
use super::panel::Spot;
use super::pill::rides::FINISH;
use super::replay::{Script, fixture_with};
use super::scripts::{FOUND, NUMBERS, WAITING};
use super::stories::board_config;
use rune::{Playground, Story};
use spur_core::Version;

// why: the version every story offers: made up, and as long as a real one reads.
pub const STORY_VERSION: Version = Version(0, 5, 0);

// why: the pill offering a newer version, which no scripted ride reaches: the offer is the update checker's, not the ride's. Each is a ride frozen at one second with no workout running, stood at its spot and told of the version.
pub struct Offered {
    pub name: &'static str,
    pub script: &'static Script,
    pub second: u32,
    pub spot: Spot,
    // why: the pill after Update is pressed, which says the app is installing the version and has nothing to press.
    pub updating: bool,
}

const fn offered(name: &'static str, script: &'static Script, second: u32, spot: Spot) -> Offered {
    Offered {
        name,
        script,
        second,
        spot,
        updating: false,
    }
}

pub const UPDATING: Offered = Offered {
    updating: true,
    ..offered("Overlay/Update/Updating", &NUMBERS, 20, Spot::TopCentre)
};

pub const OFFERED: &[Offered] = &[
    offered(
        "Overlay/Update/Waiting for Zwift",
        &WAITING,
        0,
        Spot::TopCentre,
    ),
    offered("Overlay/Update/Zwift connected", &FOUND, 4, Spot::TopCentre),
    offered("Overlay/Update/No workout", &NUMBERS, 20, Spot::TopCentre),
    offered("Overlay/Update/Done", &FINISH, 600, Spot::TopCentre),
    offered(
        "Overlay/Update/Riding on after the finish",
        &FINISH,
        640,
        Spot::TopCentre,
    ),
    offered(
        "Overlay/Update/Bottom right",
        &WAITING,
        0,
        Spot::BottomRight,
    ),
];

fn made(story: &Offered) -> Overlay {
    let mut overlay = fixture_with(story.script, story.second, board_config());
    overlay.set_spot(story.spot);
    overlay.offer(Some(STORY_VERSION));
    if story.updating {
        overlay.update_began(&mut rune::Tx::default());
    }
    overlay
}

pub fn names() -> impl Iterator<Item = &'static str> {
    OFFERED.iter().chain([&UPDATING]).map(|story| story.name)
}

pub fn playground<S: 'static>(playground: Playground<S>) -> Playground<S> {
    let stories = OFFERED.iter().chain([&UPDATING]);
    stories.fold(playground, |playground, story| {
        playground.story(Story::overlay(story.name, &stage(story.spot), move || {
            made(story)
        }))
    })
}
