use super::super::{
    form::{
        NameRule, Options, field_message, form_group, form_row, picker, popup_button, text_field,
    },
    press::{Edit, Press},
};
use crate::tokens::{self, Palette};
use rune::{El, TextEdit, col};

const SAMPLE_NAME: NameRule = NameRule { max: 80 };

spur_core::listed! {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Density {
        Comfortable,
        Compact,
    }
}

impl Density {
    fn title(self) -> &'static str {
        match self {
            Density::Comfortable => "Comfortable",
            Density::Compact => "Compact",
        }
    }
}

pub(super) fn forms<S: 'static>(p: Palette) -> El {
    let name = text_field(
        "gallery-field",
        &TextEdit::new("Hill Repeats"),
        "Name",
        Edit::drawn(),
        p,
    );
    let saving = text_field(
        "gallery-field-off",
        &TextEdit::new("Recovery Spin"),
        "Name",
        Edit::OFF,
        p,
    );
    let folder = popup_button("gallery-popup-off", "Folder", "Documents", Press::OFF, p);
    let density = picker(
        "gallery-picker",
        "Density",
        Options {
            all: &Density::ALL,
            title: Density::title,
        },
        Density::Comfortable,
        |_: &mut S, _| {},
        p,
    );
    col().w(tokens::FORM).gap(tokens::SPACE_M).children([
        form_group(
            [
                form_row("Name", None, name, p),
                form_row("Density", Some("How tightly rows pack."), density, p),
                form_row("Saving", Some("Unavailable while it saves."), saving, p),
                form_row("Folder", Some("Unavailable."), folder, p),
            ],
            p,
        ),
        field_message(SAMPLE_NAME.too_long(), p),
    ])
}
