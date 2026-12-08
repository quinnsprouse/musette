use crate::cases::{Tree, app, app_test, core_test, ids, member, platform, tooling};
use xtask::layout::{self, APP, CORE, Member, PLATFORM};
use xtask::manifest::{
    crate_errors, declared_roots, role_errors, unsafe_errors, version_errors, workspace_errors,
};

const LINTS: &str = "[lints]\nworkspace = true\n";

fn crate_ids(name: &str, manifest: &str) -> Vec<&'static str> {
    let result = crate_errors(&Member::named(name), &format!("{manifest}\n{LINTS}"));
    assert!(result.is_ok(), "invalid manifest fixture: {result:?}");
    ids(&result.unwrap_or_default())
}

fn workspace_ids(manifest: &str) -> Vec<&'static str> {
    let result = workspace_errors(manifest);
    assert!(result.is_ok(), "invalid manifest fixture: {result:?}");
    ids(&result.unwrap_or_default())
}

#[test]
fn the_core_cannot_gain_dependencies_through_any_section() {
    for manifest in [
        "[dependencies]\nlibc.workspace = true",
        "[build-dependencies]\ncc = \"=1.2.0\"",
        "[dev-dependencies]\nproptest.workspace = true",
        "[target.'cfg(target_os = \"macos\")'.dependencies]\nlibc.workspace = true",
        "[target.aarch64-apple-darwin.build-dependencies]\ncc.workspace = true",
        "[dependencies]\nplatform = { package = \"spur-platform\", path = \"../spur-platform\" }",
    ] {
        assert_eq!(
            crate_ids(CORE, manifest),
            ["core-dependencies"],
            "{manifest}"
        );
    }
    assert!(crate_ids(CORE, "[package]\nname = \"spur-core\"").is_empty());
    assert!(crate_ids(APP, "[dependencies]\nlibc.workspace = true").is_empty());
}

#[test]
fn dependencies_point_from_the_app_to_the_core_and_platform() {
    let app = format!(
        "[dependencies]\n{CORE} = {{ path = \"../{CORE}\" }}\n{PLATFORM} = {{ path = \"../{PLATFORM}\" }}\nrune.workspace = true\n[build-dependencies]\nserde_json.workspace = true"
    );
    assert!(crate_ids(APP, &app).is_empty());
    for (name, manifest) in [
        (
            PLATFORM,
            format!("[dependencies]\nspur = {{ path = \"../{APP}\" }}"),
        ),
        (
            PLATFORM,
            format!(
                "[target.'cfg(unix)'.dependencies]\napp = {{ package = \"spur\", path = \"../{APP}\" }}"
            ),
        ),
        (
            APP,
            "[dependencies]\nhelper = { path = \"../../outside\" }".into(),
        ),
        (
            APP,
            format!(
                "[dependencies]\nxtask = {{ path = \"../../{}\" }}",
                layout::TOOLING
            ),
        ),
        (
            "spur-extra",
            format!("[dependencies]\n{CORE} = {{ path = \"../{CORE}\" }}"),
        ),
    ] {
        assert_eq!(
            crate_ids(name, &manifest),
            ["path-dependencies"],
            "{name}: {manifest}"
        );
    }
}

#[test]
fn third_party_versions_are_declared_once_in_the_workspace() {
    for name in [APP, PLATFORM] {
        for manifest in [
            "[dependencies]\nlibc = \"=0.2.191\"",
            "[build-dependencies]\ncc = { version = \"=1.2.0\" }",
            "[target.'cfg(target_os = \"macos\")'.dependencies]\nobjc2 = \"0.6\"",
            "[target.'cfg(unix)'.dev-dependencies]\nfoo = { git = \"https://example.com/foo\" }",
        ] {
            assert_eq!(
                crate_ids(name, manifest),
                ["workspace-versions"],
                "{name}: {manifest}"
            );
        }
        assert!(
            crate_ids(
                name,
                "[dependencies]\nlibc = { workspace = true, features = [\"x\"] }"
            )
            .is_empty()
        );
    }
}

#[test]
fn every_crate_inherits_the_workspace_lints() {
    for name in [CORE, APP, PLATFORM, "spur-extra", layout::TOOLING] {
        let missing = crate_errors(&Member::named(name), "[package]\nname = \"x\"");
        assert_eq!(
            ids(&missing.unwrap_or_default()),
            ["workspace-lints"],
            "{name}"
        );
        assert!(
            crate_ids(name, "[package]\nname = \"x\"").is_empty(),
            "{name}"
        );
    }
}

#[test]
fn workspace_dependencies_are_exact_registry_pins() {
    assert_eq!(
        workspace_ids("[package]\nname = \"x\""),
        ["workspace-table"]
    );
    assert_eq!(
        workspace_ids("[workspace.dependencies]\nlibc = \"0.2\""),
        ["exact-pins"]
    );
    assert_eq!(
        workspace_ids(
            "[workspace.dependencies]\nhelper = { path = \"helper\", version = \"=1.0.0\" }"
        ),
        ["registry-only"]
    );
    assert!(
        workspace_ids("[workspace.dependencies]\nlibc = \"=0.2.191\"\nserde = { version = \"=1.0.228\", features = [\"derive\"] }\nhelper = { git = \"https://example.com/x\", version = \"=1.0.0\" }")
            .is_empty(),
        "cargo-deny's sources check owns which Git repositories are allowed"
    );
}

