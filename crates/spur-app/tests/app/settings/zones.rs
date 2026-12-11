use crate::support::{Folder, State, click, launch, runtime, settle, type_into};
use rune::Runtime;
use spur::app::{
    FTP, HEART_FLOORS, HEART_ZONES_FROM, HeartFrom, LEARNED_FTP, MAX_HR, heart_zones,
    ride_settings, save_learned_ftp,
};
use spur::screens::settings::{FTP_FIELD, MAX_HR_FIELD, floor_field};
use spur::tokens::WINDOW;
use spur_core::zone::{Ftp, HrZone, PowerZone};

fn scene(name: &str) -> Runtime<State> {
    let mut rt = runtime(name, false, WINDOW);
    settle(&mut rt);
    rt
}

fn tree(rt: &Runtime<State>) -> String {
    format!("{:?}", rt.accessibility_json())
}

fn typed(rt: &mut Runtime<State>, key: &str, value: &str) {
    type_into(rt, key, value);
    settle(rt);
}

// why: the usual window: nothing typed, the switch on, and the FTP is what Zwift's targets showed.
#[test]
fn the_ftp_follows_zwift_until_the_switch_is_turned_off() {
    let mut rt = scene("settings/zones");
    assert!(rt.state.screens.settings.follows_zwift());
    assert_eq!(rt.find(FTP_FIELD), None, "nothing to type while it follows");
    let shown = tree(&rt);
    assert!(shown.contains("FTP, 245 W, from Zwift"), "{shown}");
    assert!(shown.contains("Threshold, 95 to 105%, 232 to 258 W"));
    assert!(ride_settings(&rt.state.preferences).config.learn_ftp);

    click(&mut rt, "follow-zwift");
    assert!(!rt.state.screens.settings.follows_zwift());
    assert_eq!(
        rt.state.preferences.get(FTP),
        Some(245),
        "the FTP in use becomes the rider's, so no zone moves"
    );
    assert_eq!(rt.state.screens.settings.ftp_text().text, "245");
    assert!(!ride_settings(&rt.state.preferences).config.learn_ftp);

    click(&mut rt, "follow-zwift");
    assert_eq!(rt.state.preferences.get(FTP), None);
    assert!(ride_settings(&rt.state.preferences).config.learn_ftp);
}

#[test]
fn a_typed_ftp_is_saved_and_moves_every_power_zone() {
    let mut rt = scene("settings/zones-own");
    typed(&mut rt, FTP_FIELD, "300");
    assert_eq!(rt.state.preferences.get(FTP), Some(300));
    let shown = tree(&rt);
    for zone in PowerZone::ALL {
        assert!(shown.contains(zone.name()), "{zone:?} is listed");
    }
    assert!(
        shown.contains("Threshold, 95 to 105%, 284 to 316 W"),
        "{shown}"
    );
}

// why: an emptied field is a number half typed, so the switch stays off and the last FTP that was saved stays in use.
#[test]
fn an_ftp_out_of_range_or_emptied_is_kept_unsaved_with_a_message() {
    let mut rt = scene("settings/zones-own");
    for refused in ["2450", ""] {
        typed(&mut rt, FTP_FIELD, refused);
        assert_eq!(rt.state.preferences.get(FTP), Some(245));
        assert!(!rt.state.screens.settings.follows_zwift());
        assert!(
            tree(&rt)
                .contains("Enter a whole number from 50 to 1000 W. Zones use 245 W until then.")
        );
    }
    typed(&mut rt, FTP_FIELD, "250");
    assert_eq!(rt.state.preferences.get(FTP), Some(250));
    assert!(!tree(&rt).contains("Enter a whole number from 50"));
}

#[test]
fn with_nothing_learned_the_ftp_is_automatic_and_starts_at_the_default() {
    let rt = scene("settings/zones-waiting");
    let settings = ride_settings(&rt.state.preferences);
    assert!(settings.config.learn_ftp);
    assert_eq!(settings.config.ftp, Ftp::default());
    let shown = tree(&rt);
    assert!(
        shown.contains("FTP, 200 W, until your first Zwift workout"),
        "{shown}"
    );
    assert!(!shown.contains("Type whole"), "{shown}");
}

