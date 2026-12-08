use crate::api::app::{CORE_CRATE, ROW_BUILDERS, ROW_CALLS};
use crate::api::rune::ROW_METHOD;
use crate::layout::Area;
use crate::rule::{Context, Family, Found, Rule, Scope, code_list};
use crate::walk::{Node, callee, ends, named, segments, starts};
use syn::spanned::Spanned;

const WRITE: [&str; 2] = ["fs", "write"];
const UNORDERED: [&str; 4] = ["HashMap", "HashSet", "hash_map", "hash_set"];
const NONDETERMINISTIC: [&str; 6] = ["fs", "net", "process", "thread", "env", "time"];

pub(crate) const ATOMIC_WRITES: Rule = Rule {
    id: "atomic-writes",
    rejects: || "`fs::write`, called or imported".into(),
    scope: Scope {
        within: &[Area::App],
        except: &[],
    },
    message: || {
        "fs::write can leave a half-written file when the app quits or the disk fills. Save settings through Preferences in crates/spur-app/src/app/preferences.rs, which Rune writes through a temporary file and a rename; for a file of your own, write a temporary file, sync it and rename it.".into()
    },
    example: &["crates/spur-app/src/app/preferences.rs"],
    shows: &["Preferences"],
    reason: Some(
        "Clippy's disallowed_methods could ban fs::write, but it would also apply to xtask, which is tooling.",
    ),
};

pub(crate) const CORE_IO: Rule = Rule {
    id: "core-io",
    rejects: || {
        let modules = NONDETERMINISTIC.map(|module| format!("std::{module}"));
        format!(
            "Paths starting with {}",
            code_list(&modules.each_ref().map(String::as_str))
        )
    },
    scope: Scope {
        within: &[Area::Core],
        except: &[],
    },
    message: || {
        format!(
            "Files, the network, processes, threads, the environment and the clock make core code nondeterministic. Take the value as a parameter from an app service instead, as crates/spur-app/src/screens/workouts/service/folder.rs reads Zwift's files and hands {CORE_CRATE} plain workouts."
        )
    },
    example: &["crates/spur-app/src/screens/workouts/service/folder.rs"],
    shows: &["spur_core"],
    reason: None,
};

pub(crate) const CORE_ORDER: Rule = Rule {
    id: "core-order",
    rejects: || format!("Paths through {}", code_list(&UNORDERED)),
    scope: Scope {
        within: &[Area::Core],
        except: &[],
    },
    message: || {
        "HashMap and HashSet iterate in an order that can change between runs, and the core must be deterministic. Use BTreeMap, BTreeSet or a sorted Vec instead, as crates/spur-app/src/app/preferences.rs does.".into()
    },
    example: &["crates/spur-app/src/app/preferences.rs"],
    shows: &["BTreeSet"],
    reason: None,
};

pub(crate) const VIRTUAL_ROWS: Rule = Rule {
    id: "virtual-rows",
    rejects: || {
        format!(
            "{} outside a closure passed to {} or `.{ROW_METHOD}`, or outside a function in the same file whose every caller is such a closure or such a function",
            code_list(&ROW_BUILDERS),
            code_list(&ROW_CALLS)
        )
    },
    scope: Scope {
        within: &[Area::Screens, Area::Recipes],
        except: &[],
    },
    message: || {
        let [row, card] = ROW_BUILDERS;
        let [rows] = ROW_CALLS;
        format!(
            "A {row} or {card} outside virtual rows builds every row on every frame, regardless of list length. Build rows inside the closure passed to ui::{rows} or {ROW_METHOD}. Copy crates/spur-app/src/recipes/list.rs for ui::{row}; ui::{card} in crates/spur-app/src/ui/table.rs takes the same Item."
        )
    },
    example: &[
        "crates/spur-app/src/recipes/list.rs",
        "crates/spur-app/src/ui/table.rs",
    ],
    shows: &["table_rows", "table_row", "card"],
    reason: None,
};

pub(crate) const FAMILY: Family = Family {
    name: "Data",
    rules: &[&ATOMIC_WRITES, &CORE_IO, &CORE_ORDER, &VIRTUAL_ROWS],
};

pub(crate) fn check(node: &Node<'_>, cx: &Context<'_>, found: &mut Found) {
    if let Node::Import {
        path,
        glob: false,
        span,
        ..
    } = node
        && ends(path, &WRITE)
    {
        found.at(&ATOMIC_WRITES, cx, *span);
    }
    if let Node::ExprPath(expression) = node
        && ends(&segments(&expression.path), &WRITE)
    {
        found.at(&ATOMIC_WRITES, cx, expression.span());
    }
    if let Some((path, span)) = node.path() {
        if NONDETERMINISTIC
            .iter()
            .any(|module| starts(path, &["std", module]))
        {
            found.at(&CORE_IO, cx, span);
        }
        if path
            .iter()
            .any(|segment| UNORDERED.contains(&segment.as_str()))
        {
            found.at(&CORE_ORDER, cx, span);
        }
    }
    if let Node::Call(call) = node
        && !cx.rows
        && callee(call).is_some_and(|path| named(path, &ROW_BUILDERS))
    {
        found.at(&VIRTUAL_ROWS, cx, call.span());
    }
}
