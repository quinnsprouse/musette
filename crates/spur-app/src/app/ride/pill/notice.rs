use super::bits::{bright, divider, on_chip};
use super::moves::Moves;
use super::words;
use crate::app::ride::overlay::Overlay;
use crate::tokens::{self, ActionInk, PillInk};
use rune::{El, Tx, row};
use spur_core::Version;

// why: a chip that is pressed on its own: the press lands here and never reaches the glass under it, so it neither opens the bar nor picks the pill up. It takes no keyboard focus, which the panel never has; VoiceOver presses it by its name.
fn action(key: &'static str, name: &'static str, ink: ActionInk, words: El) -> El {
    row()
        .key(key)
        .h(tokens::ACTION_HEIGHT)
        .px(tokens::ACTION_PAD_X)
        .items_center()
        .radius(tokens::ACTION_RADIUS)
        .fill(ink.fill)
        .hover_fill(ink.hover)
        .press_fill(ink.press)
        .press_scale(tokens::PRESS_ACTION)
        .label(name)
        .focusable(false)
        .child(words)
}

// why: the update notice, last on the pill behind a hairline: the version that is ready, then Update and Later. It opens from its leading edge as the nudge does, while the glass makes room for it.
pub fn notice(version: Version, ink: PillInk, moves: &Moves) -> El {
    let ready = bright(
        words::update_ready(version),
        tokens::TEXT_BAR_CAPTION,
        tokens::WEIGHT_MEDIUM,
        ink,
    )
    .key("pill-notice-words");
    let update = action(
        "pill-update",
        words::UPDATE,
        tokens::update_ink(),
        on_chip(
            words::UPDATE,
            tokens::TEXT_CHIP,
            tokens::WEIGHT_BOLD,
            ink.on_chip,
        ),
    )
    .on_press_tx(|s: &mut Overlay, tx: &mut Tx| {
        s.update_now(tx);
    });
    let later = action(
        "pill-later",
        words::LATER,
        tokens::later_ink(),
        bright(
            words::LATER,
            tokens::TEXT_CHIP,
            tokens::WEIGHT_SEMIBOLD,
            ink,
        ),
    )
    .on_press_tx(|s: &mut Overlay, tx: &mut Tx| s.later(tx));
    let actions = row()
        .items_center()
        .gap(tokens::ACTION_GAP)
        .child(update)
        .child(later);
    row()
        .key("pill-notice")
        .items_center()
        .transition(moves.nudge())
        .child(divider(tokens::PILL_DIVIDER, ink))
        .child(ready.ml(tokens::PILL_GAP))
        .child(actions.ml(tokens::NOTICE_GAP))
}
