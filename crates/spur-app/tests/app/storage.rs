use crate::support::{Folder, choose, launch};
use spur::app::{APPEARANCE, Appearance, Storage};
use spur::tokens::WINDOW;
use std::path::Path;

#[test]
fn a_folder_holds_the_preferences_and_every_file_a_store_asks_for() {
    let folder = Folder::new("storage");
    let mut rt = launch(folder.storage(), WINDOW);
    assert_eq!(
        rt.state.storage.file("data.json"),
        Some(folder.file("data.json"))
    );
    choose(&mut rt, "appearance", &Appearance::ALL, Appearance::Dark);
    assert!(folder.read("prefs.json").contains("\"dark\""));
}

#[test]
fn memory_storage_touches_no_disk() {
    let mut rt = launch(Storage::memory(), WINDOW);
    choose(&mut rt, "appearance", &Appearance::ALL, Appearance::Dark);
    assert_eq!(rt.state.preferences.get(APPEARANCE), Appearance::Dark);
    assert_eq!(rt.state.storage.file("prefs.json"), None);
    assert!(
        !Path::new("prefs.json").exists(),
        "prefs.json was written beside the tests"
    );
}
