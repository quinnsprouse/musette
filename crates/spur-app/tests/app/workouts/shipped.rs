use super::{ACCOUNT, on_offer, put, steady};
use crate::ride::builtin::{archive, home, workout as shipped};
use crate::support::launch;
use spur::app::ride::Finder;
use spur::tokens::WINDOW;
use spur_core::workout::Plan;

#[test]
fn a_named_lookup_reuses_zwifts_catalog_until_an_archive_or_patch_changes() {
    use crate::support::settle;
    use spur::app::workouts::find_workout;
    use std::fs;
    let first = archive(&[("Workouts/a.xml", &shipped("First", "71"))]);
    let (folder, places) = home("cached-shipped", &first);
    let mut rt = launch(folder.storage().with_builtin(places.clone()), WINDOW);
    let initial = std::ptr::from_ref(on_offer(&rt).own());
    find_workout(&mut rt.state.workouts, Some("Some missing workout".into()));
    settle(&mut rt);
    assert_eq!(initial, std::ptr::from_ref(on_offer(&rt).own()));
    let patch = places.patched.join("added");
    assert!(fs::write(&patch, shipped("Downloaded", "72")).is_ok());
    find_workout(&mut rt.state.workouts, Some("Downloaded".into()));
    settle(&mut rt);
    assert!(on_offer(&rt).find_id("72").is_some());
    assert!(on_offer(&rt).find_id("71").is_some());
    assert!(fs::remove_file(patch).is_ok());
    find_workout(&mut rt.state.workouts, Some("Downloaded".into()));
    settle(&mut rt);
    assert!(on_offer(&rt).find_id("72").is_none());
    let next = archive(&[("Workouts/b.xml", &shipped("Second", "73"))]);
    assert!(fs::write(&places.archive, next).is_ok());
    find_workout(&mut rt.state.workouts, Some("Second".into()));
    settle(&mut rt);
    assert!(on_offer(&rt).find_id("73").is_some());
    assert!(on_offer(&rt).find_id("71").is_none());
}

// why: most riders have no workout files of their own, so the workouts Zwift ships must be read whether or not the folder is there.
#[test]
fn the_workouts_zwift_ships_are_read_even_with_no_folder_of_the_riders() {
    let packed = archive(&[("Workouts/Made Up/one.xml", &shipped("Shipped", "77"))]);
    let (folder, places) = home("workouts-shipped", &packed);
    let storage = folder
        .storage()
        .with_workouts(folder.file("no such folder"))
        .with_builtin(places);
    let rt = launch(storage, WINDOW);
    let found = on_offer(&rt);
    assert!(found.folder().is_empty());
    let by_number = found.find_id("77");
    assert!(
        matches!(&by_number, Some(Plan::Timed(workout)) if &**workout.name() == "Shipped"),
        "{by_number:?}"
    );
    assert_eq!(found.find("shipped"), by_number);
    assert_eq!(found.own().len(), 1);
}

// why: one read brings both, and by name the rider's own file is asked before Zwift's; only Zwift's answers to a number.
#[test]
fn a_riders_file_is_found_by_name_before_one_zwift_ships_and_zwift_s_by_its_number() {
    let packed = archive(&[("Workouts/Made Up/one.xml", &shipped("Shared name", "77"))]);
    let (folder, places) = home("workouts-both", &packed);
    put(
        &folder,
        &format!("{ACCOUNT}/mine.zwo"),
        &steady("Shared name"),
    );
    let storage = super::storage(&folder).with_builtin(places);
    let rt = launch(storage, WINDOW);
    let found = on_offer(&rt);
    let by_name = found.find("shared NAME");
    assert!(
        matches!(&by_name, Some(Plan::Timed(workout)) if workout.total_ms() == 900_000),
        "the rider's own, 15 minutes long: {by_name:?}"
    );
    let by_number = found.find_id("77");
    assert!(by_number.is_some() && by_number != by_name, "{by_number:?}");
}
