use super::{pick_power, set_switch};
use crate::{
    app::{
        self, HEART_TAG, NUDGE, OPEN_BAR, POSITION, POWER_SHOWN, Position, Power, Switch,
        SwitchPref,
    },
    tokens::Palette,
    ui,
};
use rune::El;

const SWITCH: ui::Options<Switch> = ui::Options {
    all: &Switch::ALL,
    title: Switch::label,
};

fn switch(
    s: &app::State,
    key: &str,
    name: &str,
    detail: Option<&str>,
    pref: SwitchPref,
    p: Palette,
) -> El {
    let picker = ui::picker(
        key,
        name,
        SWITCH,
        pref.get(&s.preferences),
        move |s: &mut app::State, value| set_switch(s, pref, value),
        p,
    );
    ui::form_row(name, detail, picker, p)
}

pub(super) fn overlay(s: &app::State, p: Palette) -> El {
    let position = ui::picker(
        "position",
        "Position",
        ui::Options {
            all: &Position::ALL,
            title: Position::label,
        },
        s.preferences.get(POSITION),
        app::set_position,
        p,
    );
    let power = ui::picker(
        "power-shown",
        "Power shown",
        ui::Options {
            all: &Power::ALL,
            title: Power::label,
        },
        s.preferences.get(POWER_SHOWN),
        |s: &mut app::State, power| pick_power(s, power),
        p,
    );
    ui::form_group(
        [
            ui::form_row(
                "Position",
                Some("Along the top of the screen."),
                position,
                p,
            ),
            switch(
                s,
                "open-bar",
                "Open the bar around each new block",
                None,
                OPEN_BAR,
                p,
            ),
            switch(
                s,
                "nudge",
                "Nudge when you drift off target",
                None,
                NUDGE,
                p,
            ),
            switch(
                s,
                "heart-tag",
                "Heart-rate zone in the bar",
                Some("Adds Z1 to Z5 beside your heart rate."),
                HEART_TAG,
                p,
            ),
            ui::form_row("Power shown", None, power, p),
        ],
        p,
    )
}
