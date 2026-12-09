use crate::cases::{is_word_char, repository, strings};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

// why: Rune keeps `Latest` and its other platform-free types in rune-core, which rune re-exports.
const CRATES: [&str; 3] = ["rune", "rune-core", "rune-kit"];

fn sources(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

// why: the pinned Rune is wherever Cargo checked out the locked revision, which `cargo metadata` reports, as scripts/lib.mjs's runeSource finds it.
fn pinned_crates() -> Vec<PathBuf> {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--locked", "--format-version", "1"])
        .current_dir(repository())
        .output();
    assert!(
        output.as_ref().is_ok_and(|output| output.status.success()),
        "cargo metadata runs: {output:?}"
    );
    let stdout = output.map(|output| output.stdout).unwrap_or_default();
    let metadata: serde_json::Value = serde_json::from_slice(&stdout).unwrap_or_default();
    let packages = metadata
        .get("packages")
        .and_then(serde_json::Value::as_array);
    let field = |package: &serde_json::Value, key: &str| {
        package
            .get(key)
            .and_then(serde_json::Value::as_str)
            .map(String::from)
    };
    let mut folders = Vec::new();
    for package in packages.into_iter().flatten() {
        let named = field(package, "name").is_some_and(|name| CRATES.contains(&name.as_str()));
        let manifest = field(package, "manifest_path").filter(|_| named);
        folders.extend(
            manifest
                .as_deref()
                .map(Path::new)
                .and_then(Path::parent)
                .map(Path::to_path_buf),
        );
    }
    assert!(!folders.is_empty(), "the pinned Rune is found");
    folders
}

fn patched(manifest: &Path) -> BTreeSet<String> {
    let text = fs::read_to_string(manifest).unwrap_or_default();
    let manifest: toml::Table = toml::from_str(&text).unwrap_or_default();
    let registry = manifest
        .get("patch")
        .and_then(|patch| patch.get("crates-io"))
        .and_then(toml::Value::as_table);
    registry
        .into_iter()
        .flat_map(|crates| crates.keys().cloned())
        .collect()
}

// why: Cargo applies a patch only from the workspace that builds, so a crate Rune patches and this workspace doesn't is built as published, which is a Rune nobody tested.
#[test]
fn the_workspace_repeats_runes_patch_table() {
    let rune = pinned_crates()
        .iter()
        .filter_map(|folder| folder.ancestors().nth(2))
        .map(|root| patched(&root.join("Cargo.toml")))
        .next()
        .unwrap_or_default();
    assert!(!rune.is_empty(), "Rune's own manifest patches crates");
    // why: Cargo warns on every build about a patch for a crate the lockfile has none of, so a crate only Rune's other platforms build is left out.
    let lock = fs::read_to_string(repository().join("Cargo.lock")).unwrap_or_default();
    let rune: BTreeSet<String> = rune
        .into_iter()
        .filter(|name| lock.contains(&format!("name = \"{name}\"\n")))
        .collect();
    assert_eq!(
        patched(&repository().join("Cargo.toml")),
        rune,
        "copy each line of Rune's [patch.crates-io] into Cargo.toml as a git patch at Rune's revision, and drop the ones Rune dropped"
    );
}

fn pinned_words() -> BTreeSet<String> {
    let mut files = Vec::new();
    for folder in pinned_crates() {
        sources(&folder.join("src"), &mut files);
    }
    assert!(!files.is_empty(), "the pinned Rune's sources are found");
    files
        .iter()
        .filter_map(|file| fs::read_to_string(file).ok())
        .flat_map(|source| {
            source
                .split(|c: char| !is_word_char(c))
                .filter(|word| !word.is_empty())
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn every_rune_name_the_linter_keys_on_is_in_the_pinned_rune() {
    let words = pinned_words();
    for name in strings("xtask/src/api/rune.rs") {
        let found = match name.strip_suffix('_') {
            Some(_) => words
                .iter()
                .any(|word| word.starts_with(&name) && *word != name),
            None => words.contains(&name),
        };
        assert!(found, "the pinned Rune has no {name}");
    }
}
