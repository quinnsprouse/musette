use crate::api::app::LOG;
use crate::layout::Area;
use crate::rule::{Context, Except, Family, Found, Rule, Scope, code_either, macro_list};
use crate::walk::{Node, macro_arguments, named};
use syn::{Expr, Lit, spanned::Spanned};

const FORMATTERS: [&str; 4] = ["format", "format_args", "write", "writeln"];
const ERROR_NAMES: [&str; 3] = ["error", "err", "e"];
const PRINTS: [&str; 4] = ["println", "eprintln", "print", "eprint"];

pub(crate) const RAW_ERRORS: Rule = Rule {
    id: "raw-errors",
    rejects: || {
        format!(
            "{} that interpolate a value named {}, inline or as an argument, unless the macro is itself an argument of `{}(..)`",
            macro_list(&FORMATTERS),
            code_either(&ERROR_NAMES),
            LOG.join("::")
        )
    },
    scope: Scope {
        within: &[Area::App],
        except: &[],
    },
    message: || {
        format!(
            "This formats a raw error into text that can reach the screen, and a person can't act on a raw error. Map it to a sentence a person can act on, as Failure::message in crates/spur-app/src/recipes/remote.rs does, and send the raw error to crate::{}. crates/spur-app/src/screens/workouts/words.rs turns a file's ReadError into such a sentence.",
            LOG.join("::")
        )
    },
    example: &[
        "crates/spur-app/src/screens/workouts/words.rs",
        "crates/spur-app/src/recipes/remote.rs",
    ],
    shows: &["ReadError", "Failure"],
    reason: None,
};

pub(crate) const PRINT: Rule = Rule {
    id: "print",
    rejects: || format!("{}, by name, inside other macros too", macro_list(&PRINTS)),
    scope: Scope {
        within: &[Area::App],
        except: &[Except {
            area: Area::Printers,
            because: "the diagnostics sink and the protocol source for scripts",
        }],
    },
    message: || {
        format!(
            "Print macros bypass the one diagnostics sink. Report through crate::{} instead, as crates/spur-app/src/app/preferences.rs does.",
            LOG.join("::")
        )
    },
    example: &["crates/spur-app/src/app/preferences.rs"],
    shows: &["log::event"],
    reason: Some(
        "Clippy's print_stdout and print_stderr would need exceptions in the two files allowed to print. This rule limits the ban by file and names the sink.",
    ),
};

pub(crate) const FAMILY: Family = Family {
    name: "Errors and logging",
    rules: &[&RAW_ERRORS, &PRINT],
};

fn is_error(expression: &Expr) -> bool {
    if let Expr::Assign(named) = expression {
        return is_error(&named.right);
    }
    matches!(expression, Expr::Path(path) if ERROR_NAMES.iter().any(|name| path.path.is_ident(name)))
}

fn placeholders(format: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut characters = format.chars().peekable();
    while let Some(character) = characters.next() {
        if character != '{' {
            continue;
        }
        if characters.peek() == Some(&'{') {
            characters.next();
            continue;
        }
        let inside: String = characters.by_ref().take_while(|&c| c != '}').collect();
        let name = inside.split(':').next().unwrap_or_default().trim();
        names.push(name.to_string());
    }
    names
}

fn format_string(expression: &Expr) -> Option<String> {
    if let Expr::Lit(literal) = expression
        && let Lit::Str(text) = &literal.lit
    {
        Some(text.value())
    } else {
        None
    }
}

fn formats_raw_error(mac: &syn::Macro) -> bool {
    if !named(&mac.path, &FORMATTERS) {
        return false;
    }
    let expressions = macro_arguments(mac);
    let mut arguments = expressions.iter();
    let Some(format) = arguments.by_ref().find_map(format_string) else {
        return false;
    };
    placeholders(&format)
        .iter()
        .any(|name| ERROR_NAMES.contains(&name.as_str()))
        || arguments.any(is_error)
}

pub(crate) fn check(node: &Node<'_>, cx: &Context<'_>, found: &mut Found) {
    let Node::Macro { mac, logged } = node else {
        return;
    };
    if !logged && formats_raw_error(mac) {
        found.at(&RAW_ERRORS, cx, mac.span());
    }
    if named(&mac.path, &PRINTS) {
        found.at(&PRINT, cx, mac.span());
    }
}
