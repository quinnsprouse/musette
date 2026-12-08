use crate::layout::{Area, SUPPORT};
use crate::rule::{Context, Except, Family, Found, Rule, Scope};
use crate::walk::{self, Node, callee, last, named};
use syn::spanned::Spanned;

const ASSERT: &str = "assert";
const SLEEP: [&str; 1] = ["sleep"];

pub(crate) const ASSERTS: Rule = Rule {
    id: "test-asserts",
    rejects: || {
        format!(
            "A `#[test]` with no `{ASSERT}*` macro and no call to a function or method named `{ASSERT}*`"
        )
    },
    scope: Scope {
        within: &[Area::Tests],
        except: &[],
    },
    message: || {
        "This test asserts nothing, so it proves only that the code runs. Assert the behavior it exercises with assert!, assert_eq! or a helper named assert_*, as crates/spur-app/tests/app/workouts/choosing.rs does.".into()
    },
    example: &["crates/spur-app/tests/app/workouts/choosing.rs"],
    shows: &["assert"],
    reason: None,
};

pub(crate) const SLEEPS: Rule = Rule {
    id: "test-sleep",
    rejects: || "Calls to a function named `sleep`".into(),
    scope: Scope {
        within: &[Area::Tests],
        except: &[Except {
            area: Area::Support,
            because: "which holds shared helpers for bounded waits",
        }],
    },
    message: || {
        format!(
            "Sleeping slows a test but does not wait for the work to finish. Wait through a helper in {SUPPORT} that polls with a bound, such as settle in crates/spur-app/tests/app/support.rs."
        )
    },
    example: &["crates/spur-app/tests/app/support.rs"],
    shows: &["settle"],
    reason: None,
};

pub(crate) const FAMILY: Family = Family {
    name: "Tests",
    rules: &[&ASSERTS, &SLEEPS],
};

fn asserting(ident: &syn::Ident) -> bool {
    ident.to_string().starts_with(ASSERT)
}

fn asserts(node: &Node<'_>) -> bool {
    match node {
        Node::Macro { mac, .. } => last(&mac.path).is_some_and(asserting),
        Node::Call(call) => callee(call).and_then(last).is_some_and(asserting),
        Node::MethodCall(call) => asserting(&call.method),
        Node::Path(..)
        | Node::Import { .. }
        | Node::ExprPath(_)
        | Node::Handler(_)
        | Node::Field(_)
        | Node::Attribute(_)
        | Node::Function { .. }
        | Node::Struct(_)
        | Node::Float(_)
        | Node::Int(_)
        | Node::Cast(_) => false,
    }
}

pub(crate) fn check(node: &Node<'_>, cx: &Context<'_>, found: &mut Found) {
    if let Node::Function {
        signature,
        attrs,
        block,
    } = node
        && attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("test"))
        && !walk::any(block, cx.place, asserts)
    {
        found.at(&ASSERTS, cx, signature.ident.span());
    }
    if let Node::Call(call) = node
        && callee(call).is_some_and(|path| named(path, &SLEEP))
    {
        found.at(&SLEEPS, cx, call.span());
    }
}
