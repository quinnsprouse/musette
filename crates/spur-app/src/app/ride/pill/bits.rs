use super::super::face::{HOURS_UNIT, MINUTES_UNIT, Mark, Number, Time, Tone};
use super::link;
use super::moves::Moves;
use super::words;
use crate::tokens::{self, EffortInk, PillInk, Type};
use crate::ui::icons;
use rune::{Color, El, Icon, Span, el, icon, text};
use spur_core::clock_text::MISSING;
use spur_core::zone::{Effort, PowerZone};

#[derive(Clone, Copy)]
enum Role {
    Base,
    Tint,
    Amber,
    Glow,
}

fn role_ink(role: Role, effort: EffortInk, ink: PillInk) -> Color {
    match role {
        Role::Base => effort.base,
        Role::Tint => effort.tint,
        Role::Amber => ink.amber,
        Role::Glow => ink.glow,
    }
}

fn effort_ink(effort: Effort, ink: PillInk) -> EffortInk {
    match effort {
        Effort::WarmUp | Effort::CoolDown => ink.recovery,
        Effort::Zone(zone) => match zone {
            PowerZone::Recovery => ink.recovery,
            PowerZone::Endurance => ink.endurance,
            PowerZone::Tempo => ink.tempo,
            PowerZone::SweetSpot => ink.sweet_spot,
            PowerZone::Threshold => ink.threshold,
            PowerZone::Vo2Max => ink.vo2_max,
            PowerZone::Anaerobic => ink.anaerobic,
        },
    }
}

type Layers = &'static [(&'static Icon, Role)];

static WARM_UP: [(&Icon, Role); 2] = [
    (&icons::EFFORT_WARM_UP_1_AMBER, Role::Amber),
    (&icons::EFFORT_WARM_UP_2_BASE, Role::Base),
];
static COOL_DOWN: [(&Icon, Role); 2] = [
    (&icons::EFFORT_COOL_DOWN_1_BASE, Role::Base),
    (&icons::EFFORT_COOL_DOWN_2_TINT, Role::Tint),
];
static RECOVERY: [(&Icon, Role); 2] = [
    (&icons::EFFORT_RECOVERY_1_BASE, Role::Base),
    (&icons::EFFORT_RECOVERY_2_TINT, Role::Tint),
];
static ENDURANCE: [(&Icon, Role); 2] = [
    (&icons::EFFORT_ENDURANCE_1_BASE, Role::Base),
    (&icons::EFFORT_ENDURANCE_2_TINT, Role::Tint),
];
static TEMPO: [(&Icon, Role); 2] = [
    (&icons::EFFORT_TEMPO_1_BASE, Role::Base),
    (&icons::EFFORT_TEMPO_2_TINT, Role::Tint),
];
static SWEET_SPOT: [(&Icon, Role); 3] = [
    (&icons::EFFORT_SWEET_SPOT_1_TINT, Role::Tint),
    (&icons::EFFORT_SWEET_SPOT_2_BASE, Role::Base),
    (&icons::EFFORT_SWEET_SPOT_3_TINT, Role::Tint),
];
static THRESHOLD: [(&Icon, Role); 2] = [
    (&icons::EFFORT_THRESHOLD_1_BASE, Role::Base),
    (&icons::EFFORT_THRESHOLD_2_AMBER, Role::Amber),
];
static VO2_MAX: [(&Icon, Role); 2] = [
    (&icons::EFFORT_VO2_MAX_1_BASE, Role::Base),
    (&icons::EFFORT_VO2_MAX_2_TINT, Role::Tint),
];
static ANAEROBIC: [(&Icon, Role); 5] = [
    (&icons::EFFORT_ANAEROBIC_1_TINT, Role::Tint),
    (&icons::EFFORT_ANAEROBIC_2_BASE, Role::Base),
    (&icons::EFFORT_ANAEROBIC_3_TINT, Role::Tint),
    (&icons::EFFORT_ANAEROBIC_4_AMBER, Role::Amber),
    (&icons::EFFORT_ANAEROBIC_5_GLOW, Role::Glow),
];

