use super::show;
use crate::support::{Folder, click, launch, settle};
use spur::app::ride::{SPOTS, Status};
use spur::app::{
    FTP, HEART_TAG, MAX_HR, NUDGE, OPEN_BAR, POSITION, POWER_SHOWN, Position, Power, Switch,
    ride_settings, set_position,
};
use spur::screens::settings::Tab;
use spur::tokens::WINDOW;
use spur_core::ride::{Config, PowerShown};
use spur_core::zone::Ftp;

#[test]
fn the_ride_settings_come_from_the_preferences_and_keep_the_unmeasured_defaults() {
    let folder = Folder::new("ride-settings");
    let mut rt = launch(folder.storage(), WINDOW);
    let before = ride_settings(&rt.state.preferences);
    let automatic = Config {
        learn_ftp: true,
        ..Config::default()
    };
    assert_eq!(
        before.config, automatic,
        "with no FTP typed, Musette works it out"
    );
    rt.update(|s, _| {
        s.preferences.set(FTP, Some(260));
        s.preferences.set(MAX_HR, Some(190));
        s.preferences.set(POWER_SHOWN, Power::ThreeSecond);
        OPEN_BAR.set(&mut s.preferences, Switch::Off);
        NUDGE.set(&mut s.preferences, Switch::Off);
    });
    let settings = ride_settings(&rt.state.preferences);
    let defaults = Config::default();
    assert_eq!(settings.config.ftp, Ftp::new(260).unwrap_or_default());
    assert!(
        !settings.config.learn_ftp,
        "a typed FTP is the rider's to keep"
    );
    assert_eq!(settings.config.power_shown, PowerShown::ThreeSecond);
    assert!(!settings.config.auto_open_bar && !settings.config.nudge);
    assert_eq!(settings.config.heart_zones, None, "the tag is off");
    assert_eq!(settings.config.early_margin_ms, defaults.early_margin_ms);
    assert_eq!(settings.config.rounding, defaults.rounding);
    assert_eq!(settings.config.stop, defaults.stop);
    rt.update(|s, _| HEART_TAG.set(&mut s.preferences, Switch::On));
    assert!(
        ride_settings(&rt.state.preferences)
            .config
            .heart_zones
            .is_some()
    );
}

#[test]
fn overlay_choices_apply_at_once_and_survive_a_relaunch() {
    let folder = Folder::new("overlay-choices");
    let mut rt = launch(folder.storage(), WINDOW);
    show(&mut rt, Tab::Overlay);
    click(&mut rt, "position-0");
    click(&mut rt, "nudge");
    click(&mut rt, "smooth-power");
    click(&mut rt, "open-bar");
    click(&mut rt, "heart-tag");
    assert!(!OPEN_BAR.get(&rt.state.preferences).is_on());
    assert!(HEART_TAG.get(&rt.state.preferences).is_on());
    assert_eq!(rt.state.preferences.get(POSITION), Position::TopLeft);
    assert_eq!(rt.state.preferences.get(POWER_SHOWN), Power::ThreeSecond);
    drop(rt);
    let rt = launch(folder.storage(), WINDOW);
    let settings = ride_settings(&rt.state.preferences);
    assert_eq!(settings.spot, Position::TopLeft.spot());
    assert!(!settings.config.nudge && !settings.config.auto_open_bar);
    assert!(HEART_TAG.get(&rt.state.preferences).is_on());
    assert_eq!(settings.config.power_shown, PowerShown::ThreeSecond);
}

// why: Settings shows whether Zwift is there from what the overlay last told the window, and waits for Zwift until it has been told.
#[test]
fn the_overlay_tab_says_what_the_overlay_told_the_window() {
    let mut rt = launch(Folder::new("zwift-status").storage(), WINDOW);
    show(&mut rt, Tab::Overlay);
    let shown =
        |rt: &rune::Runtime<crate::support::State>| format!("{:?}", rt.accessibility_json());
    assert!(shown(&rt).contains("Waiting for Zwift. The overlay starts when Zwift does."));
    rt.update(|s, _| {
        s.zwift = Status {
            connected: true,
            title: "Zwift is connected".to_owned(),
            detail: "Sweet Spot Builder, block 2 of 9".to_owned(),
        };
    });
    settle(&mut rt);
    assert!(shown(&rt).contains("Zwift is connected. Sweet Spot Builder, block 2 of 9"));
}

// why: the menu's Position rows and Settings' picker share `set_position`, so a spot chosen from the menu is saved too and the two always agree.
#[test]
fn every_spot_is_a_position_and_the_menu_s_choice_is_saved() {
    for spot in SPOTS {
        assert_eq!(Position::of(spot).spot(), spot);
    }
    assert_eq!(Position::ALL.len(), SPOTS.len());
    let folder = Folder::new("menu-position");
    let mut rt = launch(folder.storage(), WINDOW);
    rt.update(|s, _| set_position(s, Position::of(spur::app::ride::Spot::TopRight)));
    assert!(folder.read("prefs.json").contains("top_right"));
    drop(rt);
    let rt = launch(folder.storage(), WINDOW);
    assert_eq!(rt.state.preferences.get(POSITION), Position::TopRight);
    assert_eq!(
        ride_settings(&rt.state.preferences).spot,
        spur::app::ride::Spot::TopRight
    );
}
