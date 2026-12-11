use super::{State, Tab, follow_zwift};
use crate::app::{
    self, HEART_FLOORS, HEART_TAG, HEART_ZONES_FROM, HeartFrom, MAX_HR, Route, Scene, Switch,
    THRESHOLD_HR,
    login::{self, Ask},
    ride::Status,
};
use crate::tokens::{BOARD_FTP_WATTS, BOARD_MAX_HEART_RATE};

pub(super) const SCENES: &[Scene] = &[
    ("settings/zones", zones),
    ("settings/zones-waiting", zones_waiting),
    ("settings/zones-own", zones_own),
    ("settings/zones-own-wrong", zones_own_wrong),
    ("settings/zones-threshold", zones_threshold),
    ("settings/zones-custom", zones_custom),
    ("settings/contrast", contrast),
    ("settings/overlay", overlay),
    ("settings/overlay-waiting", overlay_waiting),
    ("settings/overlay-login-on", overlay_login_on),
    ("settings/overlay-login-refused", overlay_login_refused),
    ("settings/overlay-login-unavailable", overlay_login_unavailable),
];

// why: made-up numbers in the shape a rider types them; the FTP and the maximum are the board's.
const SCENE_THRESHOLD_HR: u32 = 168;
const SCENE_FLOORS: [u32; 4] = [115, 134, 152, 168];

// why: the fields are filled from the preferences when the screen opens, as at launch.
fn open(s: &mut app::State, tab: Tab) {
    s.screens.settings = State::new(&s.preferences);
    s.screens.settings.tab = tab;
}

// why: the usual window: Zwift's targets have shown the FTP, and the rider typed a maximum heart rate.
fn showing(s: &mut app::State, tab: Tab) {
    *s = app::State::scene();
    s.route = Route::Settings;
    s.preferences
        .set(app::LEARNED_FTP, Some(BOARD_FTP_WATTS));
    s.preferences.set(MAX_HR, Some(BOARD_MAX_HEART_RATE));
    open(s, tab);
}

fn zones(s: &mut app::State) {
    showing(s, Tab::Zones);
}

// why: a first launch, before Zwift has set a target or the rider has typed a heart rate.
fn zones_waiting(s: &mut app::State) {
    *s = app::State::scene();
    s.route = Route::Settings;
    open(s, Tab::Zones);
}

// why: the switch turned off, so the FTP is the rider's own in a field.
fn zones_own(s: &mut app::State) {
    zones(s);
    follow_zwift(s, false);
}

fn zones_own_wrong(s: &mut app::State) {
    zones_own(s);
    *s.screens.settings.ftp_field() = rune::TextEdit::new("2450");
}

fn zones_threshold(s: &mut app::State) {
    showing(s, Tab::Zones);
    s.preferences
        .set(HEART_ZONES_FROM, HeartFrom::Threshold);
    s.preferences
        .set(THRESHOLD_HR, Some(SCENE_THRESHOLD_HR));
    open(s, Tab::Zones);
}

fn zones_custom(s: &mut app::State) {
    showing(s, Tab::Zones);
    s.preferences.set(HEART_ZONES_FROM, HeartFrom::Custom);
    s.preferences.set(HEART_FLOORS, Some(SCENE_FLOORS));
    open(s, Tab::Zones);
}

// why: Increase Contrast is a system setting, so the one scene that turns it on is where its colours are judged.
fn contrast(s: &mut app::State) {
    zones(s);
    s.increase_contrast = true;
}

// why: the Overlay tab mid-ride, with Zwift there and a workout under way.
fn riding(s: &mut app::State) {
    showing(s, Tab::Overlay);
    HEART_TAG.set(&mut s.preferences, Switch::On);
    s.zwift = Status {
        connected: true,
        title: "Zwift connected".to_owned(),
        detail: "Threshold 5 \u{d7} 4, block 4 of 5".to_owned(),
    };
}

// why: the signed app, where macOS answers; Musette is not among the login items until the rider turns the switch on.
fn overlay(s: &mut app::State) {
    riding(s);
    s.login.preview(Ask::Read, login::Status::Off);
}

// why: a launch before Zwift is open.
fn overlay_waiting(s: &mut app::State) {
    zones_waiting(s);
    s.screens.settings.tab = Tab::Overlay;
    s.login.preview(Ask::Read, login::Status::Off);
}

fn overlay_login_on(s: &mut app::State) {
    riding(s);
    s.login.preview(Ask::Change(true), login::Status::On);
}

// why: the rider turned the switch on and macOS holds Musette back until they allow it in System Settings.
fn overlay_login_refused(s: &mut app::State) {
    riding(s);
    s.login
        .preview(Ask::Change(true), login::Status::NeedsApproval);
}

// why: an unsigned run, a replay or a test, where nothing stands in for macOS and the switch can't be turned.
fn overlay_login_unavailable(s: &mut app::State) {
    riding(s);
}