// why: Rune draws each icon in one colour, so a two-tone effort icon is its layers in order, each in the colour its role names (assets/icons/sources.json).
fn layer_roles(effort: Effort) -> Layers {
    match effort {
        Effort::WarmUp => &WARM_UP,
        Effort::CoolDown => &COOL_DOWN,
        Effort::Zone(zone) => match zone {
            PowerZone::Recovery => &RECOVERY,
            PowerZone::Endurance => &ENDURANCE,
            PowerZone::Tempo => &TEMPO,
            PowerZone::SweetSpot => &SWEET_SPOT,
            PowerZone::Threshold => &THRESHOLD,
            PowerZone::Vo2Max => &VO2_MAX,
            PowerZone::Anaerobic => &ANAEROBIC,
        },
    }
}

// why: an effort's icon as coloured layers, bottom first; also for any screen that shows a zone (Settings lists them).
pub fn effort_layers(effort: Effort) -> Vec<(&'static Icon, Color)> {
    let ink = tokens::pill_ink();
    let colours = effort_ink(effort, ink);
    layer_roles(effort)
        .iter()
        .map(|(glyph, role)| (*glyph, role_ink(*role, colours, ink)))
        .collect()
}

// why: the effort's base colour alone, for the finish profile.
pub fn effort_colour(effort: Effort, ink: PillInk) -> Color {
    effort_ink(effort, ink).base
}

pub fn effort_icon(effort: Effort, size: f32) -> El {
    let layers = effort_layers(effort).into_iter().map(|(glyph, colour)| {
        icon(glyph, size)
            .color(colour)
            .absolute(0.0, 0.0)
            .group_opacity(tokens::ICON_REST, 1.0)
    });
    el().size(size, size).children(layers).a11y_hidden()
}

// why: the finish is a white badge with a dark tick, contrast and no colour; in the bar the tick is wiped in a moment after the badge lands.
fn done_icon(size: f32, ink: PillInk, moves: &Moves) -> El {
    let (draw, delay) = moves.tick();
    let tick = icon(&icons::DONE_TICK, size)
        .color(ink.on_chip)
        .key("done-tick")
        .transition(draw)
        .enter_delay(delay);
    el().size(size, size)
        .radius(size / tokens::BOTH_SIDES)
        .fill(ink.chip)
        .group_opacity(tokens::ICON_REST, 1.0)
        .child(tick)
        .a11y_hidden()
}

pub(super) fn white(glyph: &'static Icon, size: f32, ink: PillInk) -> El {
    icon(glyph, size)
        .color(ink.rest)
        .group_color(ink.text)
        .a11y_hidden()
}

// why: the white marks: colour on the pill belongs to the effort icon alone.
pub fn mark_icon(mark: Mark, size: f32, ink: PillInk, moves: &Moves) -> Option<El> {
    match mark {
        Mark::Effort(effort) => Some(effort_icon(effort, size)),
        Mark::Riding => None,
        Mark::Done => Some(done_icon(size, ink, moves)),
        Mark::Paused => Some(white(&icons::PAUSE, size, ink)),
        Mark::Waiting | Mark::Reconnecting => Some(link::orbit_icon(size, ink)),
        Mark::Connected => Some(link::connected_icon(size, ink, moves)),
    }
}

// why: the mark as it moves: keyed by what it shows, so a new effort swaps in place, and matched by the same name, so between the pill and the bar it travels and grows as one object while everything else crossfades.
pub fn moving_mark(mark: Mark, size: f32, ink: PillInk, moves: &Moves) -> Option<El> {
    let drawn = mark_icon(mark, size, ink, moves)?;
    let name = format!("mark-{mark:?}");
    Some(
        el().key(name.clone())
            .matched(name)
            .motion(moves.mark())
            .transition(moves.swap(mark))
            .child(drawn),
    )
}

