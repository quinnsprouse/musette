use super::{Section, State};
use crate::app::{
    self, HEART_FLOORS, HEART_TAG, HEART_ZONES_FROM, HeartFrom, MAX_HR, Route, Scene, Switch,
};

pub(super) const SCENES: &[Scene] = &[
    ("settings/general", general),
    ("settings/power", power),
    ("settings/power-wrong", power_wrong),
    ("settings/power-automatic", power_automatic),
    ("settings/power-waiting", power_waiting),
    ("settings/contrast", contrast),
    ("settings/heart-rate", heart_rate),
    ("settings/heart-rate-empty", heart_rate_empty),
    ("settings/heart-rate-custom", heart_rate_custom),
    ("settings/overlay", overlay),
];

// why: made-up numbers in the shape a rider types them.
const SCENE_FTP: u32 = 245;
const SCENE_LEARNED_FTP: u32 = 208;
const SCENE_MAX_HR: u32 = 188;
const SCENE_FLOORS: [u32; 4] = [115, 134, 152, 168];

fn showing(s: &mut app::State, section: Section) {
    *s = app::State::scene();
    s.route = Route::Settings;
    s.preferences.set(app::FTP, Some(SCENE_FTP));
    s.preferences.set(MAX_HR, Some(SCENE_MAX_HR));
    open(s, section);
}

// why: the fields are filled from the preferences when the screen opens, as at launch.
fn open(s: &mut app::State, section: Section) {
    s.screens.settings = State::new(&s.preferences);
    s.screens.settings.section = section;
}

fn general(s: &mut app::State) {
    showing(s, Section::General);
}

fn power(s: &mut app::State) {
    showing(s, Section::Power);
}

fn power_wrong(s: &mut app::State) {
    power(s);
    *s.screens.settings.ftp_field() = rune::TextEdit::new("2450");
}

// why: the usual case: nothing typed, and Zwift's targets have shown the FTP.
fn power_automatic(s: &mut app::State) {
    power_waiting(s);
    s.preferences
        .set(app::LEARNED_FTP, Some(SCENE_LEARNED_FTP));
}

// why: a first launch, before Zwift has set a target.
fn power_waiting(s: &mut app::State) {
    *s = app::State::scene();
    s.route = Route::Settings;
    open(s, Section::Power);
}

// why: Increase Contrast is a system setting, so the one scene that turns it on is where its palette is judged.
fn contrast(s: &mut app::State) {
    power(s);
    s.increase_contrast = true;
}

fn heart_rate(s: &mut app::State) {
    showing(s, Section::HeartRate);
}

fn heart_rate_empty(s: &mut app::State) {
    *s = app::State::scene();
    s.route = Route::Settings;
    open(s, Section::HeartRate);
}

fn heart_rate_custom(s: &mut app::State) {
    showing(s, Section::HeartRate);
    s.preferences.set(HEART_ZONES_FROM, HeartFrom::Custom);
    s.preferences.set(HEART_FLOORS, Some(SCENE_FLOORS));
    open(s, Section::HeartRate);
}

fn overlay(s: &mut app::State) {
    showing(s, Section::Overlay);
    HEART_TAG.set(&mut s.preferences, Switch::On);
}
