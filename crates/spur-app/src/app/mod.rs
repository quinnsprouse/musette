mod actions;
pub mod login;
mod preferences;
pub mod ride;
mod scenes;
mod screen;
mod storage;
pub mod update;
pub mod workouts;

pub use crate::gated;
pub use crate::screens::Route;
pub use actions::{Action, Menu, Scope, actions, menu_items};
pub use preferences::{
    APPEARANCE, Appearance, ESTIMATED_MAX_HR, FTP, HEART_FLOORS, HEART_TAG, HEART_ZONES_FROM,
    HeartFrom, LEARNED_FTP, MAX_HR, NUDGE, OPEN_BAR, POSITION, POWER_SHOWN, Position, Power, Pref,
    Preferences, Switch, SwitchPref, THRESHOLD_HR, apply_to_overlay, ftp, heart_zones, learned_ftp,
    own_ftp, ride_settings, save_learned_ftp, set_position,
};
pub use scenes::{Scene, scenes};
pub use screen::{Routed, Screen};
pub use storage::{Storage, ZWIFT_WORKOUTS, zwift_workouts};

use crate::{
    log,
    screens::Screens,
    tokens::{Contrast, Palette, Scheme},
};
use rune::{Cx, El, Key, KeyEvent, Tx, Waker};
use std::sync::{Arc, OnceLock};

type Wake = Arc<OnceLock<Waker>>;

pub struct State {
    pub update: update::State,
    pub login: login::State,
    pub workouts: workouts::State,
    pub route: Route,
    pub screens: Screens,
    pub preferences: Preferences,
    pub storage: Storage,
    pub increase_contrast: bool,
    // why: the overlay and the window's handle on a launch that put the panel up; None in tests, scenes and measurement runs.
    pub ride: Option<ride::Link>,
    // why: whether Zwift is there and what Musette follows, as the overlay last told it; Settings shows it. It waits for Zwift until an overlay says otherwise.
    pub zwift: ride::Status,
    wake: Wake,
}

impl State {
    pub fn new(storage: Storage) -> State {
        let wake = Wake::default();
        let preferences = Preferences::open(&storage);
        let screens = Screens::open(&storage, &preferences, &forward(&wake));
        State::with(storage, preferences, screens, wake)
    }

    fn with(storage: Storage, preferences: Preferences, screens: Screens, wake: Wake) -> State {
        State {
            update: update::State::new(forward(&wake)),
            login: login::State::default(),
            workouts: workouts::State::new(&storage, forward(&wake)),
            route: Route::HOME,
            screens,
            preferences,
            storage,
            increase_contrast: spur_platform::increase_contrast(),
            ride: None,
            zwift: ride::Status::default(),
            wake,
        }
    }

    // why: news of an update is a card in Settings, not a dialog over it, so only a screen's own dialog holds the window.
    pub fn is_modal(&self) -> bool {
        self.screens.is_modal()
    }

    pub fn is_busy(&self) -> bool {
        self.update.is_busy() || self.workouts.is_busy() || self.screens.is_busy()
    }

    // why: what a screen built after the window opened, as a scene builds one, gives its jobs.
    pub fn waker(&self) -> Waker {
        forward(&self.wake)
    }
}

// why: Rune hands over its waker in setup, after the screens have opened, so every job wakes the window through the cell setup fills; until then waking does nothing.
fn forward(wake: &Wake) -> Waker {
    let wake = wake.clone();
    Arc::new(move || {
        if let Some(waker) = wake.get() {
            waker();
        }
    })
}

pub fn init() -> State {
    State::new(Storage::memory())
}

pub fn setup(s: &mut State, waker: Waker) {
    if s.wake.set(waker).is_err() {
        log::event("app", "setup ran twice; the first waker stays");
    }
    launched(s);
}

// why: setup runs after init, where main.rs hands over the overlay; only then may the workouts be offered to it. The overlay took the saved settings when it was made.
fn launched(s: &mut State) {
    let Some(link) = &s.ride else {
        return;
    };
    s.workouts.live(link);
}

pub fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    let updated = s.update.poll(tx);
    offer_update(s);
    let offered = s.workouts.poll();
    s.screens.poll(tx) || updated || offered
}

// why: the rider can take Musette out of their login items in System Settings, so the switch is checked against macOS each time the window comes forward, which opening Settings does.
pub fn focused(s: &mut State, focused: bool, _: &mut Tx) {
    if focused {
        s.login.refresh();
    }
}

// why: the checker stays the owner of what is available and of an install; the overlay is told each thing once. A check that answered offers the newer version or takes the offer back, and an install's steps change what the pill says, until the last one quits the app so the new version opens. Tests, scenes and measurement runs have no overlay, and there the answers are left with the checker.
fn offer_update(s: &mut State) {
    let Some(link) = &s.ride else {
        return;
    };
    if let Some(found) = s.update.report() {
        ride::offer_update(&link.overlay, found);
    }
    match s.update.step() {
        Some(update::Step::Began) => ride::update_began(&link.overlay),
        Some(update::Step::Retry) => ride::offer_update(&link.overlay, s.update.newer()),
        Some(update::Step::HandedOver) => ride::update_handed_over(&link.overlay),
        Some(update::Step::Installed) => link.window.quit(),
        None => {}
    }
}

// why: Update, from the pill, the menu and the dialog: one door, so the pill learns an install began whichever was pressed.
pub fn install_update(s: &mut State) {
    s.update.install();
    offer_update(s);
}

// why: an accessory app has no Dock icon and Rune brings nothing back for one, so launching Musette again opens its window here.
pub fn reopen(s: &mut State, _: bool, _: &mut Tx) -> bool {
    let Some(link) = &s.ride else {
        return false;
    };
    link.window.open();
    ride::peek(&link.overlay);
    true
}

pub fn show(s: &mut State, route: Route, tx: &mut Tx) {
    s.route = route;
    tx.instant();
}

pub fn back_on_escape(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if event.key != Key::Escape {
        return false;
    }
    show(s, Route::HOME, tx);
    true
}

pub fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if s.is_modal() {
        return false;
    }
    if actions::key(s, event, tx) {
        return true;
    }
    s.route.key(s, event, tx)
}

// why: the one rule for the palette: the appearance preference over the system's, and the Increase Contrast setting.
pub fn palette(s: &State, system_dark: bool) -> Palette {
    let dark = s.preferences.get(APPEARANCE).is_dark(system_dark);
    Palette::new(
        Scheme::from_dark(dark),
        Contrast::from_increased(s.increase_contrast),
    )
}

pub fn playground_dark(s: &State) -> bool {
    // why: Playground::dark is given only the state, so System asks AppKit for the appearance.
    palette(s, spur_platform::dark_appearance()).scheme == Scheme::Dark
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let p = palette(s, cx.system_dark());
    s.route.view(s, cx, p)
}
