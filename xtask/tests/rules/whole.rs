use crate::cases::{Tree, app_test, screen, tooling, ui};
use std::collections::BTreeMap;
use xtask::layout::{self, SCREEN_FILES};
use xtask::whole::{Screens, gallery_errors, handler_errors, screen_errors};

pub fn owned<P: AsRef<str>, S: AsRef<str>>(files: &[(P, S)]) -> Vec<(String, String)> {
    files
        .iter()
        .map(|(path, source)| (path.as_ref().to_string(), source.as_ref().to_string()))
        .collect()
}

fn unshown(gallery: &str) -> Vec<String> {
    let controls = owned(&[(
        &ui("controls.rs"),
        "pub fn chip(p: Palette) -> El { row() }\npub fn badge(p: Palette) -> rune::El { row() }\nfn private(p: Palette) -> El { row() }\npub fn width() -> f32 { 0.0 }\npub fn shell(p: Palette) -> El { row() }\npub fn title_band(p: Palette) -> El { row() }\npub fn label(p: Palette) -> El { row() }",
    )]);
    let gallery = owned(&[(&ui("gallery/controls.rs"), gallery)]);
    let found = gallery_errors(&controls, &gallery).unwrap_or_default();
    assert!(found.iter().all(|rejection| rejection.rule.id == "gallery"));
    found.into_iter().map(|rejection| rejection.text).collect()
}

#[test]
fn every_shared_control_is_shown_in_the_gallery() {
    assert_eq!(
        unshown("fn controls(p: Palette) -> El { row() }"),
        ["chip", "badge", "label"]
    );
    assert_eq!(
        unshown(
            "fn controls(p: Palette) -> El { row().children([ui::chip(p), controls::label(p)]) }"
        ),
        ["badge"]
    );
    assert!(
        unshown("use super::super::controls::{badge, chip, label};\nfn controls(p: Palette) -> El { row().children([chip(p), super::badge(p), label(p)]) }")
            .is_empty()
    );
    assert!(
        unshown("use super::super::controls::{badge as tag, chip};\nfn controls(p: Palette) -> El { row().children(vec![chip(p), tag(p), crate::ui::label(p)]) }")
            .is_empty()
    );
    assert_eq!(
        unshown("use super::super::controls::{badge, chip, label};"),
        ["chip", "badge", "label"],
        "importing a control is not showing it"
    );
    assert_eq!(
        unshown(
            "use super::super::controls::{badge, label};\nfn controls(p: Palette) -> El { let chip = row(); col().children([chip, badge(p), label(p)]) }"
        ),
        ["chip"],
        "a local that shares a control's name is not the control"
    );
    assert_eq!(
        unshown(
            "use super::super::controls::{badge, chip};\nfn controls(p: Palette) -> El { col().children([chip(p), badge(p), text(Appearance::label(a))]) }"
        ),
        ["label"],
        "a path through a type is not a path to a control"
    );
}

fn handlers(controls: &str) -> Vec<String> {
    let ui_sources = owned(&[
        (&ui("controls.rs"), controls),
        (
            &ui("gallery/forms.rs"),
            "pub fn sample<S>(pick: impl Fn(&mut S)) -> El { row() }",
        ),
    ]);
    let found = handler_errors(&ui_sources).unwrap_or_default();
    assert!(
        found
            .iter()
            .all(|rejection| rejection.rule.id == "handler-controls")
    );
    found.into_iter().map(|rejection| rejection.text).collect()
}

#[test]
fn every_ui_function_that_takes_a_handler_is_known_to_the_walker() {
    let listed = "pub fn press<S>(run: impl Fn(&mut S) + 'static) -> Press { off() }\npub fn press_tx<S>(run: impl Fn(&mut S, &mut Tx) + 'static) -> Press { off() }\npub fn edit<S>(field: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Edit { off() }\npub fn picker<S, T>(key: &str, pick: impl Fn(&mut S, T) + Clone + 'static) -> El { row() }\npub fn dialog<S>(close: impl Fn(&mut S) + Clone + 'static, layers: &mut Vec<El>) {}\npub fn table_rows<S>(key: impl for<'a> Fn(&'a S, usize) -> Cow<'a, str>, build: impl Fn(&S, usize) -> El) -> El { col() }\nfn wired<S>(run: impl Fn(&mut S)) -> El { row() }";
    assert!(handlers(listed).is_empty(), "{:?}", handlers(listed));
    for (control, name) in [
        (
            "pub fn toggle<S>(flip: impl Fn(&mut S) + 'static) -> El { row() }",
            "toggle",
        ),
        (
            "pub fn slider<S, F: FnMut(&mut S, f32)>(change: F) -> El { row() }",
            "slider",
        ),
        (
            "pub fn stepper<S, F>(step: F) -> El where F: Fn(&'static mut S) { row() }",
            "stepper",
        ),
        (
            "impl Chip { pub fn on_remove<S>(self, remove: Box<dyn FnOnce(&mut S)>) -> El { row() } }",
            "on_remove",
        ),
    ] {
        let found = handlers(&format!("{listed}\n{control}"));
        assert!(
            matches!(found.as_slice(), [text] if text.starts_with(name)),
            "{name}: {found:?}"
        );
    }
    let renamed = listed.replace("fn picker", "fn choice");
    let found = handlers(&renamed);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found.iter().any(|text| text.starts_with("choice")),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|text| text.starts_with("picker is listed")),
        "{found:?}"
    );
}

