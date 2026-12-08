use crate::cases::{app, core, ids, screen};
use crate::whole::owned;
use xtask::whole::{MIN_DUPLICATE_TOKENS, duplicate_errors};

const BODY: &str = "{ let total = items.iter().map(|item| item.price * item.count).sum::<u32>(); if total > LIMIT { return Err(Error::TooMany(total)); } Ok(total) }";

#[test]
fn identical_function_bodies_are_found_across_files() {
    let service = screen("a/service.rs");
    let sum = core("sum.rs");
    let twins = owned(&[
        (
            &service,
            &format!("fn total(items: &[Item]) -> Result<u32, Error> {BODY}"),
        ),
        (
            &sum,
            &format!("impl Cart {{ fn sum(items: &[Item]) -> Result<u32, Error> {BODY} }}"),
        ),
    ]);
    let found = duplicate_errors(&twins).unwrap_or_default();
    assert_eq!(ids(&found), ["duplicates"]);
    assert!(
        found
            .iter()
            .all(|rejection| rejection.path == sum
                && rejection.text.contains(&format!("{service}:1"))),
        "{found:?}"
    );
    let (a, b) = (app("a.rs"), app("b.rs"));
    let different = owned(&[
        (&a, &format!("fn total() {BODY}")),
        (&b, &format!("fn total() {}", BODY.replace("LIMIT", "MAX"))),
    ]);
    assert!(duplicate_errors(&different).unwrap_or_default().is_empty());
    let copies = |tokens: usize| {
        let statements = tokens.saturating_sub(1).checked_div(2).unwrap_or_default();
        let tail = if tokens.is_multiple_of(2) { "x " } else { "" };
        let body = format!("{{ {}{tail}}}", "x; ".repeat(statements));
        owned(&[
            (&a, &format!("fn title() {body}")),
            (&b, &format!("fn title() {body}")),
        ])
    };
    let below = MIN_DUPLICATE_TOKENS.saturating_sub(1);
    assert!(
        duplicate_errors(&copies(below))
            .unwrap_or_default()
            .is_empty(),
        "short bodies are idioms, not copies"
    );
    assert_eq!(
        ids(&duplicate_errors(&copies(MIN_DUPLICATE_TOKENS)).unwrap_or_default()),
        ["duplicates"]
    );
}

#[test]
fn a_screen_may_copy_a_recipes_function() {
    let total = format!("fn total(items: &[Item]) -> Result<u32, Error> {BODY}");
    let (recipe, other) = (app("recipes/remote.rs"), app("recipes/list.rs"));
    let (service, second) = (screen("a/service.rs"), screen("b/service.rs"));
    let copied = owned(&[(&recipe, &total), (&service, &total)]);
    assert!(
        duplicate_errors(&copied).unwrap_or_default().is_empty(),
        "a recipe is there to be copied"
    );
    let twice = owned(&[(&recipe, &total), (&service, &total), (&second, &total)]);
    let found = duplicate_errors(&twice).unwrap_or_default();
    assert_eq!(ids(&found), ["duplicates"], "two screens share the copy");
    assert!(
        found.iter().all(|rejection| rejection.path == second
            && rejection.text.contains(&format!("{service}:1"))),
        "{found:?}"
    );
    let recipes = owned(&[(&recipe, &total), (&other, &total)]);
    assert_eq!(
        ids(&duplicate_errors(&recipes).unwrap_or_default()),
        ["duplicates"],
        "two recipes share a function like any other code"
    );
}
