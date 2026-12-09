use super::super::face::Time;
use super::bits::{bright, on_chip, time};
use super::moves::Moves;
use super::{numerals, slots};
use crate::tokens::{self, PillInk, Type};
use rune::text::{ink, measure};
use rune::{Anim, AnimExt, Color, Effect, El, TextStyle, Transition, el, row};
use spur_core::numeric_text::{Cell, Glyph};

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
        Some(colour) => on_chip(c.to_string(), look.ty, tokens::WEIGHT_SEMIBOLD, colour),
        None => bright(c.to_string(), look.ty, tokens::WEIGHT_SEMIBOLD, look.ink),
    }
}

// why: where a glyph's ink sits in its box: the point it grows about, in units of the box, and how far it slides and how soft it starts, both shares of the ink's own height. The system measures each glyph's ink the same way, so a "1" and an "8" each roll about their own middle and small type moves and blurs less than large.
#[derive(Clone, Copy)]
struct Inked {
    about: (f32, f32),
    travel: f32,
    haze: f32,
}

fn inked(c: char, style: TextStyle) -> Option<Inked> {
    let drawn = c.to_string();
    let found = ink(&drawn, style)?;
    let (width, height) = measure(&drawn, &[], style, None);
    let [x, y] = found.centre();
    let [_, _, _, tall] = found.bounds;
    (width > 0.0 && height > 0.0).then(|| Inked {
        about: (x / width, y / height),
        travel: tokens::NUMERIC_TRAVEL * tall,
        haze: numerals::haze_absent(tall),
    })
}

// why: when a glyph came and went, each as seconds to wait for its turn, and whether the rider asked for less motion.
#[derive(Clone, Copy)]
pub struct Roll {
    pub came: Option<f32>,
    pub went: Option<f32>,
    pub reduced: bool,
}

fn fading(holder: El, drawn: El, roll: Roll) -> El {
    let holder = match roll.came {
        Some(after) => holder
            .transition(Transition::asymmetric(
                Transition::opacity(),
                Transition::identity(),
            ))
            .transition_motion(numerals::fade(), Anim::INSTANT)
            .enter_delay(after),
        None => holder.transition(Transition::none()),
    };
    let outer = match roll.went {
        Some(after) => el()
            .key("out")
            .opacity(0.0)
            .opacity_motion(numerals::fade().delay(after)),
        None => el().key("out"),
    };
    holder.child(outer.child(el().key("in").child(drawn)))
}

// why: one glyph is three boxes, one in the next, so each part of its motion has a box of its own. The outermost carries the blur, where it is measured on screen. The middle one is the way out: a glyph leaves as the same object it arrived as, so its fade, shrinking and slide are changes to it, each on its own curve. The innermost is the way in, a sequence that plays once when the glyph is first drawn. A countdown only falls, so a glyph arrives from above and leaves below.
fn rolling(holder: El, drawn: El, style: TextStyle, c: char, roll: Roll) -> El {
    let Some(inked) = inked(c, style).filter(|_| !roll.reduced) else {
        return fading(holder, drawn, roll);
    };
    let (x, y) = inked.about;
    let inner = el().key("in").origin(x, y);
    let outer = el().key("out").origin(x, y);
    let (holder, inner) = match roll.came {
        Some(after) => {
            // why: Rune's own blur entrance also fades, and that fade would multiply into the glyph's opacity and hold it behind the one that leaves.
            let sharpen = Transition {
                insertion: Effect {
                    blur: inked.haze,
                    ..Effect::IDENTITY
                },
                ..Transition::identity()
            };
            let holder = holder
                .transition(sharpen)
                .transition_motion(numerals::sharpen(), Anim::INSTANT)
                .enter_delay(after);
            (
                holder,
                inner.sequence(numerals::arrive(-inked.travel, after)),
            )
        }
        None => (holder.transition(Transition::none()), inner),
    };
    let (holder, outer) = match roll.went {
        Some(after) => {
            let leave = numerals::leave(inked.travel, after);
            let outer = outer
                .opacity(0.0)
                .opacity_motion(leave.soft)
                .scale(tokens::NUMERIC_SCALE)
                .scale_motion(leave.soft)
                .offset(0.0, inked.travel)
                .offset_motion(leave.slide);
            let holder = holder.blur(inked.haze).blur_motion(leave.soften);
            (holder, outer)
        }
        None => (holder, outer),
    };
    holder.child(outer.child(inner.child(drawn)))
}

// why: a letter that drops in as a countdown's digit does, in the row's own flow.
pub fn dropped(key: String, drawn: El, style: TextStyle, c: char, roll: Roll) -> El {
    rolling(el().key(key), drawn, style, c, roll)
}

fn place(glyph: Glyph, look: Look, moves: &Moves) -> El {
    let holder = el()
        .key(format!("glyph-{}", glyph.id))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center();
    let roll = Roll {
        came: glyph.came.map(numerals::wait),
        went: glyph.went.map(numerals::wait),
        reduced: moves.reduced,
    };
    let style = look.ty.style(tokens::WEIGHT_SEMIBOLD);
    let drawn = self::glyph(glyph.c, look).a11y_hidden();
    rolling(holder, drawn, style, glyph.c, roll)
}

// why: one place of the time, as wide as what stands there now, holding that glyph and over it the one that just left. Places are named from the end, so the seconds keep theirs when the minutes lose a digit.
fn cell(from_end: usize, cell: &Cell, room: f32, look: Look, moves: &Moves) -> El {
    el().key(format!("place-{from_end}"))
        .w(room)
        .h(look.ty.line)
        .children(cell.was.map(|glyph| place(glyph, look, moves)))
        .children(cell.now.map(|glyph| place(glyph, look, moves)))
}

// why: "12:34" is one glyph per character, and when it changes everything between what the old and the new time share at their start and at their end rolls; the row is named as written and the glyphs are hidden from assistive apps. "1h 42m" changes once a minute and is replaced whole.
pub fn countdown(shown: &Time, look: Look, moves: &Moves) -> El {
    match shown {
        Time::Minutes(text) => {
            let cells = moves.cells(text);
            let room = slots::rooms(look.ty);
            let last = cells.len().saturating_sub(1);
            let places = cells.iter().enumerate().map(|(at, drawn)| {
                let wide = drawn.now.map_or(0.0, |glyph| room(glyph.c));
                cell(last.saturating_sub(at), drawn, wide, look, moves)
            });
            row()
                .items_center()
                .role("text")
                .label(shown.text())
                .children(places)
        }
        Time::Hours { .. } => el().child(
            time(shown, look.ty, look.unit, look.on_chip, look.ink)
                .key(shown.text())
                .transition(moves.replace()),
        ),
    }
}
