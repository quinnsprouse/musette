use super::super::face::{Face, Lead, Number, Time};
use super::bits::{
    bright, divider, keyed_number, moving_mark, number, on_chip, quiet, reading_icon,
};
use super::digits::{Look, countdown as digits};
use super::moves::Moves;
use super::notice::notice as update_notice;
use super::slots;
use super::words;
use crate::app::ride::overlay::Notice;
use crate::tokens::{self, PillInk};
use crate::ui::icons;
use rune::{El, Icon, el, icon, row};
use spur_core::ride::{Nudge, NudgeDirection};
use std::f32::consts::FRAC_PI_2;

// why: the countdown sits in a chip as wide as the widest time of its shape; in a short block's last seconds the chip fills white and the digits turn black on a short colour spring, and nothing moves.
fn countdown(time: &Time, face: &Face, ink: PillInk, moves: &Moves) -> El {
    let look = Look {
        ty: tokens::TEXT_PILL,
        unit: tokens::TEXT_PILL_UNIT,
        on_chip: face.inverted.then_some(ink.on_chip),
        ink,
    };
    let fill = if face.inverted {
        ink.chip
    } else {
        ink.chip_clear
    };
    let chip = el()
        .w(slots::pill_clock(time))
        .h(tokens::PILL_CHIP_HEIGHT)
        .center()
        .radius(tokens::PILL_CHIP_RADIUS)
        .fill(fill)
        .motion(tokens::CHIP_COLOUR)
        .child(digits(time, look, moves));
    let about = face.estimated.then(|| {
        quiet(
            words::ABOUT,
            tokens::TEXT_PILL,
            tokens::WEIGHT_SEMIBOLD,
            ink.held,
        )
        .key("pill-estimated")
        .label(words::ESTIMATED)
    });
    row()
        .key("pill-lead")
        .items_center()
        .children(about)
        .child(chip)
}

fn lead(face: &Face, ink: PillInk, moves: &Moves) -> Option<El> {
    match &face.lead {
        Lead::Clock(time) => Some(countdown(time, face, ink, moves)),
        Lead::Words(text) => Some(
            el().key("pill-lead").child(
                bright(*text, tokens::TEXT_PILL, tokens::WEIGHT_SEMIBOLD, ink)
                    .key(*text)
                    .transition(moves.replace()),
            ),
        ),
        Lead::None => None,
    }
}

fn reading(key: &str, glyph: &'static Icon, value: &Number, ink: PillInk, moves: &Moves) -> El {
    let shown = keyed_number(number(value, tokens::TEXT_PILL, ink), value, "", moves);
    row()
        .key(key)
        .items_center()
        .gap(tokens::PILL_READING_GAP)
        .child(
            reading_icon(glyph, tokens::PILL_SMALL_ICON, value.tone, None, ink)
                .motion(tokens::TONE_COLOUR),
        )
        .child(el().w(slots::pill_number()).child(shown))
}

// why: more than 5% off target for five seconds: the target appears beside power, black on white, until the rider is back on it.
fn nudge(nudge: Nudge, ink: PillInk, moves: &Moves) -> El {
    let turn = match nudge.direction {
        NudgeDirection::Up => FRAC_PI_2,
        NudgeDirection::Down => -FRAC_PI_2,
    };
    let to = format!("to {} {}", nudge.target_watts, words::WATTS);
    row()
        .key("pill-nudge")
        .h(tokens::NUDGE_HEIGHT)
        .px(tokens::NUDGE_PAD_X)
        .gap(tokens::NUDGE_GAP)
        .items_center()
        .radius(tokens::NUDGE_RADIUS)
        .fill(ink.chip)
        .transition(moves.nudge())
        .child(
            icon(&icons::ARROW, tokens::NUDGE_ICON)
                .icon_rotation(turn)
                .color(ink.on_chip)
                .transition(moves.arrow(nudge.direction))
                .a11y_hidden(),
        )
        .child(on_chip(
            to,
            tokens::TEXT_CHIP,
            tokens::WEIGHT_BOLD,
            ink.on_chip,
        ))
}

