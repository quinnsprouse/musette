mod ride;
mod zones;

use crate::screens::Rows;
use crate::support::{Folder, State, choose, click, command, launch, press, runtime, settle};
use rune::{Key, Runtime};
use spur::app::{self, APPEARANCE, Appearance, Menu, Route, actions};
use spur::tokens::{Contrast, Palette, Scheme, WINDOW};
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

pub const ROWS: Rows = Rows {
    route: Route::Settings,
    arrange: leave,
    modal: None,
    snapshot: |s| format!("{:?}", s.screens.settings.section),
    // why: Quit ends the process, which a headless runtime cannot show.
    quiet: &[("settings/general", "quit")],
};

fn leave(_: &str, rt: &mut Runtime<State>) {
    rt.update(|s, tx| app::show(s, Route::HOME, tx));
    settle(rt);
}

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

#[test]
fn settings_opens_from_the_keyboard_and_the_menu_and_returns_home() {
    let mut rt = runtime(crate::screens::first_scene(Route::HOME), false, WINDOW);
    settle(&mut rt);
    command(&mut rt, ',');
    assert_eq!(rt.state.route, Route::Settings);
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.route, Route::HOME);
    command(&mut rt, ',');
    click(&mut rt, "settings-back");
    assert_eq!(rt.state.route, Route::HOME);
    let settings = actions().find(|action| action.id == "settings");
    assert!(
        settings.is_some_and(|action| action.menu == Menu::App && action.menu.title().is_none()),
        "Settings… sits in the app menu"
    );
}

#[test]
fn appearance_applies_at_once_and_survives_a_relaunch() {
    let folder = Folder::new("appearance");
    let mut rt = launch(folder.storage(), WINDOW);
    command(&mut rt, ',');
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
    command(&mut rt, ',');
    choose(&mut rt, "appearance", &Appearance::ALL, Appearance::Dark);
    assert_eq!(rt.state.preferences.get(APPEARANCE), Appearance::Dark);
    assert_eq!(background(&rt), dark(&rt), "the window turns dark");
    assert!(!folder.file("prefs.json").exists());
    assert!(fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o755)).is_ok());
}

#[test]
fn a_menu_item_runs_its_action_in_a_headless_script() {
    let folder = Folder::new("menu-script");
    folder.write("script.json", r#"[{"t": 0.2, "menu": "Settings…"}]"#);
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
        "Settings did not open"
    );
}
