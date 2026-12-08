use super::super::face::Time;
use super::bits::{bright, quiet, time};
use super::slots;
use crate::tokens::{self, PillInk, Type};
use rune::{Color, El, Transition, el, row};

// why: how a countdown is set: its type, the smaller type of its units, and black when its chip is white.
#[derive(Clone, Copy)]
pub struct Look {
    pub ty: Type,
    pub unit: Type,
    pub on_chip: Option<Color>,
    pub ink: PillInk,
}

fn glyph(c: char, look: Look) -> El {
    match look.on_chip {
        Some(colour) => quiet(c.to_string(), look.ty, tokens::WEIGHT_SEMIBOLD, colour),
        None => bright(c.to_string(), look.ty, tokens::WEIGHT_SEMIBOLD, look.ink),
    }
}

// why: "12:34" is one element per character, each keyed by its place and what it shows, so only a digit that changed rolls; the row is named as written and the characters are hidden from assistive apps. "1h 42m" changes once a minute and is replaced whole.
pub fn countdown(shown: &Time, look: Look, roll: Transition, replace: Transition) -> El {
    match shown {
        Time::Minutes(text) => {
            let cells = slots::characters(text, look.ty)
                .into_iter()
                .enumerate()
                .map(|(at, (c, room))| {
                    let drawn = glyph(c, look)
                        .key(format!("{at}-{c}"))
                        .transition(roll)
                        .a11y_hidden();
                    el().key(format!("digit-{at}"))
                        .w(room)
                        .center()
                        .child(drawn)
                });
            row()
                .items_center()
                .role("text")
                .label(shown.text())
                .children(cells)
        }
        Time::Hours { .. } => el().child(
            time(shown, look.ty, look.unit, look.on_chip, look.ink)
                .key(shown.text())
                .transition(replace),
        ),
    }
}
