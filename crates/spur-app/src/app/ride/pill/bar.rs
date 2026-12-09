use super::super::face::{Face, Lead};
use super::bits::{bright, divider, effort_icon, moving_mark, quiet};
use super::chart::chart;
use super::digits::{Look, Roll, countdown, dropped};
use super::moves::Moves;
use super::readings::readings;
use super::sheet::{Caption, Sheet, Tail};
use super::slots;
use super::words;
use crate::tokens::{self, PillInk};
use rune::{El, Span, col, el, row};

// why: the caption is the first part the finish hands over after "Done" itself; the readings follow it.
const FINISH_CAPTION: u8 = 1;

// why: the countdown sits in a chip as wide as the widest time of its shape, so the caption never twitches; in its last ten seconds the chip fills white and the digits turn black. An estimated countdown wears the pill's "~" in front, so the caption keeps its words.
fn lead(face: &Face, sheet: &Sheet, ink: PillInk, moves: &Moves) -> Option<El> {
    let about = face.estimated.then(|| {
        quiet(
            words::ABOUT,
            tokens::TEXT_BAR_UNIT,
            tokens::WEIGHT_SEMIBOLD,
            ink.held,
        )
        .key("bar-estimated")
        .label(words::ESTIMATED)
    });
    let chip = |width: f32| {
        el().key("bar-chip")
            .w(width)
            .h(tokens::BAR_CHIP_HEIGHT)
            .center()
            .radius(tokens::BAR_CHIP_RADIUS)
    };
    let shown = match &sheet.lead {
        Lead::Clock(shown) => {
            let look = Look {
                ty: tokens::TEXT_BAR_CLOCK,
                unit: tokens::TEXT_BAR_CLOCK_UNIT,
                on_chip: face.inverted.then_some(ink.on_chip),
                ink,
            };
            let fill = if face.inverted {
                ink.chip
            } else {
                ink.chip_clear
            };
            chip(slots::clock(shown))
                .fill(fill)
                .motion(tokens::CHIP_COLOUR)
                .child(countdown(shown, look, moves))
        }
        Lead::Words(text) => chip(slots::words(text)).child(word(text, sheet.finish, ink, moves)),
        Lead::None => return None,
    };
    Some(
        row()
            .key("bar-lead")
            .items_center()
            .gap(tokens::BAR_ESTIMATE_GAP)
            .children(about)
            .child(shown),
    )
}

// why: a word in the countdown's place is one element per letter, named as written, so at the finish its letters can drop in one after another.
fn word(text: &'static str, finish: bool, ink: PillInk, moves: &Moves) -> El {
    let style = tokens::TEXT_BAR_CLOCK.style(tokens::WEIGHT_BOLD);
    let letters = text.chars().enumerate().map(|(at, letter)| {
        let key = format!("{text}-{at}");
        let drawn = bright(
            letter.to_string(),
            tokens::TEXT_BAR_CLOCK,
            tokens::WEIGHT_BOLD,
            ink,
        )
        .a11y_hidden();
        match moves.letter(finish, u8::try_from(at).unwrap_or(u8::MAX)) {
            Some(after) => {
                let roll = Roll {
                    came: Some(after),
                    went: None,
                    reduced: moves.reduced,
                };
                dropped(key, drawn, style, letter, roll)
            }
            None => drawn.key(key).transition(moves.replace()),
        }
    });
    row()
        .key(text)
        .items_center()
        .role("text")
        .label(text)
        .children(letters)
}

// why: the caption takes the room its words need, so the gap after it matches the others; only a workout's name, which its author chose, can be cut.
fn caption(caption: &Caption, wait: f32, ink: PillInk, moves: &Moves) -> El {
    let small = |text: &str| {
        quiet(
            text,
            tokens::TEXT_BAR_CAPTION,
            tokens::WEIGHT_REGULAR,
            ink.secondary,
        )
    };
    let next = caption.next.map(|effort| {
        row()
            .items_center()
            .gap(tokens::BAR_CAPTION_ICON_GAP)
            .child(small(words::NEXT))
            .children(effort.map(|effort| effort_icon(effort, tokens::BAR_CAPTION_ICON)))
    });
    let title = bright(
        caption.title.clone(),
        tokens::TEXT_BAR_CAPTION,
        tokens::WEIGHT_BOLD,
        ink,
    )
    .max_w(tokens::BAR_TITLE_MAX)
    .truncate();
    let words = col()
        .key(format!("{}|{}", caption.title, caption.detail))
        .gap(tokens::BAR_CAPTION_GAP)
        .child(
            row()
                .items_center()
                .gap(tokens::BAR_CAPTION_ICON_GAP)
                .children(next)
                .child(title),
        )
        .child(small(&caption.detail))
        .transition(moves.replace())
        .enter_delay(wait);
    el().key("bar-caption").grow(1.0).min_w(0.0).child(words)
}

