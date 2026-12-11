use super::super::metrics;
use crate::{
    tokens::{self, SettingsInk},
    ui::label,
};
use rune::{Color, El, TextEdit, el, row, text_input};

// why: the board's controls, each built without what pressing it does; the section that places one adds that.

pub(in crate::screens::settings) fn switch(key: &str, name: &str, on: bool, ink: SettingsInk) -> El {
    let (track, knob) = if on {
        (ink.text, ink.knob_on)
    } else {
        (ink.switch_off, ink.text)
    };
    focusable(toggle(key, name, on, (track, knob)), ink)
}

// why: a switch that can't be turned now: off, its knob faint, with no press and no place in the focus order. The row's note says why.
pub(in crate::screens::settings) fn switch_unavailable(key: &str, name: &str, ink: SettingsInk) -> El {
    toggle(key, name, false, (ink.switch_off, ink.disabled))
        .motion(tokens::MOTION_SMALL)
        .disabled(true)
}

fn toggle(key: &str, name: &str, on: bool, (track, knob): (Color, Color)) -> El {
    let left = if on {
        metrics::KNOB_ON
    } else {
        metrics::SWITCH_PAD
    };
    let knob = el()
        .key(format!("{key}-knob"))
        .absolute(left, metrics::SWITCH_PAD)
        .size(metrics::KNOB, metrics::KNOB)
        .radius(metrics::KNOB_RADIUS)
        .fill(knob)
        .motion(tokens::MOTION_SMALL);
    row()
        .key(key)
        .role("switch")
        .label(name)
        .checked(on)
        .size(metrics::SWITCH.0, metrics::SWITCH.1)
        .radius(metrics::SWITCH_RADIUS)
        .fill(track)
        .child(knob)
}

fn focusable(control: El, ink: SettingsInk) -> El {
    control
        .focusable(true)
        .motion(tokens::MOTION_SMALL)
        .focus_ring(tokens::SETTINGS_FOCUS, tokens::FOCUS_OFFSET, ink.text)
}

// why: where a row of choices stands: the window's two tabs, or a choice inside a panel.
#[derive(Clone, Copy)]
pub(in crate::screens::settings) enum Choices {
    Tabs,
    Segments,
}

impl Choices {
    fn roles(self) -> (&'static str, &'static str) {
        match self {
            Choices::Tabs => ("tablist", "tab"),
            Choices::Segments => ("radiogroup", "radio"),
        }
    }

    fn track(self, ink: SettingsInk) -> (f32, f32, Color) {
        match self {
            Choices::Tabs => (metrics::TABS_PAD, metrics::TABS_RADIUS, ink.tabs),
            Choices::Segments => (metrics::SEGMENTS_PAD, metrics::SEGMENTS_RADIUS, ink.well),
        }
    }

    fn cell(self) -> ((f32, f32), f32) {
        match self {
            Choices::Tabs => (metrics::TAB_PAD, metrics::TAB_RADIUS),
            Choices::Segments => (metrics::SEGMENT_PAD, metrics::SEGMENT_RADIUS),
        }
    }
}

pub(in crate::screens::settings) fn choices(kind: Choices, name: &str, cells: impl IntoIterator<Item = El>, ink: SettingsInk) -> El {
    let (pad, radius, fill) = kind.track(ink);
    row()
        .role(kind.roles().0)
        .label(name)
        .padding(pad)
        .radius(radius)
        .fill(fill)
        .children(cells)
}

pub(in crate::screens::settings) fn choice(kind: Choices, key: String, name: &str, picked: bool, ink: SettingsInk) -> El {
    let ((pad_x, pad_y), radius) = kind.cell();
    let color = if picked { ink.text } else { ink.dim };
    let cell = focusable(row().key(key).role(kind.roles().1).label(name), ink)
        .focus_selected(picked)
        .px(pad_x)
        .py(pad_y)
        .radius(radius)
        .child(label(name, tokens::TEXT_SETTINGS_NOTE, tokens::WEIGHT_BOLD, color).a11y_hidden());
    if picked {
        cell.fill(ink.picked)
    } else {
        cell.hover(ink.hover)
    }
}

#[derive(Clone, Copy)]
pub(in crate::screens::settings) enum Unit {
    Bpm,
    Watts,
}

impl Unit {
    pub(in crate::screens::settings) fn word(self) -> &'static str {
        match self {
            Unit::Bpm => "bpm",
            Unit::Watts => "W",
        }
    }

    fn widths(self) -> (f32, f32) {
        match self {
            Unit::Bpm => (metrics::FIELD_BPM, metrics::UNIT_BPM),
            Unit::Watts => (metrics::FIELD_WATTS, metrics::UNIT_WATTS),
        }
    }
}

// why: a number and its unit in one box, as the board draws it; the unit is drawn over the field's own padding, so a press on it still lands in the field.
pub(in crate::screens::settings) fn number_field(key: &str, text: &TextEdit, name: &str, unit: Unit, ink: SettingsInk) -> El {
    let (width, unit_width) = unit.widths();
    let (edge, color) = if text.focused {
        (tokens::SETTINGS_EDGE, ink.text)
    } else {
        (tokens::BORDER_S, ink.well_edge)
    };
    let unit = label(
        unit.word(),
        tokens::TEXT_SETTINGS_NOTE,
        tokens::WEIGHT_MEDIUM,
        ink.unit,
    )
    .absolute(width - metrics::FIELD_PAD - unit_width, metrics::UNIT_TOP)
    .a11y_hidden();
    text_input(text, tokens::TEXT_SETTINGS_FIELD.style(tokens::WEIGHT_BOLD))
        .key(key)
        .label(name)
        .color(ink.text)
        .size(width, metrics::FIELD_HEIGHT)
        .pl(metrics::FIELD_PAD)
        .pr(metrics::FIELD_PAD + unit_width + metrics::VALUE_GAP)
        .py(metrics::VALUE_GAP)
        .radius(metrics::FIELD_RADIUS)
        .fill(ink.well)
        .border(edge, color)
        .child(unit)
}

// why: a number shown, not typed: the FTP Zwift's targets gave.
pub(in crate::screens::settings) fn value(number: u32, unit: Unit, ink: SettingsInk) -> El {
    row()
        .gap(metrics::VALUE_GAP)
        .items_end()
        .a11y_hidden()
        .child(label(
            number.to_string(),
            tokens::TEXT_SETTINGS_VALUE,
            tokens::WEIGHT_BOLD,
            ink.text,
        ))
        .child(
            label(unit.word(), tokens::TEXT_XL, tokens::WEIGHT_MEDIUM, ink.unit)
                .pb(metrics::NOTE_LIFT),
        )
}

// why: the window's one kind of button: white with dark words for the action that matters, plain dim words for the way out.
pub(in crate::screens::settings) fn button(key: &str, name: &str, strong: bool, ink: SettingsInk) -> El {
    let color = if strong { ink.knob_on } else { ink.dim };
    let control = focusable(row().key(key).role("button").label(name), ink)
        .h(metrics::CHIP_HEIGHT)
        .px(metrics::CHIP_PAD)
        .items_center()
        .radius(metrics::CHIP_RADIUS)
        .child(label(name, tokens::TEXT_SETTINGS_NOTE, tokens::WEIGHT_BOLD, color).a11y_hidden());
    if strong {
        control.fill(ink.text)
    } else {
        control.hover(ink.hover)
    }
}
