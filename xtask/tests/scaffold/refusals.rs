use crate::support::{NAME, Project, registered_in, screen_folder};
use std::{fs, os::unix::fs::PermissionsExt};
use xtask::layout;
use xtask::scaffold::{self, Refusal};

fn refused(project: &Project, name: &str) -> Option<Refusal> {
    let before = project.snapshot();
    let result = scaffold::screen(project.root(), name);
    assert_eq!(project.snapshot(), before, "refusing {name} changed files");
    result.err()
}

#[test]
fn names_that_are_not_single_underscore_snake_case_are_refused() {
    let project = Project::copy();
    for name in [
        "",
        "Reports",
        "2fa",
        "_reports",
        "team-members",
        "team members",
        "café",
        "reports!",
        "team__members",
        "reports_",
    ] {
        let refusal = refused(&project, name);
        assert!(
            matches!(refusal, Some(Refusal::Name(_))),
            "{name}: {refusal:?}"
        );
    }
}

#[test]
fn keywords_are_refused() {
    let project = Project::copy();
    for name in [
        "match", "type", "self", "crate", "async", "try", "yield", "gen",
    ] {
        let refusal = refused(&project, name);
        assert!(
            matches!(refusal, Some(Refusal::Keyword(_))),
            "{name}: {refusal:?}"
        );
    }
}

#[test]
fn existing_screens_are_refused() {
    let project = Project::copy();
    assert!(matches!(
        refused(&project, "settings"),
        Some(Refusal::Exists(_))
    ));
    let folder = format!("{}/notes.txt", screen_folder(NAME));
    project.write(&folder, "");
    assert!(matches!(refused(&project, NAME), Some(Refusal::Exists(_))));
    let project = Project::copy();
    project.replace(
        &layout::screen_list(),
        "Settings => settings,",
        "Settings => settings,\n    ScaffoldProbe => scaffold_probe,",
    );
    assert!(matches!(refused(&project, NAME), Some(Refusal::Exists(_))));
}

#[test]
fn names_the_screen_list_its_tests_or_the_app_crates_bind_are_refused() {
    let project = Project::copy();
    project.replace(
        &layout::app_tests_main(),
        "mod support;",
        "mod support;\nuse spur::tokens as palette;",
    );
    for name in [
        "app",
        "storage",
        "support",
        "palette",
        "rune",
        "accesskit",
        "std",
    ] {
        let refusal = refused(&project, name);
        assert!(
            matches!(refusal, Some(Refusal::Taken(_))),
            "{name}: {refusal:?}"
        );
    }
}

#[test]
fn names_only_the_rest_of_the_app_uses_are_free() {
    for name in ["log", "ui", "tokens", "storage_io", "scenes"] {
        let project = Project::copy();
        let screen = scaffold::screen(project.root(), name);
        assert!(screen.is_ok(), "{name}: {:?}", screen.err());
    }
}

#[test]
fn a_list_with_an_unexpected_shape_is_named_and_nothing_is_written() {
    let list = layout::screen_list();
    let cases = [
        ("\nscreens! {", "\nlisted! {"),
        ("Settings => settings", "Settings -> settings"),
    ];
    for (from, to) in cases {
        let project = Project::copy();
        project.replace(&list, from, to);
        let refusal = refused(&project, NAME);
        assert!(
            matches!(&refusal, Some(Refusal::Shape { file, .. }) if *file == list),
            "{from} -> {to}: {refusal:?}"
        );
    }
    for site in registered_in() {
        let project = Project::copy();
        project.write(&site, "");
        let refusal = refused(&project, NAME);
        assert!(
            matches!(&refusal, Some(Refusal::Shape { file, .. }) if *file == site),
            "{site}: {refusal:?}"
        );
    }
}

#[test]
fn a_write_that_fails_part_way_is_undone() {
    for edited in registered_in() {
        let project = Project::copy();
        let file = project.root().join(&edited);
        assert!(fs::set_permissions(&file, fs::Permissions::from_mode(0o444)).is_ok());
        let before = project.snapshot();
        let result = scaffold::screen(project.root(), NAME);
        assert!(fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).is_ok());
        assert!(
            matches!(&result, Err(Refusal::Io(message)) if message.ends_with("Nothing was written.")),
            "{edited}: {:?}",
            result.err()
        );
        assert_eq!(project.snapshot(), before, "{edited}");
        assert!(
            !project.root().join(screen_folder(NAME)).exists(),
            "{edited}"
        );
    }
}

#[test]
fn usage_and_refusals_are_one_line() {
    let project = Project::copy();
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        scaffold::run(project.root(), &args)
    };
    let usage = "Usage: cargo xtask new screen <name>";
    let cases: [(&[&str], &str); 5] = [
        (&[], usage),
        (&["screen"], usage),
        (&["screen", "a", "b"], usage),
        (&["widget", "reports"], "Unknown kind \"widget\". Usage"),
        (&["screen", "Reports"], "Can't add screen \"Reports\": "),
    ];
    for (args, start) in cases {
        assert!(
            matches!(run(args), Err(message) if message.starts_with(start) && !message.contains('\n')),
            "{args:?}"
        );
    }
    assert!(
        matches!(run(&["screen", "Reports"]), Err(message) if message.ends_with("Nothing was written."))
    );
}
