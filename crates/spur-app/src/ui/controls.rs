use super::{
    buttons::button,
    form::field,
    icons,
    press::{Edit, Press},
    shell::elevated,
};
use crate::tokens::{self, Palette, Type};
use rune::{Color, El, Icon, TextEdit, el, icon, row, text};

pub const GRAPHIC: &str = "image";
const SEARCH_ICON_LEFT: f32 = tokens::SPACE_M;
const SEARCH_TEXT_LEFT: f32 = SEARCH_ICON_LEFT + tokens::ICON_S + tokens::SPACE_S;

pub fn label(value: impl Into<String>, ty: Type, weight: f32, color: Color) -> El {
    text(value.into()).font(ty.style(weight)).color(color)
}

// why: a row that picks what the screen shows is a tab, read as selected or not; a row that only acts stays a button. Either carries what pressing it does.
pub enum NavKind {
    Action(Press),
    Tab { selected: bool, press: Press },
}

pub fn nav_row(
    key: impl Into<String>,
    name: impl Into<String>,
    leading: El,
    trailing: Option<String>,
    kind: NavKind,
    p: Palette,
) -> El {
    let name = name.into();
    let (tab, press) = match kind {
        NavKind::Action(press) => (None, press),
        NavKind::Tab { selected, press } => (Some(selected), press),
    };
    let selected = tab == Some(true);
    let color = press.ink(if selected { p.text } else { p.nav_text }, p);
    let mut item = button(key, name.clone(), press.is_available(), p)
        .h(tokens::NAV_ROW)
        .px(tokens::SPACE_M)
        .gap(tokens::SPACE_M)
        .child(leading)
        .child(
            label(name, tokens::TEXT_M, tokens::WEIGHT_MEDIUM, color)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        );
    if let Some(selected) = tab {
        item = item.role("tab").focus_selected(selected);
    }
    if selected {
        item = item.fill(p.nav_selected).hover(p.nav_selected);
    }
    if let Some(trailing) = trailing {
        let color = press.ink(if selected { p.tertiary } else { p.muted }, p);
        item = item.child(label(
            trailing,
            tokens::TEXT_S,
            tokens::WEIGHT_REGULAR,
            color,
        ));
    }
    press.wire(item)
}

pub fn tab(
    key: impl Into<String>,
    name: impl Into<String>,
    count: Option<usize>,
    selected: bool,
    press: Press,
    p: Palette,
) -> El {
    let name = name.into();
    let color = press.ink(if selected { p.text } else { p.secondary }, p);
    let count_color = press.ink(p.tertiary, p);
    let item = button(key, name.clone(), press.is_available(), p)
        .px(tokens::SPACE_L)
        .gap(tokens::SPACE_S)
        .role("tab")
        .focus_selected(selected)
        .child(label(name, tokens::TEXT_M, tokens::WEIGHT_MEDIUM, color))
        .children(count.map(|count| {
            label(
                count.to_string(),
                tokens::TEXT_S,
                tokens::WEIGHT_REGULAR,
                count_color,
            )
        }));
    let item = if selected {
        item.fill(p.control).hover(p.control)
    } else {
        item
    };
    press.wire(item)
}

// why: a `tab` or a tab `nav_row` is one of a set only inside a parent that says so; `list` is the row or column that holds them.
pub fn tablist(list: El, tabs: impl IntoIterator<Item = El>) -> El {
    list.role("tablist").gap(tokens::SPACE_XXS).children(tabs)
}

pub fn segmented(children: impl IntoIterator<Item = El>, p: Palette) -> El {
    row()
        .role("radiogroup")
        .padding(tokens::SPACE_XXS)
        .gap(tokens::SPACE_XXS)
        .radius(tokens::RADIUS_SEGMENT)
        .fill(p.control)
        .children(children)
}

// why: a segment that says its choice in a word or two, for choices no icon stands for; as wide as its words.
pub fn text_segment(
    key: impl Into<String>,
    name: impl Into<String>,
    selected: bool,
    press: Press,
    p: Palette,
) -> El {
    let name = name.into();
    let ink = press.ink(if selected { p.text } else { p.muted }, p);
    let cell = button(key, name.clone(), press.is_available(), p)
        .h(tokens::SEGMENT_HEIGHT)
        .px(tokens::SPACE_L)
        .radius(tokens::RADIUS_CELL)
        .center()
        .role("radio")
        .focus_selected(selected)
        .child(label(name, tokens::TEXT_M, tokens::WEIGHT_MEDIUM, ink));
    let cell = if selected {
        elevated(cell.fill(p.panel).hover(p.panel), p.elevation_control())
    } else {
        cell
    };
    press.wire(cell)
}

pub fn segment(
    key: impl Into<String>,
    name: impl Into<String>,
    glyph: &'static Icon,
    selected: bool,
    press: Press,
    p: Palette,
) -> El {
    let ink = press.ink(if selected { p.text } else { p.faint }, p);
    let cell = button(key, name, press.is_available(), p)
        .size(tokens::CONTROL, tokens::SEGMENT_HEIGHT)
        .radius(tokens::RADIUS_CELL)
        .center()
        .role("radio")
        .focus_selected(selected)
        .child(icon(glyph, tokens::ICON_M).color(ink));
    let cell = if selected {
        elevated(cell.fill(p.panel).hover(p.panel), p.elevation_control())
    } else {
        cell
    };
    press.wire(cell)
}

pub fn search_field(key: &str, text: &TextEdit, placeholder: &str, edit: Edit, p: Palette) -> El {
    let field = field(key, text, placeholder, p)
        .color(edit.ink(p.text, p))
        .size(tokens::SEARCH, tokens::CONTROL)
        .shrink()
        .min_w(tokens::SEARCH_MIN)
        .pl(SEARCH_TEXT_LEFT)
        .pr(tokens::SPACE_L)
        .py(tokens::SPACE_S)
        .child(
            icon(&icons::SEARCH, tokens::ICON_S)
                .color(edit.ink(p.muted, p))
                .absolute(SEARCH_ICON_LEFT, tokens::SEARCH_ICON_TOP),
        );
    let field = if text.focused {
        field.border(tokens::BORDER_S, p.accent)
    } else {
        field
    };
    edit.wire(field)
}

pub fn avatar(initial: char, p: Palette) -> El {
    row()
        .size(tokens::AVATAR, tokens::AVATAR)
        .radius(tokens::RADIUS_AVATAR)
        .fill(p.avatar)
        .center()
        .a11y_hidden()
        .child(label(
            initial.to_string(),
            tokens::TEXT_XXS,
            tokens::WEIGHT_BOLD,
            p.icon,
        ))
}

// why: a fill that is itself a graphic, such as a status dot, is marked `GRAPHIC`, which tests/app/contrast.rs holds to the graphic bar instead of reading as a background; mark every such fill here.
pub(super) fn graphic(fill: El) -> El {
    fill.role(GRAPHIC)
}

pub(super) fn status_dot(color: Color, p: Palette) -> El {
    row()
        .w(tokens::AVATAR)
        .center()
        .a11y_hidden()
        .child(graphic(
            el().size(tokens::DOT, tokens::DOT)
                .radius(tokens::RADIUS_DOT)
                .fill(color)
                .box_shadow(p.dot_ring(color)),
        ))
}
