use crate::support::{Folder, click, launch, settle};
use spur::app::{NUDGE, Storage, Switch};
use spur::screens::settings::Tab;
use spur::tokens::WINDOW;
use std::path::Path;

fn turn_the_nudge_off(rt: &mut rune::Runtime<crate::support::State>) {
    rt.update(|s, _| s.screens.settings.tab = Tab::Overlay);
    settle(rt);
    click(rt, "nudge");
    assert_eq!(NUDGE.get(&rt.state.preferences), Switch::Off);
}

#[test]
fn a_folder_holds_the_preferences_and_every_file_a_store_asks_for() {
    let folder = Folder::new("storage");
    let mut rt = launch(folder.storage(), WINDOW);
    assert_eq!(
        rt.state.storage.file("data.json"),
        Some(folder.file("data.json"))
    );
    turn_the_nudge_off(&mut rt);
    assert!(folder.read("prefs.json").contains("\"nudge_off_target\""));
}

#[test]
fn memory_storage_touches_no_disk() {
    let mut rt = launch(Storage::memory(), WINDOW);
    turn_the_nudge_off(&mut rt);
    assert_eq!(rt.state.storage.file("prefs.json"), None);
    assert!(
        !Path::new("prefs.json").exists(),
        "prefs.json was written beside the tests"
    );
}