fn screens(files: &[&str], list: &str, tests: &[&str], main: &str) -> Vec<String> {
    let folders = BTreeMap::from([(
        "clients".to_string(),
        files.iter().map(|file| file.to_string()).collect(),
    )]);
    let found = screen_errors(&Screens {
        folders,
        list: list.into(),
        tests: tests.iter().map(|path| path.to_string()).collect(),
        tests_main: main.into(),
    })
    .unwrap_or_default();
    assert!(found.iter().all(
        |rejection| rejection.rule.id == "screen-shape" && rejection.path == screen("clients")
    ));
    found.into_iter().map(|rejection| rejection.text).collect()
}

#[test]
fn every_screen_has_the_fixed_shape() {
    let mut all = SCREEN_FILES.to_vec();
    all.push("service.rs");
    let list = "screens! {\n    Clients => clients,\n    Workouts => workouts,\n}";
    let main = "mod clients;\nmod workouts;";
    assert!(screens(&all, list, &["clients.rs"], main).is_empty());
    assert!(screens(&all, list, &["clients/mod.rs", "clients/list.rs"], main).is_empty());
    for (index, file) in SCREEN_FILES.iter().enumerate() {
        let lacking: Vec<&str> = all
            .iter()
            .enumerate()
            .filter_map(|(at, file)| (at != index).then_some(*file))
            .collect();
        let found = screens(&lacking, list, &["clients.rs"], main);
        assert!(
            matches!(found.as_slice(), [text] if text.contains(&screen(&format!("clients/{file}")))),
            "{file}: {found:?}"
        );
    }
    let test_file = app_test("clients.rs");
    for (list, tests, main, lacking) in [
        (
            "screens! { Workouts => workouts }",
            &["clients.rs"][..],
            main,
            "screens! list",
        ),
        (
            list,
            &["workouts/mod.rs", "clients/list.rs"][..],
            main,
            test_file.as_str(),
        ),
        (list, &["clients.rs"][..], "mod workouts;", "mod clients;"),
        (
            list,
            &["clients.rs"][..],
            "mod workouts;\nmod clients {}",
            "mod clients;",
        ),
    ] {
        let found = screens(&all, list, tests, main);
        assert!(
            matches!(found.as_slice(), [text] if text.contains(lacking)),
            "{list} {tests:?} {main}: {found:?}"
        );
    }
}

#[test]
fn the_whole_tree_check_reads_the_root_it_is_given() {
    let tree = Tree::new();
    tree.write(
        &ui("controls.rs"),
        "pub fn chip(p: Palette) -> El { row() }",
    )
    .write(&ui("gallery/mod.rs"), "fn page() -> El { row() }")
    .write(&layout::screen_list(), "screens! { Clients => clients }")
    .write(&screen("clients/mod.rs"), "use std::fs;")
    .write(&layout::app_tests_main(), "mod clients;")
    .write(
        &app_test("clients.rs"),
        "#[test] fn opens() { assert!(true); }",
    )
    .write(&tooling("tests/cases.rs"), "#[test] fn nothing() {}");
    let found = xtask::check_tree(tree.root()).unwrap_or_default();
    let mut found: Vec<(&str, String)> = found
        .iter()
        .map(|rejection| (rejection.rule.id, rejection.path.clone()))
        .collect();
    found.sort_unstable();
    found.dedup();
    assert_eq!(
        found,
        [
            ("blocking-io", screen("clients/mod.rs")),
            ("gallery", ui("controls.rs")),
            ("handler-controls", layout::ui()),
            ("screen-shape", screen("clients")),
            ("test-asserts", tooling("tests/cases.rs")),
        ]
    );
}
