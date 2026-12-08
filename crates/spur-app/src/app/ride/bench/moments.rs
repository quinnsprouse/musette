use super::kind::Kind;
use crate::app::ride::face::Face;
use crate::app::ride::replay::{REPLAY_EPOCH_MS, Replay, Script};
use crate::app::ride::stories::{STORIES, board_config};
use spur_core::ride::Ride;

// why: a moment's change is looked for this far back from its story's second; a state that has held longer than this plays from the story's own second.
pub const TURN_WINDOW_S: u32 = 60;
// why: playing into a moment starts this long before its change, enough to see the state it leaves and short enough not to wait.
pub const LEAD_S: u32 = 3;
// why: the walk stops here whatever a story says; the longest script is a little over two hours.
pub const MAX_WALK_S: u32 = 14_400;

// why: one marked moment of a workout: a story of the overlay, named by its leaf, and the second where what it shows began.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub name: &'static str,
    pub second: u32,
    pub turn: u32,
}

impl Moment {
    // why: playing into a moment starts a little before its change, never before the ride.
    pub fn from(self) -> u32 {
        self.turn.saturating_sub(LEAD_S)
    }
}

// why: "Overlay/Change/2 Bar opens" reads "Bar opens"; the number only orders the stories.
pub fn chip_name(name: &'static str) -> &'static str {
    let leaf = name.rsplit('/').next().unwrap_or(name);
    match leaf.split_once(' ') {
        Some((number, rest)) if number.chars().all(|c| c.is_ascii_digit()) => rest,
        Some(_) | None => leaf,
    }
}

fn kind_at(ride: &Ride, at_ms: u64) -> Kind {
    Kind::of(&Face::with_plan(&ride.snapshot(at_ms), ride.plan()))
}

fn ms(second: u32) -> u64 {
    u64::from(second).saturating_mul(1_000)
}

// why: every second up to `until` where what the overlay shows changed in kind, from one pass over the script, built the way a story's fixture is. Second 0 counts when the script's first events change the empty ride.
pub fn changes(script: &Script, until: u32) -> Vec<u32> {
    let mut ride = Ride::new(board_config());
    let mut replay = Replay::new(script, REPLAY_EPOCH_MS);
    let mut was = kind_at(&ride, REPLAY_EPOCH_MS);
    let mut changes = Vec::new();
    for second in 0..=until.min(MAX_WALK_S) {
        let at_ms = REPLAY_EPOCH_MS.saturating_add(ms(second));
        for event in replay.due(at_ms) {
            ride.apply(event);
        }
        let now = kind_at(&ride, at_ms);
        if now != was {
            changes.push(second);
        }
        was = now;
    }
    changes
}

// why: the last change at or before `second`, within the window; otherwise the second itself.
pub fn turn(changes: &[u32], second: u32) -> u32 {
    let earliest = second.saturating_sub(TURN_WINDOW_S);
    changes
        .iter()
        .rev()
        .copied()
        .find(|change| *change <= second && *change >= earliest)
        .unwrap_or(second)
}

// why: the stories ridden on this script, in time order, each with its turn.
pub fn moments(script: &Script) -> Vec<Moment> {
    let mut stories: Vec<(&'static str, u32)> = STORIES
        .iter()
        .filter(|story| story.script.name == script.name)
        .map(|story| (story.name, story.second))
        .collect();
    stories.sort_by_key(|(_, second)| *second);
    let until = stories.iter().map(|(_, second)| *second).max().unwrap_or(0);
    let changes = changes(script, until);
    stories
        .into_iter()
        .map(|(name, second)| Moment {
            name: chip_name(name),
            second,
            turn: turn(&changes, second),
        })
        .collect()
}
