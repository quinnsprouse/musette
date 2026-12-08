use crate::support::{Folder, State, launch, runtime, settle, type_into};
use rune::Runtime;
use spur::app::{FTP, HEART_FLOORS, HEART_ZONES_FROM, HeartFrom, MAX_HR, heart_zones};
use spur::screens::settings::{FTP_FIELD, MAX_HR_FIELD, floor_field};
use spur::tokens::WINDOW;
use spur_core::zone::{HrZone, PowerZone};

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

#[test]
fn a_typed_ftp_is_saved_and_moves_every_power_zone() {
    let mut rt = scene("settings/power");
    assert!(tree(&rt).contains("Threshold, 95 to 105%, 232 to 258 W"));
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

#[test]
fn an_ftp_out_of_range_is_kept_unsaved_with_a_message() {
    let mut rt = scene("settings/power");
    typed(&mut rt, FTP_FIELD, "2450");
    assert_eq!(rt.state.preferences.get(FTP), Some(245));
    assert!(tree(&rt).contains("Type whole watts from 50 to 1000."));
    typed(&mut rt, FTP_FIELD, "250");
    assert_eq!(rt.state.preferences.get(FTP), Some(250));
    assert!(!tree(&rt).contains("Type whole watts"));
}

#[test]
fn heart_rate_zones_follow_the_max_heart_rate() {
    let mut rt = scene("settings/heart-rate-empty");
    assert_eq!(heart_zones(&rt.state.preferences), None);
    typed(&mut rt, MAX_HR_FIELD, "190");
    assert_eq!(rt.state.preferences.get(MAX_HR), Some(190));
    let zones = heart_zones(&rt.state.preferences);
    assert_eq!(zones.map(|zones| zones.floor(HrZone::Z2)), Some(114));
    assert!(
        tree(&rt).contains("Z5 All out, 171 bpm and up"),
        "{}",
        tree(&rt)
    );
}

#[test]
fn custom_floors_are_saved_only_once_they_rise() {
    let mut rt = scene("settings/heart-rate-custom");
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
fn typed_numbers_survive_a_relaunch() {
    let folder = Folder::new("ftp-relaunch");
    let mut rt = launch(folder.storage(), WINDOW);
    crate::support::command(&mut rt, ',');
    rt.update(|s, _| s.screens.settings.section = spur::screens::settings::Section::Power);
    settle(&mut rt);
    typed(&mut rt, FTP_FIELD, "275");
    drop(rt);
    let rt = launch(folder.storage(), WINDOW);
    assert_eq!(rt.state.preferences.get(FTP), Some(275));
    assert_eq!(rt.state.screens.settings.ftp_text().text, "275");
}
