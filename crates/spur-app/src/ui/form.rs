use super::{
    buttons::button,
    controls::label,
    icons,
    press::{Edit, Press},
    shell::framed,
};
use crate::tokens::{self, Palette};
use rune::{El, LiveRegion, PopupMenu, TextEdit, col, icon, row, text_input};

pub(super) fn field(key: &str, edit: &TextEdit, name: &str, p: Palette) -> El {
    text_input(edit, tokens::TEXT_M.style(tokens::WEIGHT_REGULAR))
        .key(key)
        .label(name)
        .placeholder(name, p.muted)
        .radius(tokens::RADIUS_CONTROL)
        .fill(p.control)
        .color(p.text)
}

pub fn text_field(key: &str, text: &TextEdit, name: &str, edit: Edit, p: Palette) -> El {
    let field = field(key, text, name, p)
        .color(edit.ink(p.text, p))
        .w(tokens::FORM_FIELD)
        .h(tokens::FIELD)
        .px(tokens::SPACE_L)
        .py(tokens::SPACE_M)
        .border(
            tokens::BORDER_S,
            if text.focused { p.accent } else { p.line },
        );
    edit.wire(field)
}

pub fn field_message(message: impl Into<String>, p: Palette) -> El {
    label(
        message,
        tokens::TEXT_S,
        tokens::WEIGHT_REGULAR,
        p.danger_text,
    )
    .w_full()
    .wrap()
    .live_region(LiveRegion::Polite)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameError {
    Empty,
    TooLong,
}

// why: the rule for a name nothing stores. A stored name is checked by the spur-core type that stores it; a form for one can still word its message with this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NameRule {
    pub max: usize,
}

impl NameRule {
    pub fn check(self, input: &str) -> Result<&str, NameError> {
        let name = input.trim();
        if name.is_empty() {
            Err(NameError::Empty)
        } else if name.chars().count() > self.max {
            Err(NameError::TooLong)
        } else {
            Ok(name)
        }
    }

    pub fn too_long(self) -> String {
        format!("Use {} characters or fewer.", self.max)
    }

    pub fn problem(self, input: &str) -> Option<String> {
        (self.check(input) == Err(NameError::TooLong)).then(|| self.too_long())
    }
}

pub fn popup_button(
    key: impl Into<String>,
    name: impl Into<String>,
    value: &str,
    press: Press,
    p: Palette,
) -> El {
    let control = button(key, name, press.is_available(), p)
        .role("combobox")
        .a11y_value(value)
        .w(tokens::POPUP_BUTTON)
        .pl(tokens::SPACE_L)
        .pr(tokens::SPACE_M)
        .gap(tokens::SPACE_S)
        .fill(p.control)
        .child(
            label(
                value,
                tokens::TEXT_M,
                tokens::WEIGHT_MEDIUM,
                press.ink(p.text, p),
            )
            .grow(1.0)
            .min_w(0.0)
            .truncate(),
        )
        .child(icon(&icons::UPDOWN, tokens::ICON_S).color(press.ink(p.faint, p)));
    press.wire(control)
}

#[derive(Clone, Copy)]
pub struct Options<T: 'static> {
    pub all: &'static [T],
    pub title: fn(T) -> &'static str,
}

impl<T: Copy + PartialEq> Options<T> {
    fn menu(self, current: T) -> PopupMenu {
        let selected = self
            .all
            .iter()
            .position(|option| *option == current)
            .map_or_else(String::new, |position| position.to_string());
        let items = self.all.iter().enumerate();
        PopupMenu::picker(
            items.map(|(position, option)| (position.to_string(), (self.title)(*option))),
            &selected,
        )
    }

    fn picked(self, id: Option<&str>) -> Option<T> {
        let position = id?.parse::<usize>().ok()?;
        self.all.get(position).copied()
    }
}

pub fn picker<S: 'static, T: Copy + PartialEq + 'static>(
    key: impl Into<String>,
    name: &str,
    options: Options<T>,
    current: T,
    pick: impl Fn(&mut S, T) + Clone + 'static,
    p: Palette,
) -> El {
    let key = key.into();
    let anchor = key.clone();
    let open = super::press::press_tx(move |_: &mut S, tx| {
        let pick = pick.clone();
        tx.popup_menu(
            options.menu(current),
            anchor.clone(),
            move |s: &mut S, id, _| {
                if let Some(option) = options.picked(id) {
                    pick(s, option);
                }
            },
        );
    });
    popup_button(key, name, (options.title)(current), open, p)
}

pub fn form_row(name: &str, detail: Option<&str>, control: El, p: Palette) -> El {
    let text = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(tokens::SPACE_XXS)
        .a11y_hidden()
        .child(label(name, tokens::TEXT_M, tokens::WEIGHT_MEDIUM, p.text))
        .children(
            detail.map(|detail| label(detail, tokens::TEXT_S, tokens::WEIGHT_REGULAR, p.tertiary)),
        );
    let control = match detail {
        Some(detail) => control.description(detail),
        None => control,
    };
    row()
        .w_full()
        .min_h(tokens::FORM_ROW)
        .py(tokens::SPACE_L)
        .gap(tokens::SPACE_XL)
        .items_center()
        .child(text)
        .child(control)
}

// why: the group insets its rows from its frame, so a `form_row` used alone, as in a dialog, lines up with the fields around it.
pub fn form_group(rows: impl IntoIterator<Item = El>, p: Palette) -> El {
    let rows: Vec<El> = rows.into_iter().collect();
    let last = rows.len().saturating_sub(1);
    framed(col().w(tokens::FORM), p.card_border).children(rows.into_iter().enumerate().map(
        |(index, row)| {
            let row = row.px(tokens::SPACE_XXL);
            if index < last {
                row.box_shadow(p.hairline(p.row_line))
            } else {
                row
            }
        },
    ))
}
