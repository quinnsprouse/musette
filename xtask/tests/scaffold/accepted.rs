use crate::support::{
    NAME, Project, Snapshot, assert_registered, created, edited, registered_in, repository,
    screen_files, screen_folder, sorted,
};
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::Path,
    process::Command,
};
use xtask::check_file;
use xtask::layout::{self, APP};
use xtask::scaffold;

fn added_and_removed(before: &str, after: &str) -> (Vec<String>, Vec<String>) {
    let mut unmatched: HashMap<&str, usize> = HashMap::new();
    for line in before.lines() {
        let count = unmatched.entry(line).or_default();
        *count = count.saturating_add(1);
    }
    let mut added = Vec::new();
    for line in after.lines() {
        let left = unmatched
            .get_mut(line)
            .and_then(|count| Some((count.checked_sub(1)?, count)));
        match left {
            Some((left, count)) => *count = left,
            None => added.push(line.to_string()),
        }
    }
    let removed = unmatched
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(line, _)| line.to_string())
        .collect();
    (added, removed)
}

#[test]
fn a_screen_is_created_and_registered_in_one_step() {
    let project = Project::copy();
    let before = project.snapshot();
    let screen = scaffold::screen(project.root(), NAME);
    let after = project.snapshot();
    let Ok(screen) = screen else {
        panic!("{NAME} was refused: {:?}", screen.err());
    };
    assert_eq!(created(&before, &after), screen_files(NAME));
    assert_eq!(edited(&before, &after), registered_in());
    assert_eq!(sorted(&screen.created), screen_files(NAME));
    assert_eq!(sorted(&screen.edited), registered_in());
    assert_only_the_screen_was_added(&before, &after);
    assert_registered(&project, &[NAME]);
}

fn assert_only_the_screen_was_added(before: &Snapshot, after: &Snapshot) {
    for path in registered_in() {
        let (added, removed) = added_and_removed(&before[&path], &after[&path]);
        assert!(
            !added.is_empty()
                && added
                    .iter()
                    .all(|line| line.contains(NAME) || line.contains("ScaffoldProbe")),
            "{path} added {added:?}"
        );
        assert!(removed.is_empty(), "{path} lost {removed:?}");
    }
}

#[test]
fn generated_files_pass_the_source_policy_and_use_every_form_of_the_name() {
    let project = Project::copy();
    assert!(scaffold::screen(project.root(), "scaffold_probe_two").is_ok());
    let files = project.snapshot();
    for path in screen_files("scaffold_probe_two") {
        let errors = check_file(&path, &files[&path]);
        assert!(matches!(errors.as_deref(), Ok([])), "{path}: {errors:?}");
    }
    let screen = screen_folder("scaffold_probe_two");
    let view = &files[&format!("{screen}/view.rs")];
    for part in ["\"scaffold-probe-two-back\"", "\"scaffold-probe-two\""] {
        assert!(view.contains(part), "view.rs has no {part}");
    }
    assert!(files[&format!("{screen}/mod.rs")].contains("\"Scaffold Probe Two\""));
    let scenes = &files[&format!("{screen}/scenes.rs")];
    assert!(
        scenes.contains("Route::ScaffoldProbeTwo")
            && scenes.contains("\"scaffold_probe_two/empty\"")
    );
    let test = &files[&format!("{}/scaffold_probe_two.rs", layout::app_tests())];
    assert!(test.contains("runtime(\"scaffold_probe_two/empty\""));
}

#[test]
fn templates_are_already_formatted() {
    let templates = repository().join("xtask/templates/screen");
    let mut files: Vec<_> = fs::read_dir(&templates)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    files.sort();
    assert!(!files.is_empty(), "{templates:?} holds the templates");
    for template in files {
        let checked = Command::new("rustfmt")
            .args(["--edition", "2024", "--check"])
            .arg(&template)
            .output();
        assert!(
            checked.is_ok_and(|output| output.status.success()),
            "format {template:?} with rustfmt"
        );
    }
}

#[test]
fn two_screens_coexist() {
    let project = Project::copy();
    for name in [NAME, "scaffold_probe_two"] {
        let screen = scaffold::screen(project.root(), name);
        assert!(screen.is_ok(), "{name}: {:?}", screen.err());
    }
    assert_registered(&project, &[NAME, "scaffold_probe_two"]);
}

fn words(directory: &Path, found: &mut BTreeSet<String>) {
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            words(&path, found);
        } else if let Ok(source) = fs::read_to_string(&path) {
            let names = source.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
            found.extend(names.filter(|word| !word.is_empty()).map(String::from));
        }
    }
}

fn anchor(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || " -_".contains(*c))
        .collect::<String>()
        .replace(' ', "-")
}

fn assert_leads_somewhere(target: &str, project: &Project) {
    let (path, fragment) = target.split_once('#').unwrap_or((target, ""));
    let file = [project.root(), repository()]
        .map(|root| root.join(path))
        .into_iter()
        .find(|file| file.exists());
    assert!(file.is_some(), "the next steps cite {path}, which is gone");
    if !fragment.is_empty() {
        let text = file
            .and_then(|file| fs::read_to_string(file).ok())
            .unwrap_or_default();
        let mut headings = text
            .lines()
            .filter(|line| line.starts_with('#'))
            .map(|line| anchor(line.trim_start_matches('#')));
        assert!(
            headings.any(|heading| heading == fragment),
            "{path} has no heading for #{fragment}"
        );
    }
}

#[test]
fn the_command_prints_what_it_did_and_next_steps_whose_names_exist() {
    let project = Project::copy();
    let args = ["screen".to_string(), NAME.to_string()];
    let output = scaffold::run(project.root(), &args).unwrap_or_else(|refusal| refusal);
    for expected in screen_files(NAME).iter().chain(&registered_in()) {
        assert!(
            output.contains(expected.as_str()),
            "{expected} is missing:\n{output}"
        );
    }
    for expected in [
        "`app::gated`",
        "`scope`",
        "`Rows`",
        "`Selection`",
        "`ui::list_key`",
        "`crate::jobs::Jobs`",
        "`waker`",
        "`poll`",
        "`is_busy`",
        "cargo xtask look",
        "cargo xtask check",
    ] {
        assert!(
            output.contains(expected),
            "{expected} is missing:\n{output}"
        );
    }
    let mut known = BTreeSet::new();
    words(&repository().join(layout::in_app(&[])), &mut known);
    words(&repository().join(layout::app_tests()), &mut known);
    words(&project.root().join(layout::screens()), &mut known);
    let spans: Vec<&str> = output.split('`').skip(1).step_by(2).collect();
    assert!(
        spans.len() > 5,
        "the next steps mark their names:\n{output}"
    );
    for span in spans {
        if span.contains('/') {
            assert_leads_somewhere(span, &project);
            continue;
        }
        for name in span.split("::") {
            assert!(
                known.contains(name),
                "the next steps name {span}, and {APP}'s source has no {name}"
            );
        }
    }
}
