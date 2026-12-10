use super::super::palette::rgb;
use super::super::{SPACE_L, SPACE_S};
use super::{PILL_CHIP_HEIGHT, PILL_HEIGHT};
use rune::Color;

// why: the update notice sits after everything else on the pill: its words, then two chips the height of the countdown's. Update is solid, as the nudge is; Later is a faint chip, so each reads as a control and neither as the words beside them.
pub const NOTICE_GAP: f32 = SPACE_L;
pub const ACTION_GAP: f32 = SPACE_S;
pub const ACTION_HEIGHT: f32 = PILL_CHIP_HEIGHT;
pub const ACTION_PAD_X: f32 = 11.0;
pub const ACTION_RADIUS: f32 = ACTION_HEIGHT / 2.0;
// why: the last chip sits as far from the pill's end as from its top and bottom, so its round end nests in the pill's.
pub const NOTICE_PAD_RIGHT: f32 = (PILL_HEIGHT - ACTION_HEIGHT) / 2.0;
// why: a pressed chip gives a little more than the glass does, being a much smaller thing.
pub const PRESS_ACTION: f32 = 0.95;

// why: a chip's fill at rest, under the pointer and while pressed. The pill is dark in both appearances, so these have no light twin.
#[derive(Clone, Copy)]
pub struct ActionInk {
    pub fill: Color,
    pub hover: Color,
    pub press: Color,
}

// why: Update dims a step under the pointer and another when pressed; its dark words read on all three.
pub fn update_ink() -> ActionInk {
    ActionInk {
        fill: rgb(0xFFFFFF),
        hover: rgb(0xE7E7EB),
        press: rgb(0xD3D3D9),
    }
}

// why: Later brightens the same way from almost nothing; the resting text still reads 4.7:1 on its pressed fill over the stand-in.
pub fn later_ink() -> ActionInk {
    ActionInk {
        fill: rgb(0xFFFFFF).alpha(0.1),
        hover: rgb(0xFFFFFF).alpha(0.15),
        press: rgb(0xFFFFFF).alpha(0.2),
    }
}