fn tail_line(tail: &Tail, ink: PillInk) -> (String, Vec<Span>) {
    let drawn: String = tail.line.iter().map(|words| words.text.as_str()).collect();
    let mut spans = Vec::new();
    let mut at: usize = 0;
    for words in &tail.line {
        let end = at.saturating_add(words.text.len());
        if words.strong {
            spans.push(
                Span::new(at, end)
                    .weight(tokens::WEIGHT_BOLD)
                    .color(ink.rest),
            );
        }
        at = end;
    }
    (drawn, spans)
}

// why: the room the line under the profile is given, for the test that holds every form of it to the profile's width: a wider line would take its room from the caption.
pub fn tail_width(tail: &Tail) -> f32 {
    let (drawn, spans) = tail_line(tail, tokens::pill_ink());
    slots::tail(&drawn, &spans)
}

fn tail(tail: &Tail, wait: f32, ink: PillInk, moves: &Moves) -> El {
    let (drawn, spans) = tail_line(tail, ink);
    let width = slots::tail(&drawn, &spans);
    // why: the clock ticks in place; only a new form of the line (time left, then the finish sum) swaps.
    let skeleton: String = drawn.chars().filter(|c| !c.is_ascii_digit()).collect();
    let line = quiet(
        drawn,
        tokens::TEXT_BAR_TAIL,
        tokens::WEIGHT_REGULAR,
        ink.secondary,
    )
    .spans(spans)
    .key(skeleton)
    .transition(moves.replace())
    .enter_delay(wait);
    col()
        .key("bar-tail")
        .w(width)
        .gap(tokens::TAIL_GAP)
        .children((!tail.cells.is_empty()).then(|| chart(&tail.cells, ink)))
        .child(line)
}

fn rule(key: &'static str, ink: PillInk) -> El {
    divider(tokens::BAR_RULE, ink).key(key)
}

// why: the bar the pill grows into: icon, large countdown, what this block is, a hairline, the readings with their targets, a hairline, then the profile and when it ends. The icon travels on its own from the pill; the rest arrives part by part, left to right.
pub fn bar_row(face: &Face, sheet: &Sheet, ink: PillInk, moves: &Moves) -> El {
    let mark = moving_mark(face.mark, tokens::BAR_ICON, ink, moves);
    let has_mark = mark.is_some();
    let first_gap = if has_mark { tokens::BAR_MARK_GAP } else { 0.0 };
    let caption_wait = moves.finish_part(sheet.finish, FINISH_CAPTION);
    let tail_wait = moves.finish_tail(sheet.finish, sheet.tail.cells.len());
    let has_tail = !(sheet.tail.cells.is_empty() && sheet.tail.line.is_empty());
    let mut parts: Vec<(El, f32)> = Vec::new();
    parts.extend(lead(face, sheet, ink, moves).map(|lead| (lead, tokens::BAR_GAP)));
    parts.push((
        caption(&sheet.caption, caption_wait, ink, moves),
        tokens::BAR_GAP,
    ));
    parts.push((rule("bar-rule-readings", ink), tokens::BAR_RULE_GAP));
    let mut gap = tokens::BAR_RULE_GAP;
    for reading in readings(sheet, ink, moves) {
        parts.push((reading, gap));
        gap = tokens::BAR_GAP;
    }
    if has_tail {
        parts.push((rule("bar-rule-tail", ink), tokens::BAR_RULE_GAP));
        gap = tokens::BAR_RULE_GAP;
    }
    parts.push((tail(&sheet.tail, tail_wait, ink, moves), gap));
    let count = parts.len();
    let spaced = parts.into_iter().enumerate().map(|(index, (part, gap))| {
        let gap = if index == 0 { first_gap } else { gap };
        let (arrive, delay) = moves.bar_part(index, count);
        part.transition(arrive).enter_delay(delay).ml(gap)
    });
    row()
        .key("bar")
        .w(tokens::BAR_WIDTH)
        .h(tokens::BAR_HEIGHT)
        .pl(tokens::BAR_PAD_LEFT)
        .pr(tokens::BAR_PAD_RIGHT)
        .items_center()
        .children(mark)
        .children(spaced)
        .transition(moves.bar_leave())
}
