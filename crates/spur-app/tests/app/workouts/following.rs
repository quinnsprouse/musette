use super::{ACCOUNT, ROOT, open, put, steady, workout};
use crate::ride::builtin::{archive, home, workout as shipped};
use crate::support::{Folder, launch, runtime, settle};
use spur::app::ride::Finder;
use spur::screens::workouts::{Source, names};
use spur::tokens::WINDOW;
use spur_core::workout::{NumbersOnlyReason, Plan};
use std::sync::Arc;

// why: this list is what the overlay looks in for the workout Zwift's log names, so a rider never has to choose one.
#[test]
fn every_workout_the_folder_holds_can_be_found_by_the_name_zwift_logs() {
    let folder = Folder::new("workouts-names");
    put(
        &folder,
        &format!("{ACCOUNT}/a.zwo"),
        &steady("Sweet Spot Builder"),
    );
    let distance = workout("Ten k", r#"<SteadyState Distance="10000" Power="0.8"/>"#);
    put(&folder, &format!("{ROOT}/Downloaded/b.zwo"), &distance);
    put(
        &folder,
        &format!("{ACCOUNT}/broken.zwo"),
        "<workout_file><name>Half",
    );
    let rt = open(&folder);
    let names = names(rt.state.screens.workouts.entries());
    assert_eq!(names.len(), 2, "a file that can't be read has no workout");
    let found = names.find("  sweet SPOT   builder ");
    assert!(
        matches!(&found, Some(Plan::Timed(workout)) if &**workout.name() == "Sweet Spot Builder"),
        "{found:?}"
    );
    assert_eq!(
        names.find("Ten K"),
        Some(Plan::NumbersOnly {
            name: Arc::from("Ten k"),
            reason: NumbersOnlyReason::DistanceBlock
        })
    );
    assert_eq!(names.find("broken"), None);
    assert_eq!(names.find("Sweet Spot"), None);
}

#[test]
fn with_nothing_chosen_the_pane_says_the_overlay_follows_zwift() {
    let mut rt = runtime("workouts/none-chosen", false, WINDOW);
    settle(&mut rt);
    let tree = format!("{:?}", rt.accessibility_json());
    for words in [
        "Following Zwift",
        "The overlay follows the workout you start in Zwift. Choose one here only to follow a different one.",
    ] {
        assert!(tree.contains(words), "no {words:?} in {tree}");
    }
}

// why: most riders have no workout files of their own, so the workouts Zwift ships must be read whether or not the folder is there.
#[test]
fn a_live_launch_reads_the_workouts_zwift_ships_even_with_no_folder_of_the_riders() {
    let packed = archive(&[("Workouts/Made Up/one.xml", &shipped("Shipped", "77"))]);
    let (folder, places) = home("workouts-shipped", &packed);
    let storage = folder
        .storage()
        .with_workouts(folder.file("no such folder"))
        .with_builtin(places);
    let rt = launch(storage, WINDOW);
    let workouts = &rt.state.screens.workouts;
    assert!(matches!(workouts.source(), Source::Failed(_)));
    let found = workouts.own().find_id("77");
    assert!(
        matches!(&found, Some(Plan::Timed(workout)) if &**workout.name() == "Shipped"),
        "{found:?}"
    );
    assert_eq!(workouts.own().find("shipped"), found);
}
