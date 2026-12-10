mod ride;
mod zones;

use crate::screens::Rows;
use crate::support::{Folder, State, choose, click, command, launch, press};
use rune::{Key, Runtime};
use spur::app::{APPEARANCE, Appearance, Route, actions};
use spur::screens::settings::Section;
use spur::tokens::{Contrast, Palette, Scheme, WINDOW};
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

pub const ROWS: Rows = Rows {
    route: Route::Settings,
    arrange: |_, _| {},
    modal: None,
    snapshot: |s| format!("{:?}", s.screens.settings.section),
    // why: Quit ends the process, which a headless runtime cannot show. The scene of the update row shows General too.
    quiet: &[("settings/general", "quit"), ("app/update-row", "quit")],
};

fn background(rt: &Runtime<State>) -> Option<rune::Color> {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("shell"))
        .map(|element| element.fill)
}

fn dark(rt: &Runtime<State>) -> Option<rune::Color> {
    let contrast = Contrast::from_increased(rt.state.increase_contrast);
    Some(Palette::new(Scheme::Dark, contrast).background)
}

// why: the window is Settings and nothing else, so no key, row or menu item leads away from it or back to it.
#[test]
fn the_window_opens_on_settings_and_nothing_leaves_it() {
    assert_eq!(Route::HOME, Route::Settings);
    assert_eq!(Route::ALL.into_iter().count(), 1);
    let mut rt = launch(Folder::new("settings-home").storage(), WINDOW);
    assert_eq!(rt.state.route, Route::Settings);
    assert!(rt.find("appearance").is_some());
    assert_eq!(
        rt.find("settings-back"),
        None,
        "there is nowhere to go back to"
    );
    press(&mut rt, Key::Escape);
    command(&mut rt, ',');
    assert_eq!(rt.state.route, Route::Settings);
    assert!(rt.find("appearance").is_some());
    assert!(
        actions().all(|action| action.id != "settings"),
        "the window is already Settings, so no menu item opens it"
    );
}

#[test]
fn the_sidebar_s_rows_move_between_the_sections() {
    let mut rt = launch(Folder::new("settings-sections").storage(), WINDOW);
    assert_eq!(rt.state.screens.settings.section, Section::General);
    for (index, section) in Section::ALL.into_iter().enumerate().skip(1) {
        click(&mut rt, &format!("section-{index}"));
        assert_eq!(rt.state.screens.settings.section, section);
    }
}

// why: a rider who chose a workout by hand in an earlier version has that choice in their preferences file. Nothing reads it now, and it must not cost them the settings saved beside it.
#[test]
fn a_workout_chosen_in_an_earlier_version_is_ignored_and_the_rest_is_kept() {
    let folder = Folder::new("settings-old-choice");
    folder.write(
        "prefs.json",
        r#"{"workout": "Sweet Spot Builder", "appearance": "dark"}"#,
    );
    let mut rt = launch(folder.storage(), WINDOW);
    assert_eq!(rt.state.preferences.get(APPEARANCE), Appearance::Dark);
    choose(&mut rt, "appearance", &Appearance::ALL, Appearance::Light);
    assert_eq!(rt.state.preferences.get(APPEARANCE), Appearance::Light);
    assert!(folder.read("prefs.json").contains("\"light\""));
}

#[test]
fn appearance_applies_at_once_and_survives_a_relaunch() {
    let folder = Folder::new("appearance");
    let mut rt = launch(folder.storage(), WINDOW);
    choose(&mut rt, "appearance", &Appearance::ALL, Appearance::Dark);
    assert_eq!(rt.state.preferences.get(APPEARANCE), Appearance::Dark);
    assert_eq!(background(&rt), dark(&rt));
    assert!(folder.read("prefs.json").contains("\"dark\""));
    drop(rt);

    let rt = launch(folder.storage(), WINDOW);
    assert_eq!(rt.state.preferences.get(APPEARANCE), Appearance::Dark);
    assert_eq!(background(&rt), dark(&rt));
}

#[test]
fn a_preference_that_cannot_be_saved_still_applies() {
    let folder = Folder::new("read-only-prefs");
    let mut rt = launch(folder.storage(), WINDOW);
    assert!(fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o555)).is_ok());
    choose(&mut rt, "appearance", &Appearance::ALL, Appearance::Dark);
    assert_eq!(rt.state.preferences.get(APPEARANCE), Appearance::Dark);
    assert_eq!(background(&rt), dark(&rt), "the window turns dark");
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
        tree.contains("\"key\": \"appearance\""),
        "Settings is not what opened"
    );
}
