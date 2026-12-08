use super::super::face::Time;
use super::bits::time_line;
use super::sheet::Reading;
use crate::tokens;
use rune::text::measure;
use rune::{Span, TextStyle};

fn width(drawn: &str, spans: &[Span], style: TextStyle) -> f32 {
    measure(drawn, spans, style, None).0
}

// why: the font's digits differ by fractions of a point, so the widest is found by measuring, not assumed.
fn widest_digit(style: TextStyle) -> char {
    ('0'..='9')
        .map(|digit| (digit, width(&digit.to_string(), &[], style)))
        .fold(
            ('0', 0.0),
            |best, next| if next.1 > best.1 { next } else { best },
        )
        .0
}

// why: slots are measured with every digit the widest, so a ticking number never outgrows the room it was given.
fn widest(text: &str, style: TextStyle) -> String {
    let digit = widest_digit(style);
    text.chars()
        .map(|c| if c.is_ascii_digit() { digit } else { c })
        .collect()
}

// why: a reading and what follows it are one text, the follower smaller, so the two share a baseline.
pub fn reading_line(number: &str, after: &str) -> (String, Vec<Span>) {
    if after.is_empty() {
        return (number.to_owned(), Vec::new());
    }
    let drawn = format!("{number} {after}");
    let span = Span::new(number.len().saturating_add(1), drawn.len())
        .size(tokens::TEXT_BAR_UNIT.size)
        .weight(tokens::WEIGHT_MEDIUM);
    (drawn, vec![span])
}

// why: the most a reading's slot is asked to hold in a ride: this many digits, these words after them, and a trend arrow or none.
pub struct Room {
    pub digits: usize,
    pub after: &'static str,
    pub trend: bool,
}

fn reading_width(digits: usize, after: &str, trend: bool) -> f32 {
    let style = tokens::TEXT_BAR_READING.style(tokens::WEIGHT_SEMIBOLD);
    let number = widest(&"0".repeat(digits), style);
    let (drawn, spans) = reading_line(&number, &widest(after, style));
    let arrow = if trend {
        tokens::BAR_TREND_GAP + tokens::BAR_TREND_ICON
    } else {
        0.0
    };
    tokens::BAR_SMALL_ICON + tokens::BAR_READING_GAP + width(&drawn, &spans, style) + arrow
}

// why: a reading's slot is as wide as the most it shows in a ride, so a target, a zone, a trend arrow or the finish's average arriving moves nothing beside it; only a reading that outgrows that room widens it.
pub fn reading(value: &Reading, room: &Room) -> f32 {
    let digits = value
        .number
        .text
        .chars()
        .filter(char::is_ascii_digit)
        .count()
        .max(room.digits);
    reading_width(digits, &value.after, value.trend.is_some()).max(reading_width(
        room.digits,
        room.after,
        room.trend,
    ))
}

// why: the countdown's chip is as wide as the widest time of its shape, so it never twitches as the seconds tick.
pub fn clock(time: &Time) -> f32 {
    let (drawn, spans) = time_line(time, tokens::TEXT_BAR_CLOCK_UNIT);
    let style = tokens::TEXT_BAR_CLOCK.style(tokens::WEIGHT_SEMIBOLD);
    width(&widest(&drawn, style), &spans, style) + tokens::BOTH_SIDES * tokens::BAR_CHIP_PAD
}

pub fn words(text: &str) -> f32 {
    width(text, &[], tokens::TEXT_BAR_CLOCK.style(tokens::WEIGHT_BOLD))
        + tokens::BOTH_SIDES * tokens::BAR_CHIP_PAD
}

// why: the line under the profile is measured with its digits at their widest, so the seconds ticking down never change the bar's width.
pub fn tail(line: &str, spans: &[Span]) -> f32 {
    let style = tokens::TEXT_BAR_TAIL.style(tokens::WEIGHT_REGULAR);
    width(&widest(line, style), spans, style).max(tokens::TAIL_WIDTH)
}

// why: the pill's countdown chip, as wide as the widest time of its shape plus the chip's padding.
pub fn pill_clock(time: &Time) -> f32 {
    let (drawn, spans) = time_line(time, tokens::TEXT_PILL_UNIT);
    let style = tokens::TEXT_PILL.style(tokens::WEIGHT_SEMIBOLD);
    width(&widest(&drawn, style), &spans, style) + tokens::BOTH_SIDES * tokens::PILL_CHIP_PAD_X
}

// why: the pill's readings hold three digits, the most power or heart rate shows in a block.
pub fn pill_number() -> f32 {
    let style = tokens::TEXT_PILL.style(tokens::WEIGHT_SEMIBOLD);
    width(
        &widest(&"0".repeat(tokens::BAR_POWER_DIGITS), style),
        &[],
        style,
    )
}

// why: a countdown drawn a character at a time: each digit in a slot as wide as the widest digit, anything else at its own width, so the row is as wide as the whole time measured at its widest and only a digit that changed moves.
pub fn characters(text: &str, ty: tokens::Type) -> Vec<(char, f32)> {
    let style = ty.style(tokens::WEIGHT_SEMIBOLD);
    let digit = widest_digit(style);
    let digit_width = width(&digit.to_string(), &[], style);
    text.chars()
        .map(|c| {
            let room = if c.is_ascii_digit() {
                digit_width
            } else {
                width(&c.to_string(), &[], style)
            };
            (c, room)
        })
        .collect()
}
