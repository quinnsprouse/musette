use crate::cases::{app_test, assert_accepts, assert_rejects, tooling};

#[test]
fn every_test_asserts_something() {
    let path = app_test("clients.rs");
    assert_rejects(
        &path,
        "test-asserts",
        &[
            "#[test] fn opens() { open(\"clients/empty\"); }",
            "#[test] fn opens() { let rt = open(\"clients/empty\"); rt.frame(0.0); }",
            "#[test] fn checks() { check(1 == 1); }",
        ],
    );
    assert_accepts(
        &path,
        &[
            "#[test] fn opens() { assert!(open(\"clients/empty\").is_ok()); }",
            "#[test] fn opens() { assert_eq!(count(), 3); }",
            "#[test] fn opens() { for path in PATHS { assert_rejects(path, &[]); } }",
            "#[test] fn opens() { support::assert_shown(&rt, \"clients\"); }",
            "#[test] fn opens() { rt.assert_settled(); }",
            "#[test] fn opens() { let rows = vec![assert_ne!(a, b)]; }",
            "fn helper() { open(\"clients/empty\"); }",
        ],
    );
}

#[test]
fn tests_wait_through_support_helpers_not_sleep() {
    let sources = [
        "fn wait() { std::thread::sleep(Duration::from_millis(1)); }",
        "fn wait() { thread::sleep(PAUSE); }",
        "use std::thread::sleep;\nfn wait() { sleep(PAUSE); }",
        "#[test] fn waits() { for _ in 0..9 { thread::sleep(PAUSE); assert!(done()); } }",
        "fn wait() { let waits = vec![thread::sleep(PAUSE)]; }",
    ];
    for path in [
        app_test("recipes/remote.rs"),
        tooling("tests/rules/cases.rs"),
        app_test("support_waits.rs"),
    ] {
        assert_rejects(&path, "test-sleep", &sources);
    }
    for path in [app_test("support.rs"), tooling("tests/scaffold/support.rs")] {
        assert_accepts(&path, &sources);
    }
    assert_accepts(
        &app_test("recipes/remote.rs"),
        &["fn wait() { transport.sleep_for(PAUSE); }"],
    );
}
