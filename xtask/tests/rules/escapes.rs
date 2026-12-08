use crate::cases::{app_test, assert_accepts, assert_rejects, core, ids};

fn source() -> String {
    core("lib.rs")
}

fn test() -> String {
    app_test("workouts/choosing.rs")
}

#[test]
fn lints_cannot_be_silenced_in_sources_or_tests() {
    for path in [source(), test()] {
        assert_rejects(
            &path,
            "lint-escapes",
            &[
                "#[expect(dead_code)] fn bad() {}",
                "#![allow(dead_code)]\nfn bad() {}",
                "#![cfg_attr(debug_assertions, allow(dead_code))]\nfn bad() {}",
                "#[cfg_attr(debug_assertions, expect(dead_code))] fn bad() {}",
            ],
        );
        assert_accepts(
            &path,
            &[
                "#[allow(dead_code)] fn left_to_clippy() {}",
                "#[cfg_attr(feature = \"expected\", derive(Debug))] struct Shown;",
                "#[must_use] fn kept() -> u8 { 1 }",
            ],
        );
    }
}

#[test]
fn integration_tests_cannot_be_skipped() {
    for source in [
        "#[test] #[ignore] fn skipped() { assert!(ready()); }",
        "#[cfg_attr(debug_assertions, ignore)] #[test] fn skipped() { assert!(ready()); }",
    ] {
        assert_eq!(
            ids(&crate::cases::found(&test(), source)),
            ["lint-escapes"],
            "{source}"
        );
    }
    assert_accepts(&test(), &["#[test] fn fine() { assert!(ready()); }"]);
}

#[test]
fn tests_live_in_tests_not_src() {
    assert_rejects(
        &source(),
        "inline-tests",
        &[
            "#[test] fn bad() {}",
            "#[cfg(test)] mod tests {}",
            "#[cfg( test )] mod tests {}",
        ],
    );
    assert_accepts(
        &source(),
        &[
            "#[cfg(not(test))] fn real() {}",
            "#[cfg(target_os = \"macos\")] fn real() {}",
            "// SAFETY: The platform owns this live retained pointer.\nfn fine() {}",
        ],
    );
}
