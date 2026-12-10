use crate::screens::SCREENS;
use crate::support::{State, rect, runtime, settle};
use rune::{Env, Runtime};
use spur::app::Storage;
use spur::tokens::{PLAYGROUND_WINDOW, WINDOW};
use std::collections::{HashMap, HashSet};

fn quiet(scene: &str, key: &str) -> bool {
    let all = SCREENS.iter().flat_map(|rows| rows.quiet);
    all.into_iter().any(|quiet| *quiet == (scene, key))
}

fn is_button(node: &accesskit::Node) -> bool {
    matches!(
        node.role(),
        accesskit::Role::Button | accesskit::Role::DefaultButton
    )
}

pub fn assert_controls_are_named_and_wired(
    rt: &Runtime<State>,
    place: &str,
    owned: impl Fn(&accesskit::Node) -> bool,
) {
    for (_, node) in rt
        .accessibility_tree()
        .nodes
        .iter()
        .filter(|(_, node)| owned(node))
    {
        if node.supports_action(accesskit::Action::Click)
            || node.supports_action(accesskit::Action::SetValue)
            || is_button(node)
        {
            assert!(
                node.label().is_some_and(|name| !name.trim().is_empty()),
                "unnamed control in {place}: {node:?}"
            );
            assert!(
                node.author_id().is_some_and(|key| !key.is_empty()),
                "unkeyed control in {place}: {node:?}"
            );
        }
        if is_button(node) && !node.is_disabled() {
            assert!(
                node.supports_action(accesskit::Action::Click),
                "button with no action in {place}: {:?}",
                node.author_id()
            );
        }
    }
}

#[test]
fn no_scene_leaves_work_pending() {
    for (scene, apply) in spur::spec().scenes {
        let mut state = State::scene();
        apply(&mut state);
        assert!(!state.is_busy(), "{scene} leaves work pending");
    }
}

fn selected_rows(
    nodes: &HashMap<accesskit::NodeId, &accesskit::Node>,
    table: accesskit::NodeId,
) -> Vec<accesskit::NodeId> {
    let mut pending = vec![table];
    let mut selected = Vec::new();
    while let Some(id) = pending.pop() {
        let Some(node) = nodes.get(&id) else {
            continue;
        };
        pending.extend(node.children().iter().copied());
        if node.role() == accesskit::Role::Row && node.is_selected() == Some(true) {
            selected.push(id);
        }
    }
    selected
}

fn story(name: &str) -> Runtime<State> {
    let mut rt =
        spur::app(Storage::memory()).headless_runtime(PLAYGROUND_WINDOW, Env::new(false, 1.0));
    rt.frame(0.0);
    settle(&mut rt);
    rt.open_playground(name, None);
    settle(&mut rt);
    rt
}

// why: no screen shows a table today, so the kit's own table is checked where it is drawn: in a story. A screen that gains one is checked by the same walk.
#[test]
fn a_table_that_holds_a_selected_row_names_it_as_active() {
    let scenes = spur::spec().scenes.iter();
    let scenes = scenes.map(|(scene, _)| (*scene, runtime(scene, false, WINDOW)));
    let stories = spur::story_names().map(|name| (name, story(name)));
    let mut checked: usize = 0;
    for (place, rt) in scenes.chain(stories) {
        let tree = rt.accessibility_tree();
        let nodes: HashMap<_, _> = tree.nodes.iter().map(|(id, node)| (*id, node)).collect();
        for (id, table) in nodes
            .iter()
            .filter(|(_, node)| node.role() == accesskit::Role::Grid)
        {
            let selected = selected_rows(&nodes, *id);
            if selected.is_empty() {
                continue;
            }
            assert!(
                table
                    .active_descendant()
                    .is_some_and(|active| selected.contains(&active)),
                "{place}: {:?} holds a selected row it doesn't name as active",
                table.author_id()
            );
            checked = checked.saturating_add(1);
        }
    }
    assert!(
        checked > 0,
        "no scene or story shows a table with a selected row"
    );
}

#[test]
fn every_control_is_named_and_every_enabled_button_is_wired() {
    for (scene, _) in spur::spec().scenes {
        assert_controls_are_named_and_wired(&runtime(scene, false, WINDOW), scene, |_| true);
    }
}

fn controls_in(scene: &str) -> Vec<String> {
    let rt = runtime(scene, false, WINDOW);
    let mut kinds = HashSet::new();
    let mut controls = Vec::new();
    for (_, node) in rt.accessibility_tree().nodes {
        if node.supports_action(accesskit::Action::Click)
            && !node.is_disabled()
            && node.is_selected() != Some(true)
            && node.toggled() != Some(accesskit::Toggled::True)
            && let Some(key) = node.author_id()
            && kinds.insert(key.trim_end_matches(char::is_numeric).to_string())
        {
            controls.push(key.to_string());
        }
    }
    controls
}

#[test]
fn every_enabled_control_does_something_in_every_scene() {
    for (scene, key) in SCREENS.iter().flat_map(|rows| rows.quiet) {
        assert!(
            controls_in(scene).iter().any(|control| control == key),
            "a screen's `quiet` names {key} in {scene}, which has no such control"
        );
    }
    let mut reached = 0;
    for (scene, _) in spur::spec().scenes {
        for key in controls_in(scene) {
            if quiet(scene, &key) {
                continue;
            }
            let mut rt = runtime(scene, false, WINDOW);
            settle(&mut rt);
            assert!(rect(&rt, &key).is_some(), "{key} is missing in {scene}");
            let before = format!("{:?}{:?}", rt.accessibility_json(), rt.popup_menu());
            assert!(
                rt.accessibility_action(&key, accesskit::Action::Click, None),
                "{key} refused its click in {scene}"
            );
            settle(&mut rt);
            let after = format!("{:?}{:?}", rt.accessibility_json(), rt.popup_menu());
            assert!(before != after, "{key} did nothing in {scene}");
            reached += 1;
        }
    }
    assert!(reached > 0, "the audit reached no controls");
}
