use super::{ACCOUNT, ROOT, on_offer, open, put, steady, workout};
use crate::support::{Folder, launch, settle};
use spur::app::ride::Finder;
use spur::app::workouts::{MAX_FILE_BYTES, MAX_FILES, reload};
use spur::tokens::WINDOW;
use spur_core::workout::{NumbersOnlyReason, Plan};
use std::fs;
use std::sync::Arc;

fn name_of(plan: Option<Plan>) -> Option<String> {
    match plan? {
        Plan::Timed(workout) => Some(workout.name().to_string()),
        Plan::NumbersOnly { name, .. } => Some(name.to_string()),
        Plan::None => None,
    }
}

// why: these are what the overlay looks in for the workout Zwift's log names, so a rider never has to choose one.
#[test]
fn custom_and_downloaded_workouts_are_found_by_the_name_zwift_logs() {
    let folder = Folder::new("workouts-found");
    put(
        &folder,
        &format!("{ACCOUNT}/b.zwo"),
        &steady("Sweet Spot Builder"),
    );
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
    let found = on_offer(&rt);
    assert_eq!(found.folder().len(), 2);
    let timed = found.find("  sweet SPOT   builder ");
    assert!(
        matches!(&timed, Some(Plan::Timed(workout)) if workout.len() == 2 && workout.total_ms() == 900_000),
        "{timed:?}"
    );
    assert_eq!(
        name_of(found.find("anaerobic shorts")).as_deref(),
        Some("Anaerobic shorts")
    );
    assert_eq!(found.find("Sweet Spot"), None);
    assert_eq!(found.find("Not a Zwift folder"), None);
    assert_eq!(
        found.find_id("1"),
        None,
        "a file of the rider's has no number"
    );
}

#[test]
fn a_file_it_cannot_time_is_found_as_numbers_only_and_one_it_cannot_read_is_not_found() {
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
    let found = on_offer(&rt);
    assert_eq!(
        found.find("Ten K"),
        Some(Plan::NumbersOnly {
            name: Arc::from("Ten k"),
            reason: NumbersOnlyReason::DistanceBlock
        })
    );
    assert_eq!(found.folder().len(), 1);
    for name in ["broken", "Half", "run", "Tempo run", "huge"] {
        assert_eq!(found.find(name), None, "{name}");
    }
}

#[test]
fn a_file_with_no_name_inside_is_found_by_its_own() {
    let folder = Folder::new("workouts-unnamed-file");
    put(&folder, &format!("{ACCOUNT}/hill reps.zwo"), &steady(""));
    let rt = open(&folder);
    assert!(matches!(
        on_offer(&rt).find("Hill Reps"),
        Some(Plan::Timed(_))
    ));
}

#[test]
fn a_nested_variant_resolves_without_matching_the_base_or_another_level() {
    let folder = Folder::new("workouts-nested");
    put(
        &folder,
        &format!("{ACCOUNT}/Rides/TrainerRoad/Today.ZWO"),
        &steady("Ericsson +2"),
    );
    put(
        &folder,
        &format!("{ROOT}/Downloaded/Partner/afternoon.zwo"),
        &steady("Partner A"),
    );
    let rt = open(&folder);
    let found = on_offer(&rt);
    for name in ["Ericsson+2", "ericsson + 2", "Ericsson +2"] {
        assert_eq!(name_of(found.find(name)).as_deref(), Some("Ericsson +2"));
    }
    for name in ["Ericsson", "Ericsson -2", "Ericsson +1", "Ericsson +20"] {
        assert_eq!(found.find(name), None);
    }
    assert!(matches!(found.find("Partner A"), Some(Plan::Timed(_))));
}

#[test]
fn linked_workout_files_and_folders_are_not_followed_outside_zwift() {
    let folder = Folder::new("workouts-links");
    put(&folder, &format!("{ACCOUNT}/own.zwo"), &steady("Own"));
    put(&folder, "elsewhere/a.zwo", &steady("Outside"));
    let link = std::os::unix::fs::symlink;
    assert!(
        link(
            folder.file("elsewhere"),
            folder.file(&format!("{ACCOUNT}/linked"))
        )
        .is_ok()
    );
    assert!(
        link(
            folder.file("elsewhere/a.zwo"),
            folder.file(&format!("{ACCOUNT}/linked.zwo"))
        )
        .is_ok()
    );
    let rt = open(&folder);
    let found = on_offer(&rt);
    assert_eq!(found.folder().len(), 1);
    assert_eq!(found.find("Outside"), None);
}

#[test]
fn of_two_files_with_one_name_the_riders_own_is_found_over_a_downloaded_one() {
    let folder = Folder::new("workouts-twice");
    let short = workout("Twice", r#"<SteadyState Duration="60" Power="0.9"/>"#);
    put(&folder, &format!("{ROOT}/Downloaded/a.zwo"), &short);
    put(&folder, &format!("{ACCOUNT}/z.zwo"), &steady("Twice"));
    let rt = open(&folder);
    let found = on_offer(&rt).find("twice");
    assert!(
        matches!(&found, Some(Plan::Timed(workout)) if workout.len() == 2),
        "{found:?}"
    );
}

#[test]
fn the_read_stops_at_its_limit() {
    let folder = Folder::new("workouts-limit");
    for index in 0..=MAX_FILES {
        let text = steady(&format!("Workout {index}"));
        put(&folder, &format!("{ACCOUNT}/{index:04}.zwo"), &text);
    }
    let rt = open(&folder);
    assert_eq!(on_offer(&rt).folder().len(), MAX_FILES);
}

// why: most riders have no workout files of their own. A folder that is empty or not there is no failure and shows nothing; a workout that lands in it is found by the next read, which the overlay asks for when Zwift launches or starts a workout nothing has.
#[test]
fn an_empty_or_missing_folder_offers_nothing_and_a_later_read_finds_what_was_added() {
    let empty = Folder::new("workouts-empty");
    assert!(fs::create_dir_all(empty.file(ACCOUNT)).is_ok());
    assert!(on_offer(&open(&empty)).folder().is_empty());

    let folder = Folder::new("workouts-missing");
    let mut rt = open(&folder);
    assert!(on_offer(&rt).folder().is_empty());
    assert_eq!(on_offer(&rt).find("Found later"), None);
    put(&folder, &format!("{ACCOUNT}/a.zwo"), &steady("Found later"));
    rt.update(|s, _| reload(&mut s.workouts));
    assert!(rt.state.is_busy(), "the read runs on a worker");
    settle(&mut rt);
    assert!(matches!(
        on_offer(&rt).find("Found later"),
        Some(Plan::Timed(_))
    ));
}

#[test]
fn without_zwift_s_folder_named_nothing_is_read() {
    let folder = Folder::new("workouts-unnamed");
    put(&folder, &format!("{ACCOUNT}/a.zwo"), &steady("Never read"));
    let mut rt = launch(folder.storage(), WINDOW);
    assert_eq!(on_offer(&rt).find("Never read"), None);
    rt.update(|s, _| reload(&mut s.workouts));
    assert!(
        !rt.state.is_busy(),
        "a read with nothing named never starts"
    );
}
