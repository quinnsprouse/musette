use super::{ACCOUNT, ROOT, kind_of, names, open, put, steady, workout};
use crate::support::{Folder, act, rect};
use spur::screens::workouts::{FolderError, Kind, MAX_FILE_BYTES, MAX_FILES, Source};
use spur_core::workout::NumbersOnlyReason;
use std::fs;

#[test]
fn custom_and_downloaded_workouts_are_listed_by_name() {
    let folder = Folder::new("workouts-listed");
    put(&folder, &format!("{ACCOUNT}/b.zwo"), &steady("Sweet spot"));
    put(
        &folder,
        &format!("{ROOT}/Downloaded/a.zwo"),
        &steady("Anaerobic shorts"),
    );
    put(&folder, &format!("{ACCOUNT}/notes.txt"), "not a workout");
    put(
        &folder,
        &format!("{ROOT}/Other/c.zwo"),
        &steady("Not a Zwift folder"),
    );
    let rt = open(&folder);
    assert_eq!(names(&rt), ["Anaerobic shorts", "Sweet spot"]);
    let timed = kind_of(&rt, "Sweet spot");
    assert!(
        matches!(&timed, Some(Kind::Timed(workout)) if workout.len() == 2 && workout.total_ms() == 900_000),
        "{timed:?}"
    );
    assert!(rect(&rt, "workouts-table").is_some());
}

#[test]
fn files_it_cannot_follow_are_listed_with_their_reason() {
    let folder = Folder::new("workouts-awkward");
    let distance = workout("Ten k", r#"<SteadyState Distance="10000" Power="0.8"/>"#);
    put(&folder, &format!("{ACCOUNT}/distance.zwo"), &distance);
    put(
        &folder,
        &format!("{ACCOUNT}/broken.zwo"),
        "<workout_file><name>Half",
    );
    let run = "<workout_file><name>Tempo run</name><sportType>run</sportType></workout_file>";
    put(&folder, &format!("{ACCOUNT}/run.zwo"), run);
    put(
        &folder,
        &format!("{ACCOUNT}/huge.zwo"),
        &" ".repeat(MAX_FILE_BYTES.saturating_add(1)),
    );
    let rt = open(&folder);
    assert_eq!(names(&rt), ["broken", "huge", "run", "Ten k"]);
    assert_eq!(
        kind_of(&rt, "Ten k"),
        Some(Kind::NumbersOnly(NumbersOnlyReason::DistanceBlock))
    );
    for (name, reason) in [
        ("broken", "This isn't a Zwift workout file."),
        ("run", "It's a running workout."),
        ("huge", "The file is too big to be a workout."),
    ] {
        assert_eq!(
            kind_of(&rt, name),
            Some(Kind::Unreadable(reason.into())),
            "{name}"
        );
    }
}

#[test]
fn the_list_stops_at_its_limit() {
    let folder = Folder::new("workouts-limit");
    let text = steady("Same");
    for index in 0..=MAX_FILES {
        put(&folder, &format!("{ACCOUNT}/{index:04}.zwo"), &text);
    }
    let rt = open(&folder);
    assert_eq!(rt.state.screens.workouts.entries().len(), MAX_FILES);
}

#[test]
fn an_empty_folder_says_how_to_add_a_workout() {
    let folder = Folder::new("workouts-empty");
    assert!(fs::create_dir_all(folder.file(ACCOUNT)).is_ok());
    let rt = open(&folder);
    assert!(
        matches!(rt.state.screens.workouts.source(), Source::Ready(entries) if entries.is_empty())
    );
    let tree = format!("{:?}", rt.accessibility_json());
    assert!(
        tree.contains("copy a workout to a custom workout once"),
        "{tree}"
    );
}

#[test]
fn a_missing_folder_says_so_and_try_again_finds_it_later() {
    let folder = Folder::new("workouts-missing");
    let mut rt = open(&folder);
    assert_eq!(
        rt.state.screens.workouts.source(),
        &Source::Failed(FolderError::Missing)
    );
    put(&folder, &format!("{ACCOUNT}/a.zwo"), &steady("Found later"));
    act(&mut rt, "retry");
    assert_eq!(names(&rt), ["Found later"]);
}

#[test]
fn without_zwift_s_folder_named_nothing_is_read() {
    let folder = Folder::new("workouts-unnamed");
    put(&folder, &format!("{ACCOUNT}/a.zwo"), &steady("Never read"));
    let rt = crate::support::launch(folder.storage(), spur::tokens::WINDOW);
    assert_eq!(
        rt.state.screens.workouts.source(),
        &Source::Failed(FolderError::Missing)
    );
}