#[test]
fn the_ftp_zwift_showed_is_saved_shown_and_where_the_next_ride_starts() {
    let mut rt = scene("settings/zones-waiting");
    rt.update(|s, _| save_learned_ftp(s, Ftp::new(208).unwrap_or_default()));
    settle(&mut rt);
    assert_eq!(rt.state.preferences.get(LEARNED_FTP), Some(208));
    assert_eq!(rt.state.preferences.get(FTP), None);
    let settings = ride_settings(&rt.state.preferences);
    assert!(settings.config.learn_ftp);
    assert_eq!(Some(settings.config.ftp), Ftp::new(208));
    let shown = tree(&rt);
    assert!(shown.contains("FTP, 208 W, from Zwift"), "{shown}");
    assert!(
        shown.contains("Threshold, 95 to 105%, 197 to 219 W"),
        "{shown}"
    );
}

#[test]
fn the_rider_s_own_ftp_wins_over_what_zwift_showed_until_the_switch_is_back_on() {
    let mut rt = scene("settings/zones-own");
    typed(&mut rt, FTP_FIELD, "300");
    rt.update(|s, _| save_learned_ftp(s, Ftp::new(210).unwrap_or_default()));
    assert_eq!(
        Some(ride_settings(&rt.state.preferences).config.ftp),
        Ftp::new(300)
    );
    click(&mut rt, "follow-zwift");
    assert_eq!(rt.state.preferences.get(FTP), None);
    let settings = ride_settings(&rt.state.preferences);
    assert!(settings.config.learn_ftp);
    assert_eq!(Some(settings.config.ftp), Ftp::new(210));
    assert!(tree(&rt).contains("FTP, 210 W, from Zwift"));
}

#[test]
fn heart_rate_zones_follow_the_max_heart_rate() {
    let mut rt = scene("settings/zones-waiting");
    assert_eq!(rt.state.preferences.get(MAX_HR), None);
    assert_eq!(
        heart_zones(&rt.state.preferences).map(|zones| zones.floor(HrZone::Z2)),
        Some(111),
        "with none typed the zones stand on the estimate of 185"
    );
    assert!(tree(&rt).contains("an estimate is in use until you enter yours"));
    assert!(
        !tree(&rt).contains("Enter a whole number from 30"),
        "an empty field is waiting, not wrong"
    );
    typed(&mut rt, MAX_HR_FIELD, "190");
    assert_eq!(rt.state.preferences.get(MAX_HR), Some(190));
    let zones = heart_zones(&rt.state.preferences);
    assert_eq!(zones.map(|zones| zones.floor(HrZone::Z2)), Some(114));
    let shown = tree(&rt);
    assert!(shown.contains("Z1 Easy, under 114 bpm"), "{shown}");
    assert!(shown.contains("Z5 All out, 171 and up bpm"), "{shown}");
    typed(&mut rt, MAX_HR_FIELD, "19");
    assert_eq!(rt.state.preferences.get(MAX_HR), Some(190));
    assert!(tree(&rt).contains("Enter a whole number from 30 to 250 bpm."));
}

#[test]
fn the_segments_choose_where_the_heart_zones_come_from() {
    let mut rt = scene("settings/zones");
    for (index, from) in HeartFrom::ALL.into_iter().enumerate().rev() {
        click(&mut rt, &format!("heart-from-{index}"));
        assert_eq!(rt.state.preferences.get(HEART_ZONES_FROM), from);
    }
}

#[test]
fn custom_floors_are_saved_only_once_they_rise() {
    let mut rt = scene("settings/zones-custom");
    assert_eq!(
        rt.state.preferences.get(HEART_ZONES_FROM),
        HeartFrom::Custom
    );
    typed(&mut rt, &floor_field(1), "100");
    assert_eq!(
        rt.state.preferences.get(HEART_FLOORS),
        Some([115, 134, 152, 168]),
        "a floor below the one before is not saved"
    );
    typed(&mut rt, &floor_field(1), "140");
    assert_eq!(
        rt.state.preferences.get(HEART_FLOORS),
        Some([115, 140, 152, 168])
    );
}

#[test]
fn the_rider_s_own_ftp_survives_a_relaunch() {
    let folder = Folder::new("ftp-relaunch");
    let mut rt = launch(folder.storage(), WINDOW);
    click(&mut rt, "follow-zwift");
    typed(&mut rt, FTP_FIELD, "275");
    drop(rt);
    let rt = launch(folder.storage(), WINDOW);
    assert_eq!(rt.state.preferences.get(FTP), Some(275));
    assert!(!rt.state.screens.settings.follows_zwift());
    assert_eq!(rt.state.screens.settings.ftp_text().text, "275");
}
