use super::bits::white;
use super::moves::Moves;
use crate::tokens::{self, PillInk};
use crate::ui::icons;
use rune::{El, el, icon};
use std::f32::consts::TAU;

// why: looking for Zwift: one mark drawn ten times round a ring, each a leaf with its own stepped strength, so the brightest is seen to step round it. Drawn in the full-strength ink at rest too, so the faintest step still clears 3:1 on the stand-in.
pub(super) fn orbit_icon(size: f32, ink: PillInk) -> El {
    let marks = (0..tokens::ORBIT_MARKS).map(|at| {
        let turn = f32::from(at) / f32::from(tokens::ORBIT_MARKS);
        icon(&icons::ORBIT_MARK, size)
            .color(ink.text)
            .a11y_hidden()
            .key(format!("orbit-{at}"))
            .icon_rotation(turn * TAU)
            .absolute(0.0, 0.0)
            .looping(Moves::orbit(turn))
    });
    el().size(size, size).children(marks).a11y_hidden()
}

// why: Zwift is found: a ring with its tick wiped in a moment after it lands, white as every mark but the effort's is. The finish's badge is filled, so the two are not mistaken.
pub(super) fn connected_icon(size: f32, ink: PillInk, moves: &Moves) -> El {
    let (draw, delay) = moves.tick();
    let tick = white(&icons::DONE_TICK, size, ink)
        .key("connected-tick")
        .absolute(0.0, 0.0)
        .transition(draw)
        .enter_delay(delay);
    el().size(size, size)
        .child(white(&icons::CONNECTED_RING, size, ink).absolute(0.0, 0.0))
        .child(tick)
        .a11y_hidden()
}
