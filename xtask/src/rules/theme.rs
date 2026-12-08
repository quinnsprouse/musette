use crate::api::rune::{COLOR, COLOR_CALLS, HEX, KIT, TEXT_STYLE, TOKENS};
use crate::layout::{Area, METRICS, TOKENS_MODULE};
use crate::rule::{Context, Except, Family, Found, Rule, Scope, code_either, code_list};
use crate::walk::{Node, callee, named, segments, starts};
use syn::{Expr, Lit, Type, spanned::Spanned};

const AUTHORED_CALLS: [&str; 3] = ["rgb", "rgba", "srgb"];
const STRUCTURAL: [f64; 2] = [0.0, 1.0];
const STRUCTURAL_DIGITS: [&str; 2] = ["0", "1"];
const FLOATS: [&str; 2] = ["f32", "f64"];

const TOKENS_FOLDER: Except = Except {
    area: Area::Tokens,
    because: "where the theme is defined",
};

const OUTSIDE_TOKENS: Scope = Scope {
    within: &[Area::App],
    except: &[TOKENS_FOLDER],
};

pub(crate) const RUNE_TOKENS: Rule = Rule {
    id: "rune-tokens",
    rejects: || format!("Paths into `{}`, in imports and code", TOKENS.join("::")),
    scope: OUTSIDE_TOKENS,
    message: || {
        format!(
            "Using {} selects Rune's default motion and type and ignores this app's theme. Use the named tokens in crate::{TOKENS_MODULE} instead, as crates/spur-app/src/ui/controls.rs does.",
            TOKENS.join("::")
        )
    },
    example: &["crates/spur-app/src/ui/controls.rs"],
    shows: &["crate::tokens"],
    reason: None,
};

pub(crate) const KIT_FROM_TOKENS: Rule = Rule {
    id: "kit-from-tokens",
    rejects: || {
        format!(
            "Any `{KIT}` constructor, such as `{KIT}::neutral` or `rune_kit::{KIT}::from_palette`"
        )
    },
    scope: OUTSIDE_TOKENS,
    message: || {
        format!(
            "A {KIT} built here ignores the app's palette and contrast. Take one from {TOKENS_MODULE}::kit so rune-kit controls follow the theme, as crates/spur-app/src/ui/dialog.rs does."
        )
    },
    example: &["crates/spur-app/src/ui/dialog.rs"],
    shows: &["tokens::kit"],
    reason: None,
};

pub(crate) const NUMBERS: Rule = Rule {
    id: "themed-numbers",
    rejects: || {
        format!(
            "Float literals other than {}, and integers other than {} that are suffixed {} or cast to a float. Includes macros such as `vec!`. Excludes a `const` in a file named `{METRICS}`",
            code_list(&["0.0", "1.0"]),
            code_list(&STRUCTURAL_DIGITS),
            code_either(&FLOATS)
        )
    },
    scope: OUTSIDE_TOKENS,
    message: || {
        format!(
            "A literal value does not follow theme changes. Only 0.0 and 1.0 are structural. Use a named token from crate::{TOKENS_MODULE}, or put a measurement used by one screen in a constant in its {METRICS}, as crates/spur-app/src/screens/workouts/metrics.rs does."
        )
    },
    example: &["crates/spur-app/src/screens/workouts/metrics.rs"],
    shows: &[],
    reason: None,
};

pub(crate) const COLORS: Rule = Rule {
    id: "palette-colors",
    rejects: || {
        let mut calls = AUTHORED_CALLS.to_vec();
        calls.extend(COLOR_CALLS);
        format!(
            "Authored colors: `{COLOR}` paths and literals, `{HEX}(\"..\")` and calls to {}",
            code_list(&calls)
        )
    },
    scope: OUTSIDE_TOKENS,
    message: || {
        "A color defined here ignores dark mode and Increase Contrast. Use a palette role such as p.text or p.accent, and define new roles in crates/spur-app/src/tokens/palette.rs.".into()
    },
    example: &["crates/spur-app/src/tokens/palette.rs"],
    shows: &["accent"],
    reason: None,
};

