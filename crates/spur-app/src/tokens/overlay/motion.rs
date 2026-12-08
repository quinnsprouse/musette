use rune::{Anim, AnimExt, Beat, Easing, Spring};

// why: the resting fade: full strength comes back at once under the pointer, and leaves a moment after it goes (the pinned-bar board: "a few seconds after the pointer leaves").
pub const HOVER_ENTER: Spring = Spring::new(0.18, 0.0);
const HOVER_LEAVE: Spring = Spring::new(0.6, 0.0);
const HOVER_LEAVE_AFTER_S: f32 = 1.5;

pub fn hover_leave() -> Anim {
    HOVER_LEAVE.delay(HOVER_LEAVE_AFTER_S)
}

// why: resting is "less glass, less colour, less contrast": the tint and the effort icon at these shares of full strength.
pub const GLASS_REST: f32 = 0.55;
pub const ICON_REST: f32 = 0.85;

// why: the finish is a hand-over, not a party: the letters of "Done" drop in one after another, each part of the bar arrives a beat after the one on its left, the profile's blocks take their colours in the order they were ridden, and the line under them lands last.
pub const FINISH_GAP: f32 = 0.05;
pub const FINISH_BEAT: f32 = 0.045;
pub const LETTER_STAGGER: f32 = 0.035;
// why: the tick is wiped in from its leading edge once the badge has landed, so it reads as drawn.
pub const TICK_DRAW: Spring = Spring::new(0.34, 0.0);
pub const TICK_DELAY: f32 = 0.18;
// why: each block's colour grows out of the middle of its grey, a touch large, and settles; it holds there, so it costs no frames after. It scales and never fades, so a colour is at full strength whenever it shows. Under Reduce Motion a sequence lands on its last pose at once.
pub const TALLY_BEATS: &[Beat] = &[
    Beat::new(0.0).scale(0.0),
    Beat::new(0.2).scale(1.1).easing(Easing::EASE_OUT),
    Beat::new(0.42).scale(1.0),
];
pub const TALLY_START: f32 = 0.28;
pub const TALLY_STAGGER: f32 = 0.032;
// why: a workout of many blocks still finishes its tally in about a second.
pub const TALLY_MOST: f32 = 0.9;
