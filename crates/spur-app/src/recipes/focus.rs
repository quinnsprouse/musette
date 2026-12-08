use crate::{
    tokens::{self, Palette},
    ui::{self, label},
};
use rune::{El, Story, TextEdit, col, row};

pub struct State {
    name: TextEdit,
    email: TextEdit,
    submitted: Option<String>,
}

fn focused(text: &str) -> TextEdit {
    let mut edit = TextEdit::new(text);
    edit.focused = true;
    edit
}

fn view(s: &State, p: Palette) -> El {
    let name = ui::text_field(
        "name",
        &s.name,
        "Name",
        ui::edit(|s: &mut State| &mut s.name),
        p,
    )
    .on_submit(|s: &mut State, _| s.email.focused = true);
    let email = ui::text_field(
        "email",
        &s.email,
        "Email",
        ui::edit(|s: &mut State| &mut s.email),
        p,
    )
    .on_submit(|s: &mut State, tx| {
        s.submitted = tx.focused().map(|key| format!("Return came from {key}."));
        tx.blur();
    });
    // why: Tab follows the page's order; macOS stops on buttons only while Keyboard navigation is on.
    let edit_email = ui::secondary_button(
        "edit-email",
        "Edit email",
        ui::press(|s: &mut State| s.email.focused = true),
        p,
    );
    let holder = match (s.name.focused, s.email.focused) {
        (true, _) => "Name has focus.",
        (_, true) => "Email has focus.",
        _ => "No field has focus.",
    };
    let status = col().gap(tokens::SPACE_XS).children(
        [Some(holder.to_owned()), s.submitted.clone()]
            .into_iter()
            .flatten()
            .map(|line| label(line, tokens::TEXT_S, tokens::WEIGHT_REGULAR, p.secondary)),
    );
    let form = col().w(tokens::FORM).gap(tokens::SPACE_XL).children([
        ui::form_group(
            [
                ui::form_row("Name", Some("Return moves to Email."), name, p),
                ui::form_row(
                    "Email",
                    Some("Return submits and leaves the field."),
                    email,
                    p,
                ),
            ],
            p,
        ),
        row()
            .w_full()
            .items_center()
            .justify_between()
            .child(status)
            .child(edit_email),
    ]);
    super::stage(p).center().child(form)
}

pub fn story(name: &'static str) -> Story<State> {
    let init = || State {
        name: focused(""),
        email: TextEdit::new(""),
        submitted: None,
    };
    Story::new(name, init, |s, cx| view(s, super::palette(cx)))
}
