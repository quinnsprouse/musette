use crate::api::{app::HANDLER_CALLS, rune::HANDLER_PREFIX};
use crate::layout::{Area, SERVICE};
use crate::rule::{Context, Family, Found, Rule, Scope, code_either};
use crate::walk::Node;
use syn::{Expr, spanned::Spanned};

pub const MAX_HANDLER_STATEMENTS: usize = 2;

pub(crate) const HANDLER_SIZE: Rule = Rule {
    id: "handler-size",
    rejects: || {
        format!(
            "A handler closure passed to an `{HANDLER_PREFIX}*` method or to {}, with more than {MAX_HANDLER_STATEMENTS} statements in its block",
            code_either(&HANDLER_CALLS)
        )
    },
    scope: Scope {
        within: &[Area::App],
        except: &[],
    },
    message: || {
        format!(
            "This handler does the work instead of calling a named operation. Move the steps into a function in the screen's {SERVICE}.rs or a State method. Call it from the handler, as crates/spur-app/src/screens/workouts/view.rs does."
        )
    },
    example: &["crates/spur-app/src/screens/workouts/view.rs"],
    shows: &[],
    reason: None,
};

pub(crate) const FAMILY: Family = Family {
    name: "Handlers",
    rules: &[&HANDLER_SIZE],
};

pub(crate) fn check(node: &Node<'_>, cx: &Context<'_>, found: &mut Found) {
    if let Node::Handler(closure) = node
        && let Expr::Block(body) = closure.body.as_ref()
    {
        let statements = body.block.stmts.len();
        if statements > MAX_HANDLER_STATEMENTS {
            found.add(
                &HANDLER_SIZE,
                cx.place,
                Some(closure.span().start().line),
                format!("{statements} statements, over {MAX_HANDLER_STATEMENTS}"),
            );
        }
    }
}
