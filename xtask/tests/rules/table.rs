use crate::cases::{has_word, repository, screen, strings};
use std::{collections::BTreeSet, fs, path::Path};
use xtask::layout::{self, FRAME_MODULE, PRINTERS, RECIPES_MODULE, SUPPORT, TOKENS_MODULE};

fn is_path_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))
}

// why: every path a message cites is relative to the repository root, so a folder like ui/ must be written from the root.
fn citations(message: &str) -> Vec<&str> {
    message
        .split_whitespace()
        .map(|word| word.trim_matches(|c: char| ",.;:()`'\"".contains(c)))
        .filter(|word| word.contains('/'))
        .filter(|word| word.trim_end_matches('/').split('/').all(is_path_segment))
        .collect()
}

fn rust_files(directory: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.extend(fs::read_to_string(&path).ok());
        }
    }
}

#[test]
fn every_rule_has_a_unique_kebab_case_id() {
    let mut seen = BTreeSet::new();
    for rule in xtask::rules() {
        assert!(
            rule.id
                .split('-')
                .all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase())),
            "{} is not kebab-case",
            rule.id
        );
        assert!(seen.insert(rule.id), "{} is used twice", rule.id);
    }
}

#[test]
fn the_table_holds_every_rule_the_source_declares() {
    let mut sources = Vec::new();
    rust_files(&repository().join("xtask/src"), &mut sources);
    let declared: usize = sources
        .iter()
        .map(|source| source.matches(": Rule = Rule {").count())
        .sum();
    assert_eq!(declared, xtask::rules().count());
}

#[test]
fn every_message_says_what_is_wrong_and_what_to_do_instead() {
    for rule in xtask::rules() {
        let message = (rule.message)();
        assert!(
            message.contains(". ") || message.contains("; "),
            "{}: say what is wrong and what to do instead",
            rule.id
        );
        assert!(!(rule.rejects)().is_empty(), "{} rejects nothing", rule.id);
        assert!(
            !rule.scope.describe().is_empty(),
            "{} applies nowhere",
            rule.id
        );
    }
}

#[test]
fn every_cited_file_exists_and_is_listed_as_the_example() {
    for rule in xtask::rules() {
        let message = (rule.message)();
        assert!(!rule.example.is_empty(), "{} names no example", rule.id);
        for cited in citations(&message) {
            assert!(
                rule.example.contains(&cited),
                "{} cites {cited} without listing it as an example",
                rule.id
            );
        }
        for example in rule.example {
            assert!(
                message.contains(example),
                "{}'s message never names {example}",
                rule.id
            );
            assert!(
                repository().join(example).exists(),
                "{}'s example {example} does not exist",
                rule.id
            );
        }
    }
}

#[test]
fn every_name_a_message_shows_is_a_word_in_its_example() {
    for rule in xtask::rules() {
        let message = (rule.message)();
        let sources: Vec<String> = rule
            .example
            .iter()
            .filter_map(|example| fs::read_to_string(repository().join(example)).ok())
            .collect();
        for name in rule.shows {
            assert!(
                has_word(&message, name),
                "{}'s message never names {name}",
                rule.id
            );
            assert!(
                sources.iter().any(|source| has_word(source, name)),
                "{} says its example shows {name}, and none does",
                rule.id
            );
        }
    }
}

#[test]
fn every_app_name_the_linter_keys_on_is_shown_by_a_rule() {
    let shown: Vec<&str> = xtask::rules()
        .flat_map(|rule| rule.shows.iter().copied())
        .collect();
    for name in strings("xtask/src/api/app.rs") {
        assert!(
            shown.iter().any(|shows| has_word(shows, &name)),
            "no rule shows {name}, so renaming it in the app would silence the rules that key on it"
        );
    }
}

#[test]
fn every_place_the_map_names_exists() {
    let mut places = vec![
        layout::screens(),
        layout::screen_list(),
        layout::ui(),
        layout::app_tests(),
        layout::app_tests_main(),
        layout::app_manifest(),
        layout::in_app(&[FRAME_MODULE]),
        layout::in_app(&[RECIPES_MODULE]),
        layout::in_app(&[TOKENS_MODULE]),
        layout::in_app(&[layout::UI_MODULE, layout::GALLERY_MODULE]),
        format!("{}/{SUPPORT}", layout::app_tests()),
    ];
    places.extend(PRINTERS.map(|file| layout::in_app(&[file])));
    places.extend(layout::folders().map(|folder| format!("{}/{folder}", layout::CRATES)));
    for place in places {
        assert!(
            repository().join(&place).exists(),
            "the layout map names {place}, which is gone"
        );
    }
}

#[test]
fn a_rejection_prints_its_place_its_rule_and_what_to_do() {
    let path = screen("clients/store.rs");
    let found = crate::cases::found(&path, "fn save() {\n    std::fs::write(path, bytes);\n}");
    assert_eq!(found.len(), 1, "{found:?}");
    for rejection in &found {
        assert_eq!(
            rejection.to_string(),
            format!("{path}:2: [atomic-writes] {}", (rejection.rule.message)())
        );
    }
}

#[test]
fn every_rule_has_a_case_in_these_tests() {
    let directory = repository().join("xtask/tests/rules");
    let cases: String = fs::read_dir(&directory)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_name() != "table.rs")
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .collect();
    for rule in xtask::rules() {
        assert!(
            cases.contains(&format!("\"{}\"", rule.id)),
            "{} has no case in {directory:?}",
            rule.id
        );
    }
}
