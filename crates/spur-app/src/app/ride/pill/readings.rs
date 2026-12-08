use super::super::face::Number;
use super::bits::{keyed_number, number, reading_icon};
use super::moves::Moves;
use super::sheet::{Reading, Sheet, Trend};
use super::slots;
use super::words;
use crate::tokens::{self, PillInk};
use crate::ui::icons;
use rune::{Color, El, Icon, Span, el, icon, row};
use std::f32::consts::FRAC_PI_2;

// why: the order the finish hands the readings over in, left to right, after "Done" and the caption.
const FINISH_POWER: u8 = 2;
const FINISH_HEART: u8 = 3;
const FINISH_CADENCE: u8 = 4;

fn trend(trend: Trend, ink: PillInk) -> El {
    let turn = match trend {
        Trend::Rising => 0.0,
        Trend::Falling => FRAC_PI_2,
    };
    icon(&icons::ARROW_UP_RIGHT, tokens::BAR_TREND_ICON)
        .mt(tokens::BAR_TREND_DROP)
        .icon_rotation(turn)
        .color(ink.secondary)
        .a11y_hidden()
}

// why: the number and what follows it are one text, so they share a baseline; the slot is measured for the widest digits, and the icon is centred in a cell of one width whatever its own size.
struct Slot {
    key: &'static str,
    glyph: &'static Icon,
    size: f32,
    colour: Color,
    room: slots::Room,
    wait: f32,
}

fn reading(slot: &Slot, value: &Reading, ink: PillInk, moves: &Moves, block: &str) -> El {
    let (drawn, spans) = slots::reading_line(&value.number.text, &value.after);
    let spans: Vec<Span> = spans
        .into_iter()
        .map(|span| span.color(ink.secondary))
        .collect();
    let shown = Number {
        text: drawn,
        tone: value.number.tone,
    };
    let glyph = reading_icon(
        slot.glyph,
        slot.size,
        value.number.tone,
        Some(slot.colour),
        ink,
    )
    .motion(tokens::TONE_COLOUR);
    let drawn = keyed_number(
        number(&shown, tokens::TEXT_BAR_READING, ink).spans(spans),
        &value.number,
        block,
        moves,
    )
    .enter_delay(slot.wait);
    row()
        .key(slot.key)
        .w(slots::reading(value, &slot.room))
        .items_center()
        .gap(tokens::BAR_READING_GAP)
        .child(el().w(tokens::BAR_SMALL_ICON).center().child(glyph))
        .child(
            row()
                .items_center()
                .gap(tokens::BAR_TREND_GAP)
                .child(drawn)
                .children(value.trend.map(|direction| trend(direction, ink))),
        )
}

pub fn readings(sheet: &Sheet, ink: PillInk, moves: &Moves) -> [El; 3] {
    let block = sheet
        .block
        .map_or_else(String::new, |block| format!("{block}-"));
    let slots = [
        (
            Slot {
                key: "bar-power",
                glyph: &icons::BOLT,
                size: tokens::BAR_BOLT_ICON,
                colour: ink.power,
                room: slots::Room {
                    digits: tokens::BAR_POWER_DIGITS,
                    after: words::POWER_ROOM,
                    trend: true,
                },
                wait: moves.finish_part(sheet.finish, FINISH_POWER),
            },
            &sheet.power,
        ),
        (
            Slot {
                key: "bar-heart",
                glyph: &icons::HEART,
                size: tokens::BAR_HEART_ICON,
                colour: ink.heart_rate,
                room: slots::Room {
                    digits: tokens::BAR_HEART_DIGITS,
                    after: words::HEART_ROOM,
                    trend: false,
                },
                wait: moves.finish_part(sheet.finish, FINISH_HEART),
            },
            &sheet.heart,
        ),
        (
            Slot {
                key: "bar-cadence",
                glyph: &icons::CADENCE,
                size: tokens::BAR_CADENCE_ICON,
                colour: ink.cadence,
                room: slots::Room {
                    digits: tokens::BAR_CADENCE_DIGITS,
                    after: "",
                    trend: false,
                },
                wait: moves.finish_part(sheet.finish, FINISH_CADENCE),
            },
            &sheet.cadence,
        ),
    ];
    slots.map(|(slot, value)| reading(&slot, value, ink, moves, &block))
}
