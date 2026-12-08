use super::{Names, Refusal, wiring};
use crate::layout::{self, MANIFEST};
use crate::manifest::dependency_tables;
use crate::whole::bound;
use std::{fs, path::Path};
use syn::File;
use wiring::{listed, parse, shape};

pub(super) struct Wiring {
    pub(super) path: String,
    pub(super) source: String,
    pub(super) file: File,
}

pub(super) fn load(root: &Path, path: String) -> Result<Wiring, Refusal> {
    let source = fs::read_to_string(root.join(&path))
        .map_err(|error| shape(&path, &format!("a readable file ({error})")))?;
    let file = parse(&path, &source)?;
    Ok(Wiring { path, source, file })
}

fn manifest(root: &Path, path: &str) -> Result<toml::Table, Refusal> {
    let text = fs::read_to_string(root.join(path))
        .map_err(|error| shape(path, &format!("a readable manifest ({error})")))?;
    toml::from_str(&text).map_err(|error| shape(path, &format!("a manifest that parses ({error})")))
}

pub(super) fn edition(root: &Path) -> Result<String, Refusal> {
    let app = layout::app_manifest();
    let own = manifest(root, &app)?;
    let workspace = manifest(root, MANIFEST)?;
    let edition = own
        .get("package")
        .and_then(|package| package.get("edition"))
        .and_then(toml::Value::as_str)
        .or_else(|| {
            workspace
                .get("workspace")?
                .get("package")?
                .get("edition")?
                .as_str()
        });
    edition.map(String::from).ok_or_else(|| {
        shape(
            &app,
            "an edition in [package] or the workspace's [workspace.package]",
        )
    })
}

fn crates(root: &Path) -> Result<Vec<String>, Refusal> {
    let manifest = manifest(root, &layout::app_manifest())?;
    let mut names: Vec<String> = ["std", "core", "alloc"].map(String::from).into();
    names.extend(
        manifest
            .get("package")
            .and_then(|package| package.get("name"))
            .and_then(toml::Value::as_str)
            .map(String::from),
    );
    for (_, table) in dependency_tables(&manifest) {
        names.extend(table.keys().cloned());
    }
    Ok(names.iter().map(|name| name.replace('-', "_")).collect())
}

// why: a screen's module is declared in the screens! list and its tests' module in the tests' main file, so it collides only with a name either file already binds, its own test file, or a crate the app uses.
pub(super) fn ensure_free(
    root: &Path,
    names: &Names,
    screens: &Wiring,
    tests: &Wiring,
) -> Result<(), Refusal> {
    let screen = &names.snake;
    let place = format!("{}/{screen}", layout::screens());
    let exists = |path: &str| root.join(path).exists() || root.join(format!("{path}.rs")).exists();
    if listed(&screens.path, &screens.file)?.contains(screen) || exists(&place) {
        return Err(Refusal::Exists(format!(
            "a screen with this name is already listed or already has files in {place}."
        )));
    }
    let test = format!("{}/{screen}", layout::app_tests());
    let checks = [
        (
            bound(&screens.file).contains(screen),
            format!("{} already binds the name {screen}.", screens.path),
        ),
        (
            exists(&test),
            format!("{test}.rs or the folder {test} already exists."),
        ),
        (
            bound(&tests.file).contains(screen),
            format!("{} already binds the name {screen}.", tests.path),
        ),
        (
            crates(root)?.contains(screen),
            format!("it would shadow the {screen} crate the app uses."),
        ),
    ];
    match checks.into_iter().find(|(taken, _)| *taken) {
        Some((_, reason)) => Err(Refusal::Taken(reason)),
        None => Ok(()),
    }
}
