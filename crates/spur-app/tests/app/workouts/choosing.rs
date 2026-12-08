use super::{ACCOUNT, ROOT, names, open, put, steady};
use crate::support::{Folder, act, click, press, rect, runtime, settle};
use rune::Key;
use spur::app::Route;
use spur::screens::workouts::{BLOCKS, CHOSEN, TABLE, row_key};
use spur::tokens::WINDOW;

fn scene(name: &str) -> rune::Runtime<crate::support::State> {
    let mut rt = runtime(name, false, WINDOW);
    settle(&mut rt);
    rt
}

#[test]
fn workouts_is_home_and_shows_the_chosen_workout_s_blocks() {
    let rt = scene("workouts/chosen");
    assert_eq!(Route::HOME, Route::Workouts);
    assert_eq!(
        rt.state.screens.workouts.chosen(),
        Some("Custom/threshold-5x4.zwo")
    );
    for key in [TABLE, BLOCKS, "workout-detail", "clear-workout", "block-0"] {
        assert!(rect(&rt, key).is_some(), "no {key}");
    }
    let tree = format!("{:?}", rt.accessibility_json());
    assert!(
        tree.contains("Threshold, 1 of 5"),
        "the blocks name their zone and set"
    );
}

#[test]
fn a_press_chooses_a_workout_and_the_choice_survives_a_relaunch() {
    let folder = Folder::new("workouts-choose");
    put(&folder, &format!("{ACCOUNT}/a.zwo"), &steady("Alpha"));
    put(
        &folder,
        &format!("{ROOT}/Downloaded/b.zwo"),
        &steady("Bravo"),
    );
    let mut rt = open(&folder);
    assert_eq!(names(&rt), ["Alpha", "Bravo"]);
    assert_eq!(rt.state.screens.workouts.chosen(), None);
    click(&mut rt, &row_key(1));
    assert_eq!(rt.state.screens.workouts.chosen(), Some("Downloaded/b.zwo"));
    assert_eq!(
        rt.state.preferences.get(CHOSEN).as_deref(),
        Some("Downloaded/b.zwo")
    );
    assert!(
        !folder
            .read("prefs.json")
            .contains(&folder.path().display().to_string())
    );
    drop(rt);

    let rt = open(&folder);
    assert_eq!(rt.state.screens.workouts.chosen_index(), Some(1));
}

#[test]
fn arrows_move_the_choice_and_escape_or_clear_drop_it() {
    let mut rt = scene("workouts/none-chosen");
    assert_eq!(rt.state.screens.workouts.chosen_index(), None);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.screens.workouts.chosen_index(), Some(0));
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.screens.workouts.chosen_index(), Some(1));
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.screens.workouts.chosen(), None);
    assert_eq!(rt.state.route, Route::Workouts);

    let mut rt = scene("workouts/chosen");
    act(&mut rt, "clear-workout");
    assert_eq!(rt.state.screens.workouts.chosen(), None);
    assert_eq!(rt.state.preferences.get(CHOSEN), None);
}

#[test]
fn an_unreadable_file_can_be_chosen_to_read_why() {
    let rt = scene("workouts/unreadable-file");
    let tree = format!("{:?}", rt.accessibility_json());
    assert!(
        tree.contains("Musette can't use Custom/half-saved.zwo."),
        "{tree}"
    );
    assert!(
        rect(&rt, BLOCKS).is_none(),
        "an unreadable file has no blocks"
    );
}

#[test]
fn the_sidebar_hides_and_comes_back() {
    let mut rt = scene("workouts/chosen");
    assert!(!rt.state.screens.workouts.is_collapsed());
    act(&mut rt, "sidebar-toggle");
    assert!(rt.state.screens.workouts.is_collapsed());
    act(&mut rt, "sidebar-toggle");
    assert!(!rt.state.screens.workouts.is_collapsed());
}
