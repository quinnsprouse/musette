use super::super::{SPACE_L, SPACE_M, SPACE_S, SPACE_XL, SPACE_XS};
use super::PILL_HEIGHT;
use rune::{Beat, Easing, Spring};

// why: the pill is a thing you can pick up. A press squeezes it, as a held button gives; the wide bar gives less, because the same share of it is many more points.
pub const PRESS_PILL: f32 = 0.97;
pub const PRESS_BAR: f32 = 0.99;

// why: a press that travels less than this is a click, which opens the bar or shuts it; past it the pill is picked up. A little more than the system's four points, for a hand reaching from a bike.
pub const CLICK_SLOP: f32 = 6.0;

// why: dropped, the pill springs to the nearest spot with a little overshoot, the way a thing let go settles.
pub const SETTLE: Spring = Spring::new(0.45, 0.2);
// why: the strip's own window moves for a change of row, stepped from the overlay's poll at about a frame of a 120 Hz screen, until the spring is within half a point.
pub const SETTLE_STEP_MS: u64 = 8;
pub const SETTLE_REST: f32 = 0.5;
// why: how far outside the pill's strip a pointer is already listened for, so the pill answers the moment the pointer arrives.
pub const POINTER_REACH: f32 = 48.0;

// why: a flick carries: the pill lands where it would be this long after the release at the speed it had, unless the pointer had already stopped for the second time.
pub const THROW_S: f32 = 0.2;
pub const STILL_MS: u64 = 80;
// why: the pointer's speed is smoothed over its last few moves, the newest counting this much.
pub const PACE_FRESH: f32 = 0.6;

// why: past the edge of where it may rest the pill gives a little and no more: at most this many points, reached slowly, and never more than this share of the room it has.
pub const EDGE_GIVE: f32 = 10.0;
pub const EDGE_PULL: f32 = 0.55;
pub const EDGE_SHARE: f32 = 0.25;

// why: how far the glass stands off the film: resting, open as the bar, and carried. Each is the drop's fall, its blur and how far it is pulled in under the glass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lift {
    Rest,
    Open,
    Carried,
}

impl Lift {
    pub fn drop(self) -> (f32, f32, f32) {
        match self {
            Lift::Rest => (SPACE_XS, SPACE_M, -SPACE_XS),
            Lift::Open => (SPACE_S, SPACE_L, -SPACE_XS),
            Lift::Carried => (SPACE_L, SPACE_XL, -SPACE_S),
        }
    }
}

// why: where a carried pill would land is drawn as its own outline at that spot, faint enough to read as a place and not a second pill.
pub const LANDING_FILL: f32 = 0.18;
pub const LANDING_EDGE: f32 = 0.3;
pub const LANDING_BORDER: f32 = 1.5;
pub const LANDING_FADE: Spring = Spring::new(0.15, 0.0);
// why: the stories' held pill and landing outline, at the size of the quiet pill of a workout.
pub const LANDING_STORY_GLASS: (f32, f32) = (276.0, PILL_HEIGHT);

// why: the finish is felt in the glass itself: it swells by a fortieth as "Done" lands and settles, once, about the spot it rests at.
pub const DONE_BUMP: &[Beat] = &[
    Beat::new(0.0).scale(1.0),
    Beat::new(0.2).scale(1.024).easing(Easing::EASE_OUT),
    Beat::new(0.62).scale(1.0),
];
pub const DONE_BUMP_DELAY: f32 = 0.04;