pub(crate) const TEXT_STYLES: Rule = Rule {
    id: "type-scale",
    rejects: || format!("Calls to a `{TEXT_STYLE}` function, which build a text style by hand"),
    scope: OUTSIDE_TOKENS,
    message: || {
        format!(
            "A {TEXT_STYLE} built by hand ignores the type scale. Use a type step's style(), as crates/spur-app/src/ui/form.rs does with {TOKENS_MODULE}::TEXT_M.style(..)."
        )
    },
    example: &["crates/spur-app/src/ui/form.rs"],
    shows: &["TEXT_M.style("],
    reason: None,
};

pub(crate) const FAMILY: Family = Family {
    name: "Theme",
    rules: &[
        &RUNE_TOKENS,
        &KIT_FROM_TOKENS,
        &NUMBERS,
        &COLORS,
        &TEXT_STYLES,
    ],
};

fn builds_kit(path: &[String]) -> bool {
    path.iter().rev().skip(1).any(|segment| segment == KIT)
}

fn unthemed_int(expression: &Expr) -> bool {
    matches!(expression, Expr::Lit(literal)
        if matches!(&literal.lit, Lit::Int(value) if !STRUCTURAL_DIGITS.contains(&value.base10_digits())))
}

fn is_float(ty: &Type) -> bool {
    matches!(ty, Type::Path(path) if FLOATS.iter().any(|float| path.path.is_ident(float)))
}

fn authored_color(call: &syn::ExprCall) -> bool {
    let Some(path) = callee(call) else {
        return false;
    };
    let hex = named(path, &[HEX])
        && matches!(
            call.args.first(),
            Some(Expr::Lit(syn::ExprLit {
                lit: Lit::Str(_),
                ..
            }))
        );
    named(path, &AUTHORED_CALLS) || named(path, &COLOR_CALLS) || hex
}

// why: a screen's metrics.rs names its own measurements, but only in a `const`, so a literal in its functions is still caught.
fn check_numbers(node: &Node<'_>, cx: &Context<'_>, found: &mut Found) {
    if cx.constant && Area::Metrics.covers(cx.place) {
        return;
    }
    if let Node::Float(literal) = node
        && !literal
            .base10_parse::<f64>()
            .is_ok_and(|value| STRUCTURAL.contains(&value))
    {
        found.at(&NUMBERS, cx, literal.span());
    }
    if let Node::Int(literal) = node
        && FLOATS.contains(&literal.suffix())
        && !STRUCTURAL_DIGITS.contains(&literal.base10_digits())
    {
        found.at(&NUMBERS, cx, literal.span());
    }
    if let Node::Cast(cast) = node
        && is_float(&cast.ty)
        && unthemed_int(&cast.expr)
    {
        found.at(&NUMBERS, cx, cast.span());
    }
}

pub(crate) fn check(node: &Node<'_>, cx: &Context<'_>, found: &mut Found) {
    check_numbers(node, cx, found);
    if let Some((path, span)) = node.path() {
        if starts(path, &TOKENS) {
            found.at(&RUNE_TOKENS, cx, span);
        }
        if builds_kit(path) {
            found.at(&KIT_FROM_TOKENS, cx, span);
        }
    }
    if let Node::Struct(literal) = node
        && named(&literal.path, &[COLOR])
    {
        found.at(&COLORS, cx, literal.span());
    }
    if let Node::ExprPath(expression) = node
        && segments(&expression.path).iter().any(|s| s == COLOR)
    {
        found.at(&COLORS, cx, expression.span());
    }
    if let Node::Call(call) = node {
        if authored_color(call) {
            found.at(&COLORS, cx, call.span());
        }
        if callee(call).is_some_and(|path| segments(path).iter().any(|s| s == TEXT_STYLE)) {
            found.at(&TEXT_STYLES, cx, call.span());
        }
    }
}
