mod fields;
mod keys;
mod metrics;
mod overlay;
mod scenes;
mod view;
mod zones;

pub use fields::{
    FTP_FIELD, MAX_HR_FIELD, THRESHOLD_HR_FIELD, TypedFtp, floor_field, pick_heart_from,
    pick_power, set_switch, typed_floor, typed_ftp, typed_max_hr, typed_threshold_hr,
};

use crate::{
    app::{self, Action, Menu, Preferences, Route, Scene, Scope, Screen, Storage},
    tokens::Palette,
};
use rune::{Cx, El, KeyEvent, TextEdit, Tx, Waker};

spur_core::listed! {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum Section {
        #[default]
        General,
        Power,
        HeartRate,
        Overlay,
    }
}

impl Section {
    pub fn label(self) -> &'static str {
        match self {
            Section::General => "General",
            Section::Power => "Power",
            Section::HeartRate => "Heart rate",
            Section::Overlay => "Overlay",
        }
    }
}

// why: the typed numbers live here while a person types; each is saved only once it is a value core accepts, so a half-typed number never reaches the overlay.
pub struct State {
    pub section: Section,
    ftp: TextEdit,
    max_hr: TextEdit,
    threshold_hr: TextEdit,
    floors: [TextEdit; 4],
}

impl State {
    pub fn new(preferences: &Preferences) -> State {
        let number =
            |value: Option<u32>| TextEdit::new(value.map(|v| v.to_string()).unwrap_or_default());
        let floors = preferences.get(app::HEART_FLOORS);
        State {
            section: Section::default(),
            // why: empty unless the rider typed their own, because an empty field is how the FTP is left to Musette.
            ftp: number(app::own_ftp(preferences).map(spur_core::zone::Ftp::watts)),
            max_hr: number(preferences.get(app::MAX_HR)),
            threshold_hr: number(preferences.get(app::THRESHOLD_HR)),
            floors: [0, 1, 2, 3]
                .map(|index| number(floors.and_then(|floors| floors.get(index).copied()))),
        }
    }
}

fn open_settings(s: &mut app::State, tx: &mut Tx) {
    app::show(s, Route::Settings, tx);
}

impl Screen for State {
    const TITLE: &'static str = "Settings";
    const SCENES: &'static [Scene] = scenes::SCENES;
    const ACTIONS: &'static [Action] = app::gated![
        State,
        Action {
            id: "settings",
            title: "Settings…",
            menu: Menu::App,
            shortcut: Some("cmd+,"),
            scope: Scope::Anywhere,
            run: open_settings,
        },
    ];

    fn open(_: &Storage, preferences: &Preferences, _: &Waker) -> State {
        State::new(preferences)
    }

    fn view(app: &app::State, _: &mut Cx<app::State>, p: Palette) -> El {
        view::view(app, p)
    }

    fn key(app: &mut app::State, event: &KeyEvent, tx: &mut Tx) -> bool {
        keys::key(app, event, tx)
    }

    fn poll(&mut self, _: &mut Tx) -> bool {
        false
    }

    fn is_busy(&self) -> bool {
        false
    }
}
