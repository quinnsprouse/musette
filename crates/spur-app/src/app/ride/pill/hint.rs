use super::bits::on_chip;
use super::moves::Moves;
use crate::app::ride::overlay::HintLine;
use crate::tokens;
use rune::{El, el, row};

fn keycap(key: &str, ink: tokens::HintInk) -> El {
    el().min_w(tokens::KEYCAP)
        .h(tokens::KEYCAP)
        .px(tokens::KEYCAP_PAD_X)
        .center()
        .radius(tokens::KEYCAP_RADIUS)
        .fill(ink.cap)
        .child(on_chip(
            key,
            tokens::TEXT_KEYCAP,
            tokens::WEIGHT_MEDIUM,
            ink.key,
        ))
}

// why: the line under a pill the pointer rests on: what a click does, then the shortcut's keys. It takes no pointer and no part in VoiceOver, where the menu already names the control and its chord.
pub fn line(hint: &HintLine, moves: &Moves) -> El {
    let ink = tokens::hint_ink();
    let keys = row()
        .gap(tokens::KEYCAP_GAP)
        .children(hint.keys.iter().map(|key| keycap(key, ink)));
    row()
        .key("pill-hint")
        .h(tokens::HINT_HEIGHT)
        .pl(tokens::HINT_PAD_LEFT)
        .pr(tokens::HINT_PAD_RIGHT)
        .gap(tokens::HINT_WORDS_GAP)
        .items_center()
        .radius(tokens::HINT_RADIUS)
        .fill(ink.fill)
        .border(tokens::HINT_BORDER, ink.edge)
        .box_shadow(tokens::hint_shadow())
        .transition(moves.hint())
        .a11y_hidden()
        .child(
            on_chip(
                hint.words,
                tokens::TEXT_HINT,
                tokens::WEIGHT_MEDIUM,
                ink.words,
            )
            .key(hint.words),
        )
        .child(keys)
}
