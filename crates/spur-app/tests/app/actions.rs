use crate::screens::{Rows, SCREENS, start};
use crate::support::{State, settle};
use rune::{Key, KeyEvent, Mods, Runtime, Shortcut};
use spur::app::{Action, Route, Scope, actions};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Chord,
    Menu,
}

#[derive(Clone, Copy, Debug)]
enum Cover {
    Modal(fn(&mut Runtime<State>)),
    Showing(Route),
}

// why: the chord as a person types it, read from the accelerator text alone, so the frame's matching is checked against something it didn't compute.
fn typed(shortcut: &str) -> KeyEvent {
    let mut parts: Vec<&str> = shortcut.split('+').collect();
    let key = parts.pop().unwrap_or_default();
    assert_eq!(
        key.chars().count(),
        1,
        "{shortcut}: the test types a one-character key"
    );
    let held = |name: &str| parts.contains(&name);
    KeyEvent {
        key: Key::Command(key.chars().next().unwrap_or_default()),
        mods: Mods {
            cmd: held("cmd"),
            ctrl: held("ctrl"),
            alt: held("alt"),
            shift: held("shift"),
            ..Mods::default()
        },
    }
}

fn owned() -> Vec<(&'static Rows, &'static Action)> {
    let mut all = Vec::new();
    for route in Route::ALL {
        let rows = SCREENS.iter().find(|rows| rows.route == route);
        assert!(
            rows.is_some() || route.actions().is_empty(),
            "{route:?} has actions: list its Rows in SCREENS in tests/app/screens.rs"
        );
        if let Some(rows) = rows {
            all.extend(route.actions().iter().map(|action| (rows, action)));
        }
    }
    all
}

fn ways(action: &Action) -> Vec<Way> {
    let chord = action.shortcut.map(|_| Way::Chord);
    chord.into_iter().chain([Way::Menu]).collect()
}

fn snapshot(rows: &Rows, s: &State) -> String {
    format!("{:?} {}", s.route, (rows.snapshot)(s))
}

fn run(rt: &mut Runtime<State>, action: &'static Action, way: Way) {
    match (way, action.shortcut) {
        (Way::Chord, Some(shortcut)) => rt.key(typed(shortcut)),
        (Way::Chord, None) => {}
        (Way::Menu, _) => rt.update(|s, tx| (action.run)(s, tx)),
    }
    settle(rt);
}

#[test]
fn actions_have_unique_ids_titles_and_chords_that_parse() {
    let (mut ids, mut titles, mut chords) = (HashSet::new(), HashSet::new(), HashSet::new());
    for action in actions() {
        assert!(ids.insert(action.id), "{} is not unique", action.id);
        assert!(
            titles.insert(action.title),
            "{} is not unique",
            action.title
        );
        if let Some(shortcut) = action.shortcut {
            let chord = shortcut.parse::<Shortcut>().map(|chord| chord.to_string());
            assert!(chord.is_ok(), "{}: {shortcut} does not parse", action.id);
            assert!(
                chords.insert(chord.unwrap_or_default()),
                "{shortcut} is taken"
            );
        }
    }
}

#[test]
fn each_chord_and_each_menu_pick_runs_its_action() {
    for (rows, action) in owned() {
        for way in ways(action) {
            let mut rt = start(rows.route);
            (rows.arrange)(action.id, &mut rt);
            let before = snapshot(rows, &rt.state);
            run(&mut rt, action, way);
            assert_ne!(
                snapshot(rows, &rt.state),
                before,
                "{}'s {way:?} did nothing; give it something to do in its screen's `arrange`",
                action.id
            );
        }
    }
}

// why: a modal of any screen covers every action; another screen covers only an action that acts where its screen shows.
fn covers(rows: &Rows, action: &Action) -> Vec<Cover> {
    let modals = SCREENS
        .iter()
        .filter_map(|rows| rows.modal)
        .map(Cover::Modal);
    let showing = action.scope == Scope::Showing;
    let others = Route::ALL
        .into_iter()
        .filter(|route| showing && *route != rows.route)
        .map(Cover::Showing);
    modals.chain(others).collect()
}

fn cover(rt: &mut Runtime<State>, cover: Cover) {
    match cover {
        Cover::Modal(open) => open(rt),
        Cover::Showing(route) => rt.update(move |s, tx| spur::app::show(s, route, tx)),
    }
    settle(rt);
}

// why: each action is first given something to do, as in the test above, then covered, so only the frame's gate can keep it from acting.
#[test]
fn unavailable_actions_do_nothing() {
    for (rows, action) in owned() {
        for over in covers(rows, action) {
            let mut rt = start(rows.route);
            (rows.arrange)(action.id, &mut rt);
            cover(&mut rt, over);
            let before = snapshot(rows, &rt.state);
            for way in ways(action) {
                run(&mut rt, action, way);
            }
            let id = action.id;
            assert_eq!(
                snapshot(rows, &rt.state),
                before,
                "{id} ran behind {over:?}"
            );
        }
    }
}
