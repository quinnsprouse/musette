use crate::{
    tokens::{self, Palette},
    ui::{self, label},
};
use rune::{El, Story, el};

#[derive(Default)]
pub struct State {
    asking: bool,
    deleted: bool,
}

fn cancel(s: &mut State) {
    s.asking = false;
}

fn delete(s: &mut State) {
    s.deleted = true;
    s.asking = false;
}

fn view(s: &State, p: Palette) -> El {
    let status = if s.deleted {
        "The draft is deleted."
    } else {
        "One draft."
    };
    let ask = ui::press(|s: &mut State| s.asking = true).when(!s.deleted);
    let page = super::stage(p).center().gap(tokens::SPACE_XL).children([
        label(status, tokens::TEXT_M, tokens::WEIGHT_REGULAR, p.secondary),
        ui::secondary_button("delete", "Delete draft…", ask, p),
    ]);
    let mut layers = vec![page];
    // why: a change the person can't undo is asked about first. Its button is the red one, and the accent button is the safe choice, which Escape and a click outside also take.
    ui::dialog(
        ui::Dialog {
            key: "delete-draft",
            title: "Delete this draft?",
            description: Some("You can't undo this."),
            open: s.asking,
        },
        [],
        [
            ui::danger_button("confirm", "Delete", ui::press(delete), p),
            ui::primary_button("cancel", "Cancel", ui::press(cancel), p),
        ],
        cancel,
        p,
        &mut layers,
    );
    el().w_full().h_full().children(layers)
}

pub fn story(name: &'static str) -> Story<State> {
    Story::new(name, State::default, |s, cx| view(s, super::palette(cx))).trigger(
        'r',
        "Ask before deleting",
        |s, _| s.asking = true,
    )
}
