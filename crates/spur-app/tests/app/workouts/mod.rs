mod choosing;
mod folder;
mod following;

use crate::screens::Rows;
use crate::support::{Folder, State, launch, settle};
use rune::Runtime;
use spur::app::{self, Route, Storage};
use spur::screens::workouts::{Kind, Source};
use spur::tokens::WINDOW;
use std::fs;

pub const ROWS: Rows = Rows {
    route: Route::Workouts,
    arrange,
    modal: None,
    snapshot,
    // why: a scene names no folder, so looking again finds the same missing folder; folder.rs retries against a real one.
    quiet: &[("workouts/missing", "retry")],
};

fn arrange(id: &str, rt: &mut Runtime<State>) {
    if id == "workouts" {
        rt.update(|s, tx| app::show(s, Route::Settings, tx));
        settle(rt);
    }
}

fn snapshot(s: &State) -> String {
    let workouts = &s.screens.workouts;
    let source = match workouts.source() {
        Source::Loading => "loading".to_string(),
        Source::Ready(entries) => format!("{} listed", entries.len()),
        Source::Failed(error) => format!("{error:?}"),
    };
    format!("{source} {:?}", workouts.chosen())
}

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

pub fn open(folder: &Folder) -> Runtime<State> {
    launch(storage(folder), WINDOW)
}

pub fn names(rt: &Runtime<State>) -> Vec<String> {
    let entries = rt.state.screens.workouts.entries();
    entries.iter().map(|entry| entry.name.to_string()).collect()
}

pub fn kind_of(rt: &Runtime<State>, name: &str) -> Option<Kind> {
    let entries = rt.state.screens.workouts.entries();
    let entry = entries.iter().find(|entry| &*entry.name == name);
    entry.map(|entry| entry.kind.clone())
}
