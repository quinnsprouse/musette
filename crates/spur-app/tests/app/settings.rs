mod login;
mod ride;
mod zones;

use crate::screens::Rows;
use crate::support::{Folder, State, click, command, launch, press, runtime, settle};
use rune::{Key, Runtime};
use spur::app::{MAX_HR, NUDGE, Route, Switch, actions};
use spur::screens::settings::Tab;
use spur::tokens::{Contrast, WINDOW, settings_ink};
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

pub const ROWS: Rows = Rows {
    route: Route::Settings,
    arrange: |_, _| {},
    modal: None,
    snapshot: |s| format!("{:?}", s.screens.settings.tab),
    quiet: &[],
};

fn background(rt: &Runtime<State>) -> Option<rune::Color> {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("settings"))
        .map(|element| element.fill)
}

pub fn show(rt: &mut Runtime<State>, tab: Tab) {
    rt.update(move |s, _| s.screens.settings.tab = tab);
    settle(rt);
}

// why: the window is Settings and nothing else, so no key, row or menu item leads away from it or back to it.
#[test]
fn the_window_opens_on_settings_and_nothing_leaves_it() {
    assert_eq!(Route::HOME, Route::Settings);
    // why: the fresh-copy check gives its scaffold another identity and a second screen. Musette itself still ships only Settings.
    if spur::IDENTIFIER == "dev.musette.desktop" {
        assert_eq!(Route::ALL.into_iter().count(), 1);
    }
    let mut rt = launch(Folder::new("settings-home").storage(), WINDOW);
    assert_eq!(rt.state.route, Route::Settings);
    assert!(rt.find("tab-0").is_some());
    assert_eq!(
        rt.find("settings-back"),
        None,
        "there is nowhere to go back to"
    );
    press(&mut rt, Key::Escape);
    command(&mut rt, ',');
    assert_eq!(rt.state.route, Route::Settings);
    assert!(rt.find("tab-0").is_some());
    assert!(
        actions().all(|action| action.id != "settings"),
        "the window is already Settings, so no menu item opens it"
    );
}

#[test]
fn the_two_tabs_show_the_zones_and_the_overlay() {
    let mut rt = launch(Folder::new("settings-tabs").storage(), WINDOW);
    assert_eq!(rt.state.screens.settings.tab, Tab::Zones);
    assert!(rt.find("follow-zwift").is_some());
    for (index, tab) in Tab::ALL.into_iter().enumerate().rev() {
        click(&mut rt, &format!("tab-{index}"));
        assert_eq!(rt.state.screens.settings.tab, tab);
    }
    click(&mut rt, "tab-1");
    assert!(rt.find("zwift-status").is_some());
    assert_eq!(rt.find("follow-zwift"), None);
}

// why: the board is dark and has no light twin, so the window draws the same whatever the Mac's appearance.
#[test]
fn the_window_is_dark_in_both_appearances() {
    let window = Some(settings_ink(Contrast::Standard).window);
    for dark in [false, true] {
        let mut rt = runtime("settings/zones", dark, WINDOW);
        settle(&mut rt);
        assert_eq!(background(&rt), window, "dark {dark}");
    }
}

// why: a rider who chose a workout or an appearance in an earlier version has those in their preferences file. Nothing reads them now, and they must not cost them the settings saved beside them.
#[test]
fn choices_from_an_earlier_version_are_ignored_and_the_rest_is_kept() {
    let folder = Folder::new("settings-old-choice");
    folder.write(
        "prefs.json",
        r#"{"workout": "Sweet Spot Builder", "appearance": "light", "max_heart_rate": 190}"#,
    );
    let mut rt = launch(folder.storage(), WINDOW);
    assert_eq!(rt.state.preferences.get(MAX_HR), Some(190));
    show(&mut rt, Tab::Overlay);
    click(&mut rt, "nudge");
    assert_eq!(NUDGE.get(&rt.state.preferences), Switch::Off);
    let saved = folder.read("prefs.json");
    assert!(saved.contains("\"nudge_off_target\""), "{saved}");
    assert!(saved.contains("190"), "{saved}");
}

#[test]
fn a_preference_that_cannot_be_saved_still_applies() {
    let folder = Folder::new("read-only-prefs");
    let mut rt = launch(folder.storage(), WINDOW);
    show(&mut rt, Tab::Overlay);
    assert!(fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o555)).is_ok());
    click(&mut rt, "nudge");
    assert_eq!(NUDGE.get(&rt.state.preferences), Switch::Off);
    assert!(!folder.file("prefs.json").exists());
    assert!(fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o755)).is_ok());
}

// why: the real binary, launched with nothing asked of it, shows Settings.
#[test]
fn the_binary_opens_on_settings_in_a_headless_script() {
    let folder = Folder::new("launch-script");
    folder.write("script.json", "[]");
    let output = Command::new(env!("CARGO_BIN_EXE_spur"))
        .arg("--script")
        .arg(folder.file("script.json"))
        .arg("--tree")
        .arg(folder.file("tree.json"))
        .env("RUNE_PREFS_DIR", folder.path())
        .output();
    assert!(
        output.as_ref().is_ok_and(|output| output.status.success()),
        "{output:?}"
    );
    let tree = folder.read("tree.json");
    assert!(
        tree.contains("\"key\": \"follow-zwift\""),
        "Settings is not what opened"
    );
}
