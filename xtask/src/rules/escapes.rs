use crate::layout::Area;
use crate::rule::{Context, Family, Found, Rule, Scope, and_list};
use crate::walk::{Node, mentions};
use syn::{AttrStyle, Meta, spanned::Spanned};

const ESCAPES: [&str; 2] = ["expect", "ignore"];
const INNER_ESCAPES: [&str; 1] = ["allow"];

pub(crate) const LINT_ESCAPES: Rule = Rule {
    id: "lint-escapes",
    rejects: || {
        let mut attributes: Vec<String> =
            ESCAPES.iter().map(|name| format!("`#[{name}]`")).collect();
        attributes.extend(INNER_ESCAPES.iter().map(|name| format!("`#![{name}]`")));
        format!("{}, also through `cfg_attr`", and_list(&attributes))
    },
    scope: Scope {
        within: &[Area::Source, Area::Tests],
        except: &[],
    },
    message: || {
        "Disabling lints and skipping tests hides failures. Fix the cause and keep the test running, as crates/spur-app/tests/app/settings.rs does when it makes a save fail. To change a lint, change it once for everyone under [workspace.lints] in Cargo.toml, with a why: explanation.".into()
    },
    example: &["crates/spur-app/tests/app/settings.rs", "Cargo.toml"],
    shows: &["[workspace.lints"],
    reason: Some(
        "Clippy's allow_attributes rejects an outer #[allow] but not an inner #![allow]. No Clippy lint rejects #[expect], or an #[ignore] that gives a reason.",
    ),
};

pub(crate) const INLINE_TESTS: Rule = Rule {
    id: "inline-tests",
    rejects: || "`#[test]` and `#[cfg(test)]`".into(),
    scope: Scope {
        within: &[Area::Source],
        except: &[],
    },
    message: || {
        "Unit tests in src are rejected because they test internals. Put behavior tests in the crate's tests directory, as crates/spur-core/tests/zone.rs does.".into()
    },
    example: &["crates/spur-core/tests/zone.rs"],
    shows: &[],
    reason: None,
};

pub(crate) const FAMILY: Family = Family {
    name: "Escapes",
    rules: &[&LINT_ESCAPES, &INLINE_TESTS],
};

fn escapes(attribute: &syn::Attribute) -> bool {
    let mut names = ESCAPES.to_vec();
    if matches!(attribute.style, AttrStyle::Inner(_)) {
        names.extend(INNER_ESCAPES);
    }
    let path = attribute.path();
    names.iter().any(|name| path.is_ident(name))
        || matches!(&attribute.meta, Meta::List(list)
            if path.is_ident("cfg_attr")
                && mentions(list.tokens.clone(), &names))
}

fn inline_test(attribute: &syn::Attribute) -> bool {
    attribute.path().is_ident("test")
        || matches!(&attribute.meta, Meta::List(list)
            if list.path.is_ident("cfg") && list.tokens.to_string() == "test")
}

pub(crate) fn check(node: &Node<'_>, cx: &Context<'_>, found: &mut Found) {
    let Node::Attribute(attribute) = node else {
        return;
    };
    if escapes(attribute) {
        found.at(&LINT_ESCAPES, cx, attribute.span());
    }
    if inline_test(attribute) {
        found.at(&INLINE_TESTS, cx, attribute.span());
    }
}