#[test]
fn rune_shares_one_full_revision() {
    let manifest = |rune: &str, kit: &str| {
        format!(
            "[workspace.dependencies]\nrune = {{ git = \"https://github.com/anomalyco/rune\", rev = \"{rune}\" }}\nrune-kit = {{ git = \"https://github.com/anomalyco/rune\", rev = \"{kit}\" }}\n"
        )
    };
    let first = "7ead7d63fcf6f9dd9669385a8b90e2ae80015d7b";
    let second = "8ead7d63fcf6f9dd9669385a8b90e2ae80015d7b";
    assert!(workspace_ids(&manifest(first, first)).is_empty());
    assert!(
        workspace_ids(&manifest(second, second)).is_empty(),
        "upgrading needs no xtask change"
    );
    assert_eq!(workspace_ids(&manifest(first, second)), ["rune-together"]);
    assert_eq!(
        workspace_ids(&manifest("main", "main")),
        ["rune-revision", "rune-revision"]
    );
    let short = "7ead7d63fcf6f9dd9669385a8b90e2ae80015d7";
    assert_eq!(
        workspace_ids(&manifest(first, short)),
        ["rune-revision", "rune-together"]
    );
    let patched = |git: &str, rev: &str| {
        let patch = format!("[patch.crates-io]\nwinit = {{ git = \"{git}\", rev = \"{rev}\" }}\n");
        workspace_ids(&format!("{}{patch}", manifest(first, first)))
    };
    assert!(patched("https://github.com/anomalyco/rune", first).is_empty());
    assert_eq!(
        patched("https://github.com/anomalyco/rune", second),
        ["rune-together"],
        "a crate patched from Rune moves with Rune"
    );
    assert!(
        patched("https://example.com/winit", second).is_empty(),
        "a patch from elsewhere is not Rune's"
    );
}

#[test]
fn versions_and_toolchains_agree() {
    let workspace = "[workspace.package]\nversion = \"0.1.0\"";
    let toolchain = "[toolchain]\nchannel = \"1.99.1\"";
    let mise = "[tools]\nrust = \"1.99.1\"";
    let found = |app: &str, toolchain: &str| {
        ids(&version_errors(workspace, app, toolchain, mise).unwrap_or_default())
    };
    assert!(found("{\"version\": \"0.1.0\"}", toolchain).is_empty());
    assert_eq!(
        found("{\"version\": \"0.2.0\"}", toolchain),
        ["version-match"]
    );
    assert_eq!(
        found(
            "{\"version\": \"0.1.0\"}",
            "[toolchain]\nchannel = \"1.98.0\""
        ),
        ["toolchain-match"]
    );
}

#[test]
fn every_crate_root_but_the_platforms_forbids_unsafe_code() {
    let forbidden = "#![forbid(unsafe_code)]\n\nmod app;";
    for path in [
        app("lib.rs"),
        app("main.rs"),
        app("bin/tool.rs"),
        member(APP, "build.rs"),
        member(APP, "examples/demo/main.rs"),
        app_test("main.rs"),
        core_test("undo.rs"),
        tooling("src/main.rs"),
        tooling("tests/rules/main.rs"),
    ] {
        for source in [
            "mod app;",
            "#![deny(unsafe_code)]\nmod app;",
            "#[forbid(unsafe_code)]\nmod app;",
            "#![forbid(missing_docs)]\nmod app;",
        ] {
            let found = unsafe_errors(&path, source).unwrap_or_default();
            assert_eq!(ids(&found), ["forbid-unsafe"], "{path}: {source}");
        }
        assert!(unsafe_errors(&path, forbidden).is_ok_and(|found| found.is_empty()));
    }
    assert!(unsafe_errors(&platform("lib.rs"), "mod app;").is_ok_and(|found| found.is_empty()));
}

#[test]
fn a_crate_root_is_every_target_cargo_builds() {
    let tree = Tree::new();
    let roots = [
        "src/lib.rs",
        "src/main.rs",
        "src/bin/tool.rs",
        "src/bin/sync/main.rs",
        "build.rs",
        "tests/undo.rs",
        "tests/app/main.rs",
        "examples/demo.rs",
        "examples/tour/main.rs",
        "benches/query.rs",
        "benches/load/main.rs",
    ];
    let others = [
        "src/app/mod.rs",
        "src/bin/sync/state.rs",
        "tests/app/support.rs",
        "examples/tour/step.rs",
    ];
    for path in roots.iter().chain(&others) {
        tree.write(&member(CORE, path), "mod app;");
    }
    let mut expected: Vec<String> = roots.iter().map(|path| member(CORE, path)).collect();
    expected.sort();
    let found = layout::roots(tree.root(), &Member::named(CORE));
    assert!(
        found.as_ref().is_ok_and(|found| *found == expected),
        "{found:?}"
    );
    let manifest = "[lib]\npath = \"lib/core.rs\"\n[[bin]]\nname = \"tool\"\npath = \"tools/tool.rs\"\n[[example]]\nname = \"tour\"\n[package]\nbuild = \"gen/build.rs\"";
    let declared = declared_roots(&Member::named(CORE), manifest).unwrap_or_default();
    assert_eq!(
        declared,
        [
            member(CORE, "lib/core.rs"),
            member(CORE, "tools/tool.rs"),
            member(CORE, "gen/build.rs")
        ]
    );
}

#[test]
fn every_crate_has_a_role_in_the_layout_map() {
    assert_eq!(
        ids(&role_errors(&Member::named("spur-extra"))),
        ["crate-role"]
    );
    for name in [APP, CORE, PLATFORM, layout::TOOLING] {
        assert!(role_errors(&Member::named(name)).is_empty(), "{name}");
    }
}
