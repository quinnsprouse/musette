use xtask::guide::{lint_errors, table};

const CARGO: &str = "[workspace.lints.rust]\nunused_must_use = \"deny\"\n[workspace.lints.clippy]\nall = { level = \"deny\", priority = -1 }\nunwrap_used = \"deny\"\n";
const CLIPPY: &str = "disallowed-macros = [{ path = \"std::debug_assert\", reason = \"x\" }]\ndisallowed-methods = [{ path = \"std::process::abort\", reason = \"x\" }]\n";

fn guide(rows: &str) -> String {
    format!(
        "Beyond `clippy::all` they deny:\n\n| Prevents | Lints |\n| --- | --- |\n{rows}\nThe `too_many_arguments` threshold is in clippy.toml.\n"
    )
}

fn errors(guide: &str, cargo: &str) -> Vec<String> {
    let found = lint_errors(guide, cargo, CLIPPY);
    assert!(found.is_ok(), "{found:?}");
    found.unwrap_or_default()
}

#[test]
fn the_lint_table_names_exactly_the_lints_that_are_set() {
    let rows = "| A crash | `unwrap_used`, `abort` |\n| A dropped error | `unused_must_use` |\n| A vanished check | `debug_assert!` |";
    assert!(errors(&guide(rows), CARGO).is_empty());
    let missing = errors(&guide(&rows.replace("`abort`", "`exit`")), CARGO);
    assert!(
        missing.iter().any(|error| error.contains("`abort`"))
            && missing.iter().any(|error| error.contains("`exit`")),
        "{missing:?}"
    );
    let unset = errors(&guide(rows), &CARGO.replace("unwrap_used = \"deny\"\n", ""));
    assert!(
        matches!(unset.as_slice(), [error] if error.contains("`unwrap_used`")),
        "{unset:?}"
    );
    let unnamed_group = errors(
        &guide(rows).replace("`clippy::all`", "Clippy's defaults"),
        CARGO,
    );
    assert!(
        matches!(unnamed_group.as_slice(), [error] if error.contains("clippy::all")),
        "{unnamed_group:?}"
    );
}

#[test]
fn a_rule_that_overlaps_clippy_says_why_in_the_table() {
    let table = table();
    let reasons: Vec<(&str, &str)> = xtask::rules()
        .filter_map(|rule| Some((rule.id, rule.reason?)))
        .collect();
    assert!(!reasons.is_empty(), "no rule gives a reason");
    for (id, reason) in reasons {
        assert!(
            table.contains(&format!("- `{id}`: {reason}")),
            "{id} has a reason the table leaves out"
        );
    }
}
