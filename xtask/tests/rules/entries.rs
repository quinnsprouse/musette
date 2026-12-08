use crate::cases::{Tree, app, ids, member, screen, tooling, ui};
use std::collections::BTreeSet;
use xtask::layout::{self, APP, APP_JSON, CORE, MANIFEST, MISE, PLATFORM, TOOLCHAIN};

const LINTS: &str = "[lints]\nworkspace = true\n";
const FULL: &str = "7ead7d63fcf6f9dd9669385a8b90e2ae80015d7b";
const BODY: &str = "{ let total = items.iter().map(|item| item.price * item.count).sum::<u32>(); if total > LIMIT { return Err(Error::TooMany(total)); } Ok(total) }";

fn versions(tree: &Tree, workspace: &str) {
    tree.write(MANIFEST, workspace)
        .write(APP_JSON, "{\"version\": \"0.2.0\"}")
        .write(TOOLCHAIN, "[toolchain]\nchannel = \"1.98.0\"")
        .write(MISE, "[tools]\nrust = \"1.99.1\"")
        .write(&member(APP, MANIFEST), LINTS)
        .write(&tooling(MANIFEST), LINTS);
}

fn tripped() -> Tree {
    let tree = Tree::new();
    versions(
        &tree,
        &format!(
            "[workspace.package]\nversion = \"0.1.0\"\n[workspace.dependencies]\nlibc = \"0.2\"\nhelper = {{ path = \"helper\", version = \"=1.0.0\" }}\nrune = {{ git = \"https://example.com/rune\", rev = \"main\" }}\nrune-kit = {{ git = \"https://example.com/rune\", rev = \"{FULL}\" }}\n"
        ),
    );
    tree.write(
        &member(APP, MANIFEST),
        &format!("[dependencies]\nserde = \"=1.0.228\"\n{LINTS}"),
    )
    .write(
        &member(CORE, MANIFEST),
        &format!("[dependencies]\nlibc.workspace = true\n{LINTS}"),
    )
    .write(
        &member(PLATFORM, MANIFEST),
        &format!("[dependencies]\nspur = {{ path = \"../{APP}\" }}"),
    )
    .write(&member("spur-extra", MANIFEST), LINTS)
    .write(&app("lib.rs"), "#![forbid(unsafe_code)]\nmod a;")
    .write(&app("bin/tool.rs"), "fn main() {}")
    .write(&app("a.rs"), &format!("fn total() -> u32 {BODY}"))
    .write(&app("b.rs"), &format!("fn sum() -> u32 {BODY}"))
    .write(
        &ui("controls.rs"),
        "pub fn chip(p: Palette) -> El { row() }\npub fn toggle<S>(flip: impl Fn(&mut S)) -> Press { off() }",
    )
    .write(&ui("gallery/mod.rs"), "fn page() -> El { row() }")
    .write(&layout::screen_list(), "screens! { Workouts => workouts }")
    .write(&screen("clients/mod.rs"), "pub struct State;")
    .write(&layout::app_tests_main(), "#![forbid(unsafe_code)]\nmod workouts;");
    tree
}

fn family(rules: &[&xtask::Rule]) -> BTreeSet<&'static str> {
    rules.iter().map(|rule| rule.id).collect()
}

#[test]
fn every_whole_tree_and_manifest_rule_fires_through_its_entry_point() {
    let tree = tripped();
    let without_table = Tree::new();
    versions(&without_table, "[workspace.package]\nversion = \"0.2.0\"\n");
    let mut manifests: BTreeSet<&str> = BTreeSet::new();
    for root in [tree.root(), without_table.root()] {
        let found = xtask::manifest::check(root);
        assert!(found.is_ok(), "{root:?}: {:?}", found.err());
        manifests.extend(ids(&found.unwrap_or_default()));
    }
    assert_eq!(manifests, family(xtask::manifest::FAMILY.rules));
    let found = xtask::check_tree(tree.root());
    assert!(found.is_ok(), "{:?}", found.err());
    let whole = family(xtask::whole::FAMILY.rules);
    let tripped: BTreeSet<&str> = ids(&found.unwrap_or_default())
        .into_iter()
        .filter(|id| whole.contains(id))
        .collect();
    assert_eq!(tripped, whole);
}