fn note_words(note: &str, ink: PillInk) -> El {
    quiet(
        note,
        tokens::TEXT_BAR_CAPTION,
        tokens::WEIGHT_MEDIUM,
        ink.secondary,
    )
    .key("pill-note")
    .max_w(tokens::PILL_NOTE_WIDTH)
    .truncate()
}

// why: each part with the room before it; the lead carries the chip's padding on both sides, so its neighbours sit that much closer. The update notice comes last, whatever the pill shows before it.
fn content(
    face: &Face,
    notice: Option<Notice>,
    ink: PillInk,
    moves: &Moves,
) -> (Option<El>, Vec<El>) {
    let mut parts: Vec<(El, f32)> = Vec::new();
    let mark = moving_mark(face.mark, tokens::PILL_ICON, ink, moves);
    let has_mark = mark.is_some();
    let after_mark = |gap: f32| if has_mark { gap } else { 0.0 };
    let lead = lead(face, ink, moves);
    let has_lead = lead.is_some();
    let chip = matches!(face.lead, Lead::Clock(_));
    if let Some(lead) = lead {
        let gap = if chip {
            tokens::PILL_LEAD_MARK_GAP
        } else {
            tokens::PILL_MARK_GAP
        };
        parts.push((lead, after_mark(gap)));
    }
    let after_lead = match (chip, has_lead) {
        (true, _) => tokens::PILL_LEAD_GAP,
        (false, true) => tokens::PILL_GAP,
        (false, false) => after_mark(tokens::PILL_MARK_GAP),
    };
    if let Some((power, heart)) = &face.numbers {
        let first = if has_lead {
            parts.push((divider(tokens::PILL_DIVIDER, ink), after_lead));
            tokens::PILL_GAP
        } else {
            after_lead
        };
        parts.push((
            reading("pill-power", &icons::BOLT, power, ink, moves),
            first,
        ));
        if let Some(chip) = face.nudge {
            parts.push((nudge(chip, ink, moves), tokens::PILL_GAP));
        }
        parts.push((
            reading("pill-heart", &icons::HEART, heart, ink, moves),
            tokens::PILL_GAP,
        ));
    }
    let room = |parts: &[(El, f32)]| {
        if parts.is_empty() {
            after_lead
        } else {
            tokens::PILL_GAP
        }
    };
    if let Some(note) = face.note.as_deref() {
        parts.push((divider(tokens::PILL_DIVIDER, ink), room(&parts)));
        parts.push((note_words(note, ink), tokens::PILL_GAP));
    }
    if let Some(notice) = notice {
        parts.push((update_notice(notice, ink, moves), room(&parts)));
    }
    let rest = parts.into_iter().map(|(part, gap)| part.ml(gap)).collect();
    (mark, rest)
}

// why: the quiet pill: the effort icon, the countdown, a hairline, then power and heart rate in fixed slots. The mark travels on its own as the bar folds back; what follows it arrives a beat later.
pub fn pill_row(face: &Face, notice: Option<Notice>, ink: PillInk, moves: &Moves) -> El {
    let (mark, rest) = content(face, notice, ink, moves);
    let (arrive, delay) = moves.pill_enter();
    let rest = row()
        .key("pill-rest")
        .items_center()
        .children(rest)
        .transition(arrive)
        .enter_delay(delay);
    row()
        .key("pill-face")
        .h(tokens::PILL_HEIGHT)
        .pl(tokens::PILL_PAD_X)
        // why: the notice's chips end the pill and carry their own padding; a line of words ends it as any other words do.
        .pr(match notice {
            Some(Notice::Ready(_)) => tokens::NOTICE_PAD_RIGHT,
            Some(Notice::Updating(_)) | None => tokens::PILL_PAD_RIGHT,
        })
        .items_center()
        .children(mark)
        .child(rest)
        .transition(moves.pill_leave())
}
