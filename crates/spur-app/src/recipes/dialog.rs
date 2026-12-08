use crate::{
    tokens::{self, Palette},
    ui::{self, label},
};
use rune::{El, Story, el};

#[derive(Default)]
pub struct State {
    open: bool,
    archived: bool,
}

fn close(s: &mut State) {
    s.open = false;
}

fn confirm(s: &mut State) {
    s.archived = true;
    s.open = false;
}

fn view(s: &State, p: Palette) -> El {
    let status = if s.archived {
        "The draft is in the archive."
    } else {
        "One draft."
    };
    let archive = ui::press(|s: &mut State| s.open = true).when(!s.archived);
    let page = super::stage(p).center().gap(tokens::SPACE_XL).children([
        label(status, tokens::TEXT_M, tokens::WEIGHT_REGULAR, p.secondary),
        ui::secondary_button("archive", "Archive draft…", archive, p),
    ]);
    let mut layers = vec![page];
    ui::dialog(
        ui::Dialog {
            key: "archive-draft",
            title: "Archive this draft?",
            description: Some("You can restore it from the archive."),
            open: s.open,
        },
        [],
        [
            ui::secondary_button("cancel", "Cancel", ui::press(close), p),
            ui::primary_button("confirm", "Archive", ui::press(confirm), p),
        ],
        close,
        p,
        &mut layers,
    );
    el().w_full().h_full().children(layers)
}

pub fn story(name: &'static str) -> Story<State> {
    Story::new(name, State::default, |s, cx| view(s, super::palette(cx))).trigger(
        'r',
        "Open the dialog",
        |s, _| s.open = true,
    )
}