// why: a reading is keyed by whether it is a number or a dash, so a new value each second lands as text does and only a lost or regained reading is replaced; held and fresh trade colour on a slow spring.
pub fn keyed_number(drawn: El, number: &Number, scope: &str, moves: &Moves) -> El {
    let kind = if number.text == MISSING {
        "dash"
    } else {
        "value"
    };
    drawn
        .key(format!("{scope}{kind}"))
        .motion(tokens::TONE_COLOUR)
        .transition(moves.replace())
}

// why: text that rests dimmer and comes to full strength under the pointer (the resting and hover boards).
pub fn bright(value: impl Into<String>, ty: Type, weight: f32, ink: PillInk) -> El {
    shaded(
        text(value.into())
            .font(ty.style(weight))
            .color(ink.rest)
            .group_color(ink.text),
    )
}

pub fn quiet(value: impl Into<String>, ty: Type, weight: f32, colour: Color) -> El {
    shaded(on_chip(value, ty, weight, colour))
}

// why: dark text on a white chip, which needs no shade under it.
pub fn on_chip(value: impl Into<String>, ty: Type, weight: f32, colour: Color) -> El {
    text(value.into()).font(ty.style(weight)).color(colour)
}

fn shaded(drawn: El) -> El {
    drawn.text_shadow(
        0.0,
        tokens::SHADE_DROP,
        tokens::SHADE_BLUR,
        tokens::pill_shade(),
    )
}

pub fn number(number: &Number, ty: Type, ink: PillInk) -> El {
    match number.tone {
        Tone::Fresh => bright(number.text.clone(), ty, tokens::WEIGHT_SEMIBOLD, ink),
        Tone::Held => quiet(number.text.clone(), ty, tokens::WEIGHT_SEMIBOLD, ink.held),
    }
}

// why: a reading's icon is white in the pill and its own colour in the bar; held, it greys with its number either way.
pub fn reading_icon(
    glyph: &'static Icon,
    size: f32,
    tone: Tone,
    colour: Option<Color>,
    ink: PillInk,
) -> El {
    let drawn = icon(glyph, size).a11y_hidden();
    match (tone, colour) {
        (Tone::Held, _) => drawn.color(ink.held),
        (Tone::Fresh, Some(colour)) => drawn.color(colour).group_opacity(tokens::ICON_REST, 1.0),
        (Tone::Fresh, None) => drawn.color(ink.rest).group_color(ink.text),
    }
}

pub fn divider(size: (f32, f32), ink: PillInk) -> El {
    el().size(size.0, size.1).fill(ink.divider).a11y_hidden()
}

// why: "1h 42m" sets its units smaller than its digits, on their baseline and a thin space after them, as the boards' "Past 99:59" does; one text keeps one baseline.
pub fn time_line(time: &Time, unit: Type) -> (String, Vec<Span>) {
    match time {
        Time::Minutes(text) => (text.clone(), Vec::new()),
        Time::Hours { hours, minutes } => {
            let space = words::UNIT_SPACE;
            let drawn = format!("{hours}{space}{HOURS_UNIT} {minutes}{space}{MINUTES_UNIT}");
            let hours_end = hours
                .len()
                .saturating_add(space.len())
                .saturating_add(HOURS_UNIT.len());
            let minutes_start = hours_end.saturating_add(1).saturating_add(minutes.len());
            let spans = [(hours.len(), hours_end), (minutes_start, drawn.len())]
                .into_iter()
                .map(|(start, end)| Span::new(start, end).size(unit.size))
                .collect();
            (drawn, spans)
        }
    }
}

pub fn time(time: &Time, ty: Type, unit: Type, colour: Option<Color>, ink: PillInk) -> El {
    let (drawn, spans) = time_line(time, unit);
    let shown = match colour {
        Some(colour) => on_chip(drawn, ty, tokens::WEIGHT_SEMIBOLD, colour),
        None => bright(drawn, ty, tokens::WEIGHT_SEMIBOLD, ink),
    };
    shown.spans(spans).label(time.text())
}
