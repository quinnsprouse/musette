use crate::support::{runtime, settle};
use spur::app::actions;
use spur::tokens::WINDOW;
use std::{collections::BTreeSet, fs, path::Path};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .unwrap_or(Path::new("."))
}

fn read(name: &str) -> String {
    let read = fs::read_to_string(root().join(name));
    assert!(read.is_ok(), "{name} can be read: {read:?}");
    read.unwrap_or_default()
}

fn block(source: &str) -> String {
    let lines = source.lines();
    let inside = lines.skip_while(|line| !line.starts_with("enum ProbeKeys {"));
    inside
        .take_while(|line| *line != "}")
        .collect::<Vec<_>>()
        .join("\n")
}

// why: a `//` inside a string is text, so a line's comment starts only at a `//` between strings.
fn literals(code: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in code.lines() {
        for (index, part) in line.split('"').enumerate() {
            if !index.is_multiple_of(2) {
                found.push(part.to_string());
            } else if part.contains("//") {
                break;
            }
        }
    }
    found
}

const SCENE_LINE: &str = "static let scene = ";

fn scene(probe: &str) -> String {
    let line = probe
        .lines()
        .find_map(|line| line.trim().strip_prefix(SCENE_LINE));
    literals(line.unwrap_or_default())
        .into_iter()
        .next()
        .unwrap_or_default()
}

fn is_scene(name: &str) -> bool {
    spur::spec().scenes.iter().any(|(scene, _)| *scene == name)
}

// why: the scene ProbeKeys names, and every other literal in it: the keys and menu titles the probe depends on.
pub fn probe_keys() -> (String, Vec<String>) {
    let probe = block(&read("scripts/native-probe.swift"));
    let scene = scene(&probe);
    let wanted = literals(&probe)
        .into_iter()
        .filter(|key| *key != scene)
        .collect();
    (scene, wanted)
}

#[test]
fn the_measured_scene_is_a_scene() {
    let config: Result<serde_json::Value, _> = serde_json::from_str(&read("performance.json"));
    assert!(config.is_ok(), "performance.json parses: {config:?}");
    let scene = config.ok().and_then(|config| {
        let scene = config.get("scene")?.as_str()?;
        Some(scene.to_string())
    });
    let scene = scene.unwrap_or_default();
    assert!(
        is_scene(&scene),
        "performance.json's scene is {scene:?}, which is not a scene"
    );
}

#[test]
fn the_native_probe_names_keys_and_menus_the_app_has() {
    let (scene, wanted) = probe_keys();
    assert!(
        is_scene(&scene),
        "ProbeKeys.scene names {scene:?}, which is not a scene"
    );
    assert!(!wanted.is_empty(), "ProbeKeys holds the probe's keys");
    let mut rt = runtime(&scene, false, WINDOW);
    settle(&mut rt);
    let keys: BTreeSet<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    let menus: BTreeSet<&str> = actions()
        .flat_map(|action| [action.title, action.menu.title().unwrap_or_default()])
        .collect();
    for key in &wanted {
        let prefix = key.ends_with('-') && keys.iter().any(|known| known.starts_with(key.as_str()));
        assert!(
            keys.contains(key) || prefix || menus.contains(key.as_str()),
            "ProbeKeys in scripts/native-probe.swift names {key:?}, which is neither a key in {scene} nor a menu title"
        );
    }
}
