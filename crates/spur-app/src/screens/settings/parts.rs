use super::metrics;
use crate::{
    tokens::{self, SettingsInk},
    ui::label,
};
use rune::{El, LiveRegion, col, row};

mod controls;
pub(super) use controls::{
    Choices, Unit, button, choice, choices, number_field, switch, switch_unavailable, value,
};

// why: the parts of the settings board, drawn in its own colours and sizes: the section, its panels and their rows here, the controls in `controls.rs`.

pub(super) fn section(
    title: &str,
    note_text: &str,
    panels: impl IntoIterator<Item = El>,
    ink: SettingsInk,
) -> El {
    // why: a section whose title says it all has no note, and then draws none.
    let note = label(
        note_text,
        tokens::TEXT_SETTINGS_NOTE,
        tokens::WEIGHT_MEDIUM,
        ink.secondary,
    );
    let head = row()
        .w_full()
        .gap(metrics::SECTION_GAP)
        .items_end()
        .child(
            label(
                title,
                tokens::TEXT_SETTINGS_TITLE,
                tokens::WEIGHT_BOLD,
                ink.text,
            )
            .role("heading"),
        )
        .children((!note_text.is_empty()).then(|| {
            note.pb(metrics::NOTE_LIFT)
                .grow(1.0)
                .min_w(0.0)
                .truncate()
        }));
    // why: a card of news can arrive above the sections, and a message between a section's panels; a name of its own keeps each section, and what is typed in it, where it was.
    col()
        .key(title.to_lowercase().replace(' ', "-"))
        .w_full()
        .gap(metrics::SECTION_GAP)
        .child(head)
        .children(panels)
}

pub(super) fn panel(rows: impl IntoIterator<Item = El>, ink: SettingsInk) -> El {
    let rows = rows.into_iter().enumerate().map(|(index, row)| {
        if index == 0 {
            row
        } else {
            row.box_shadow(ink.rule())
        }
    });
    col()
        .w_full()
        .radius(metrics::PANEL_RADIUS)
        .fill(ink.panel)
        .border(tokens::BORDER_S, ink.line)
        .padding(tokens::BORDER_S)
        .children(rows)
}

// why: a panel's row; `end` is the room after its last part, less for a control than for words.
pub(super) fn line(height: f32, end: f32) -> El {
    row()
        .w_full()
        .h(height)
        .pl(metrics::PANEL_PAD)
        .pr(end)
        .gap(metrics::ROW_GAP)
        .items_center()
}

pub(super) fn name(value: &str, ink: SettingsInk) -> El {
    label(value, tokens::TEXT_XL, tokens::WEIGHT_MEDIUM, ink.text)
        .grow(1.0)
        .min_w(0.0)
        .truncate()
        .a11y_hidden()
}

pub(super) fn note(value: impl Into<String>, ink: SettingsInk) -> El {
    label(
        value,
        tokens::TEXT_SETTINGS_NOTE,
        tokens::WEIGHT_MEDIUM,
        ink.secondary,
    )
    .a11y_hidden()
}

// why: a row of two lines, what the habit is over when it happens, with its control after them.
pub(super) fn habit(title: &str, detail: &str, control: El, ink: SettingsInk) -> El {
    let words = col()
        .grow(1.0)
        .min_w(0.0)
        .a11y_hidden()
        .child(label(
            title,
            tokens::TEXT_XL,
            tokens::WEIGHT_MEDIUM,
            ink.text,
        ))
        .child(note(detail, ink));
    line(metrics::HABIT_ROW, metrics::PANEL_PAD)
        .child(words)
        .child(control.description(detail))
}

pub(super) fn message(text: impl Into<String>, ink: SettingsInk) -> El {
    label(
        text,
        tokens::TEXT_SETTINGS_NOTE,
        tokens::WEIGHT_MEDIUM,
        ink.text,
    )
    .key("problem")
    .w_full()
    .px(metrics::PANEL_PAD)
    .wrap()
    .live_region(LiveRegion::Polite)
}

pub(super) fn keycaps(keys: Vec<String>, ink: SettingsInk) -> El {
    let caps = keys.into_iter().map(|key| {
        row()
            .size(metrics::KEYCAP.0, metrics::KEYCAP.1)
            .center()
            .radius(metrics::KEYCAP_RADIUS)
            .fill(ink.keycap)
            .border(tokens::BORDER_S, ink.keycap_edge)
            .child(label(key, tokens::TEXT_M, tokens::WEIGHT_BOLD, ink.text))
    });
    row().gap(metrics::KEYCAP_GAP).a11y_hidden().children(caps)
}
