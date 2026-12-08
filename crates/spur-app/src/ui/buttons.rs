use super::{controls::label, icons, press::Press};
use crate::tokens::{self, Palette};
use rune::{Color, El, Icon, icon, row};

pub(super) fn button(
    key: impl Into<String>,
    name: impl Into<String>,
    live: bool,
    p: Palette,
) -> El {
    let control = row()
        .key(key)
        .role("button")
        .label(name)
        .focusable(true)
        .h(tokens::CONTROL)
        .items_center()
        .radius(tokens::RADIUS_CONTROL)
        .motion(tokens::MOTION_SMALL)
        .focus_ring(tokens::FOCUS_WIDTH, tokens::FOCUS_OFFSET, p.accent);
    if live {
        control.hover(p.hover).press(p.pressed)
    } else {
        control
    }
}

pub fn icon_button(
    key: impl Into<String>,
    name: impl Into<String>,
    glyph: &'static Icon,
    press: Press,
    p: Palette,
) -> El {
    let control = button(key, name, press.is_available(), p)
        .w(tokens::CONTROL)
        .center()
        .child(icon(glyph, tokens::ICON_M).color(press.ink(p.icon, p)));
    press.wire(control)
}

fn history_cell(key: &str, name: &str, glyph: &'static Icon, press: Press, p: Palette) -> El {
    let cell = button(key, name, press.is_available(), p)
        .w(tokens::NAV_CELL)
        .radius(tokens::RADIUS_SEGMENT)
        .center()
        .child(icon(glyph, tokens::ICON_NAV).color(press.ink(p.icon, p)));
    press.wire(cell)
}

pub fn history(back: Press, forward: Press, p: Palette) -> El {
    row()
        .h(tokens::CONTROL)
        .radius(tokens::RADIUS_SEGMENT)
        .fill(p.nav_cell)
        .children([
            history_cell("back", "Back", &icons::BACK, back, p),
            history_cell("forward", "Forward", &icons::FORWARD, forward, p),
        ])
}

fn tool(control: El, glyph: El, shown: Option<&str>, color: Color) -> El {
    let control = control
        .pl(tokens::SPACE_M)
        .pr(tokens::SPACE_L)
        .gap(tokens::SPACE_S)
        .child(glyph.color(color));
    match shown {
        Some(shown) => control.child(label(shown, tokens::TEXT_M, tokens::WEIGHT_MEDIUM, color)),
        None => control,
    }
}

// why: a glyph is sized by its caller because some need an optical step down (the plus reads larger than a filter at the same size).
pub fn toolbar_button(
    key: impl Into<String>,
    name: impl Into<String>,
    glyph: El,
    shown: Option<&str>,
    press: Press,
    p: Palette,
) -> El {
    let control = button(key, name, press.is_available(), p);
    let color = press.ink(p.secondary, p);
    press.wire(tool(control, glyph, shown, color))
}

pub fn toolbar_action(
    key: impl Into<String>,
    name: impl Into<String>,
    glyph: El,
    shown: Option<&str>,
    press: Press,
    p: Palette,
) -> El {
    let control = button(key, name, press.is_available(), p);
    let color = press.ink(p.text, p);
    press.wire(tool(control, glyph, shown, color))
}

pub fn primary_button(
    key: impl Into<String>,
    name: impl Into<String>,
    press: Press,
    p: Palette,
) -> El {
    let name = name.into();
    let live = press.is_available();
    let control = button(key, name.clone(), live, p).px(tokens::SPACE_XL);
    let control = if live {
        control
            .fill(p.accent)
            .hover(p.accent)
            .press(p.accent_pressed)
    } else {
        control.fill(p.control)
    };
    let color = press.ink(p.on_accent, p);
    press.wire(control.child(label(name, tokens::TEXT_M, tokens::WEIGHT_MEDIUM, color)))
}

fn quiet_button(
    key: impl Into<String>,
    name: impl Into<String>,
    press: Press,
    ink: Color,
    p: Palette,
) -> El {
    let name = name.into();
    let control = button(key, name.clone(), press.is_available(), p)
        .px(tokens::SPACE_XL)
        .fill(p.control)
        .child(label(
            name,
            tokens::TEXT_M,
            tokens::WEIGHT_MEDIUM,
            press.ink(ink, p),
        ));
    press.wire(control)
}

pub fn secondary_button(
    key: impl Into<String>,
    name: impl Into<String>,
    press: Press,
    p: Palette,
) -> El {
    quiet_button(key, name, press, p.text, p)
}

// why: macOS marks the choice that can't be undone with red text on the standard button, and keeps the accent for the safe one.
pub fn danger_button(
    key: impl Into<String>,
    name: impl Into<String>,
    press: Press,
    p: Palette,
) -> El {
    quiet_button(key, name, press, p.danger_text, p)
}

// why: a row's pin draws while it is pinned or its row is selected, and otherwise only while the row is hovered; the list's keys reach it, so it is no Tab stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pin {
    pub pinned: bool,
    pub row_selected: bool,
}

pub fn pin_toggle(
    key: impl Into<String>,
    name: impl Into<String>,
    pin: Pin,
    press: Press,
    p: Palette,
) -> El {
    let (glyph, color) = if pin.pinned {
        (&icons::PIN_FILLED, p.icon)
    } else {
        (&icons::PIN, p.muted)
    };
    let shown = if pin.pinned || pin.row_selected {
        1.0
    } else {
        0.0
    };
    let toggle = row()
        .key(key)
        .role("button")
        .label(name)
        .focusable(false)
        .w(tokens::PIN_SLOT)
        .h(tokens::CONTROL)
        .items_center()
        .group_opacity(shown, 1.0)
        .child(icon(glyph, tokens::ICON_PIN).color(press.ink(color, p)));
    press.wire(toggle)
}
