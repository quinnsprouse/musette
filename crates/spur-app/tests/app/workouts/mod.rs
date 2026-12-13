mod folder;
mod shipped;
mod trainerroad;

use crate::support::{Folder, State, launch};
use rune::Runtime;
use spur::app::Storage;
use spur::app::workouts::Shelves;
use spur::tokens::WINDOW;
use std::fs;

pub const ROOT: &str = "Workouts";
// why: a made-up account number; Zwift names each custom folder with one.
pub const ACCOUNT: &str = "Workouts/1234567";

pub fn workout(name: &str, blocks: &str) -> String {
    format!(
        "<workout_file><name>{name}</name><sportType>bike</sportType><workout>{blocks}</workout></workout_file>"
    )
}

pub fn steady(name: &str) -> String {
    workout(
        name,
        r#"<Warmup Duration="300" PowerLow="0.5" PowerHigh="0.7"/><SteadyState Duration="600" Power="0.9"/>"#,
    )
}

pub fn put(folder: &Folder, path: &str, contents: &str) {
    if let Some(parent) = folder.file(path).parent() {
        assert!(fs::create_dir_all(parent).is_ok(), "{parent:?} can be made");
    }
    folder.write(path, contents);
}

pub fn storage(folder: &Folder) -> Storage {
    folder.storage().with_workouts(folder.file(ROOT))
}

// why: the app as it launches on this storage, settled, so the read `State::new` starts has answered. No test has an overlay, so what would be offered to one is read from the state.
pub fn open(folder: &Folder) -> Runtime<State> {
    launch(storage(folder), WINDOW)
}

pub fn on_offer(rt: &Runtime<State>) -> &Shelves {
    rt.state.workouts.on_offer()
}
