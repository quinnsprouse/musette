mod fields;
mod heart;
mod keys;
mod metrics;
mod overlay;
mod parts;
mod scenes;
mod update;
mod view;
mod zones;

pub use fields::{
    FTP_FIELD, MAX_HR_FIELD, THRESHOLD_HR_FIELD, floor_field, follow_zwift, pick_heart_from,
    set_switch, smooth_power, typed_floor, typed_ftp, typed_max_hr, typed_threshold_hr,
};
pub use view::TRAFFIC_LIGHTS;

use crate::{
    app::{self, Preferences, Scene, Screen, Storage},
    tokens::Palette,
};
use rune::{Cx, El, KeyEvent, TextEdit, Tx, Waker};

spur_core::listed! {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum Tab {
        #[default]
        Zones,
        Overlay,
    }
}

impl Tab {
    pub fn label(self) -> &'static str {
        match self {
            Tab::Zones => "Zones",
            Tab::Overlay => "Overlay",
        }
    }
}

// why: the typed numbers live here while a person types; each is saved only once it is a value core accepts, so a half-typed number never reaches the overlay.
pub struct State {
    pub tab: Tab,
    // why: on, the usual case, leaves the FTP to what Zwift's targets show. It is kept here and not read back from the saved FTP, so clearing the field to type another number doesn't turn it on.
    follows_zwift: bool,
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
        let own = app::own_ftp(preferences).map(spur_core::zone::Ftp::watts);
        State {
            tab: Tab::default(),
            follows_zwift: own.is_none(),
            ftp: number(own),
            max_hr: number(preferences.get(app::MAX_HR)),
            threshold_hr: number(preferences.get(app::THRESHOLD_HR)),
            floors: [0, 1, 2, 3]
                .map(|index| number(floors.and_then(|floors| floors.get(index).copied()))),
        }
    }
}

impl Screen for State {
    const TITLE: &'static str = "Settings";
    const SCENES: &'static [Scene] = scenes::SCENES;

    fn open(_: &Storage, preferences: &Preferences, _: &Waker) -> State {
        State::new(preferences)
    }

    // why: Settings draws in its board's own colours, dark in both appearances, so it takes nothing from the palette.
    fn view(app: &app::State, _: &mut Cx<app::State>, _: Palette) -> El {
        view::view(app)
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
