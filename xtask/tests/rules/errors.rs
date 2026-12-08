use crate::cases::{
    app, assert_accepts, assert_allows, assert_rejects, core, frame, member, recipe, screen,
    tooling,
};
use xtask::layout::APP;

#[test]
fn raw_errors_go_to_the_log_not_the_screen() {
    let path = screen("clients/service.rs");
    assert_rejects(
        &path,
        "raw-errors",
        &[
            "fn message(error: io::Error) -> String { format!(\"Couldn't save: {error}\") }",
            "fn message(err: io::Error) -> String { format!(\"Couldn't save: {err:?}\") }",
            "fn message(e: io::Error) -> String { format!(\"Couldn't save: {}\", e) }",
            "fn message(e: io::Error) -> String { format!(\"{reason}\", reason = e) }",
            "fn show(out: &mut String, error: Error) { write!(out, \"{error}\"); }",
            "fn show(out: &mut String, error: Error) { writeln!(out, \"failed: {}\", error); }",
            "fn show(error: Error) { s.failure = Some(format_args!(\"{error}\").to_string()); }",
            "fn show(error: Error) { log::event(\"clients\", wrap(format!(\"{error}\"))); }",
        ],
    );
    assert_accepts(
        &path,
        &[
            "fn report(error: Error) { log::event(\"clients\", format_args!(\"save failed: {error}\")); }",
            "fn report(error: Error) { crate::log::event(\"clients\", format!(\"{}\", error)); }",
            "fn report(error: Error) { super::log::event(\"clients\", &format!(\"{error:?}\")); }",
            "fn kind(error: io::Error) -> String { format!(\"{}\", error.kind()) }",
            "fn braces() -> String { format!(\"{{error}}\") }",
            "fn named(errors: usize) -> String { format!(\"{errors} errors\") }",
            "fn mapped(failure: Failure) -> String { format!(\"{}\", failure.message()) }",
        ],
    );
    assert_allows(
        &core("zone.rs"),
        "raw-errors",
        &["fn message(error: Error) -> String { format!(\"{error}\") }"],
    );
}

#[test]
fn only_the_log_and_main_print() {
    for path in [
        screen("workouts/service.rs"),
        frame("log.rs"),
        recipe("form.rs"),
        app("lib.rs"),
    ] {
        assert_rejects(
            &path,
            "print",
            &[
                "fn bad() { println!(\"loaded\"); }",
                "fn bad() { eprintln!(\"failed\"); }",
                "fn bad() { print!(\"x\"); }",
                "fn bad() { eprint!(\"x\"); }",
                "fn bad() { std::println!(\"loaded\"); }",
                "fn bad() { let rows = vec![println!(\"x\")]; }",
            ],
        );
        assert_accepts(
            &path,
            &[
                "fn fine() { log::event(\"workouts\", format_args!(\"{error}\")); }",
                "fn fine() { let line = format!(\"{count} rows\"); }",
                "fn fine() { write!(out, \"x\"); }",
                "fn fine() -> u8 { dbg!(1) }",
            ],
        );
    }
    for path in [
        app("log.rs"),
        app("main.rs"),
        member(APP, "build.rs"),
        core("lib.rs"),
        tooling("src/main.rs"),
    ] {
        assert_accepts(
            &path,
            &["fn event() { eprintln!(\"spur: {area}: {message}\"); }"],
        );
    }
}
