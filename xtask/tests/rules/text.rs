use crate::cases::{app_test, assert_accepts, assert_rejects, core, found, tooling, ui};
use xtask::MAX_LINES;

#[test]
fn comments_say_why_or_prove_safety() {
    for path in [
        core("lib.rs"),
        app_test("audit.rs"),
        tooling("tests/rules/cases.rs"),
    ] {
        assert_rejects(
            &path,
            "comments",
            &[
                "// explains a step\nfn bad() {}",
                "/* block */ fn bad() {}",
                "/// A doc comment.\nfn bad() {}",
                "fn bad() {\n    // trailing note\n}",
            ],
        );
        assert_accepts(
            &path,
            &[
                "// why: Rune draws this sheen itself.\nfn fine() {}",
                "// SAFETY: The platform owns this live retained pointer.\nfn fine() {}",
            ],
        );
    }
}

#[test]
fn files_stay_short_enough_to_read_whole() {
    let line = "fn line() {}\n";
    for path in [ui("table.rs"), app_test("audit.rs")] {
        let over = found(&path, &line.repeat(MAX_LINES.saturating_add(1)));
        assert!(
            over.iter()
                .any(|rejection| rejection.rule.id == "file-length" && rejection.line.is_none()),
            "{path}: {over:?}"
        );
        assert!(found(&path, &line.repeat(MAX_LINES)).is_empty(), "{path}");
    }
}
