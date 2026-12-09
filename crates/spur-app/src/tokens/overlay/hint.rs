use super::super::palette::rgb;
use super::super::{BORDER_S, SPACE_M, SPACE_S, SPACE_XS, SPACE_XXS};
use rune::{Color, Shadow, Spring};
use std::time::Duration;

// why: resting on the pill for this long raises a line under it that says what a click does and names the shortcut; shorter than that, a pointer only passing over raises nothing.
pub const HINT_DWELL: Duration = Duration::from_millis(500);
// why: a small dark chip a little off the glass, so it reads as a note about the pill and not a part of it.
pub const HINT_GAP: f32 = SPACE_M;
pub const HINT_HEIGHT: f32 = 26.0;
pub const HINT_RADIUS: f32 = HINT_HEIGHT / 2.0;
pub const HINT_PAD_LEFT: f32 = 10.0;
pub const HINT_PAD_RIGHT: f32 = SPACE_S;
pub const HINT_WORDS_GAP: f32 = SPACE_M;
// why: the shortcut's keys, each on a cap of its own as a keyboard shows them.
pub const KEYCAP: f32 = 16.0;
pub const KEYCAP_GAP: f32 = SPACE_XXS;
pub const KEYCAP_PAD_X: f32 = 3.0;
pub const KEYCAP_RADIUS: f32 = SPACE_XS;
// why: it comes down out of the glass a few points, a touch small, and goes at once: the answer to a rest should not linger after the pointer has moved on.
pub const HINT_ENTER: Spring = Spring::new(0.2, 0.0);
pub const HINT_EXIT: Spring = Spring::new(0.1, 0.0);
pub const HINT_TRAVEL: f32 = 4.0;
pub const HINT_SCALE: f32 = 0.97;

#[derive(Clone, Copy)]
pub struct HintInk {
    pub fill: Color,
    pub edge: Color,
    pub words: Color,
    pub cap: Color,
    pub key: Color,
}

// why: dark in both appearances, as the pill is, and solid enough that its words read over a bright film without the glass's shade under them.
pub fn hint_ink() -> HintInk {
    HintInk {
        fill: rgb(0x101012).alpha(0.86),
        edge: rgb(0xFFFFFF).alpha(0.1),
        words: rgb(0xFFFFFF).alpha(0.92),
        cap: rgb(0xFFFFFF).alpha(0.14),
        key: rgb(0xFFFFFF).alpha(0.86),
    }
}

pub fn hint_shadow() -> Shadow {
    Shadow {
        y: SPACE_XS,
        blur: HINT_PAD_LEFT,
        spread: -SPACE_XS,
        color: rgb(0x000000).alpha(0.5),
        ..Shadow::default()
    }
}

pub const HINT_BORDER: f32 = BORDER_S;
