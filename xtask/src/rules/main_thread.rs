use crate::api::app::{HANDLER_CALLS, VIEW_TYPES};
use crate::api::rune::{ELEMENT, HANDLER_PREFIX, JOB_REQUESTS, PREFS};
use crate::layout::{Area, IO_MODULES};
use crate::rule::{Code, Context, Except, Family, Found, Rule, Scope, code_either, code_list};
use crate::walk::{Node, starts};
use syn::spanned::Spanned;

const BLOCKING: [&[&str]; 10] = [
    &["std", "fs"],
    &["std", "net"],
    &["std", "process"],
    &["std", "thread"],
    &["std", "sync", "Mutex"],
    &["std", "sync", "RwLock"],
    &["std", "sync", "mpsc"],
    &["futures", "executor"],
    &["tokio"],
    &["async_std", "task", "block_on"],
];

const UNBOUNDED: [&[&str]; 3] = [
    &["async_channel", "unbounded"],
    &["std", "sync", "mpsc", "channel"],
    &["std", "thread", "spawn"],
];

const WAITS: [&str; 3] = ["spawn", "lock", "wait"];

fn render_work() -> impl Iterator<Item = &'static str> {
    JOB_REQUESTS.into_iter().chain(WAITS)
}

fn joined(paths: &[&[&str]]) -> String {
    let paths: Vec<String> = paths.iter().map(|path| path.join("::")).collect();
    code_list(&paths.iter().map(String::as_str).collect::<Vec<_>>())
}

pub(crate) const BLOCKING_IO: Rule = Rule {
    id: "blocking-io",
    rejects: || format!("Paths starting with {}", joined(&BLOCKING)),
    scope: Scope {
        within: &[Area::App],
        except: &[Except {
            area: Area::ScreenIo,
            because: "which run their blocking calls inside a job",
        }],
    },
    message: || {
        let [service, store] = IO_MODULES;
        format!(
            "Blocking work here stalls the window. Move it into the screen's {service} or {store}: {service}.rs, {store}.rs or a module under them. Run it inside a job. A feature with no screen keeps its blocking calls in spur-platform and runs them inside a job too, as crates/spur-app/src/app/workouts/mod.rs does."
        )
    },
    example: &["crates/spur-app/src/app/workouts/mod.rs"],
    shows: &[],
    reason: None,
};

pub(crate) const PREFS_IN_FRAME: Rule = Rule {
    id: "prefs-in-frame",
    rejects: || format!("Paths starting with `{}`", PREFS.join("::")),
    scope: Scope {
        within: &[Area::App],
        except: &[Except {
            area: Area::Frame,
            because: "where settings live",
        }],
    },
    message: || {
        "Prefs holds settings, and this code uses it outside crates/spur-app/src/app/preferences.rs. Read and write preferences through Preferences, as crates/spur-app/src/screens/settings/fields.rs does, and save what people make through the screen's store and write path so a failed save can be shown and retried.".into()
    },
    example: &[
        "crates/spur-app/src/app/preferences.rs",
        "crates/spur-app/src/screens/settings/fields.rs",
    ],
    shows: &[],
    reason: None,
};

pub(crate) const UNBOUNDED_WORK: Rule = Rule {
    id: "unbounded-work",
    rejects: || format!("Paths starting with {}", joined(&UNBOUNDED)),
    scope: Scope {
        within: &[Area::Source],
        except: &[],
    },
    message: || {
        "Unbounded queues and detached threads grow without limit and outlive their screen. Run the work as a job started through crate::jobs::Jobs, by the screen's service or by an app-wide feature, as crates/spur-app/src/app/workouts/mod.rs does.".into()
    },
    example: &["crates/spur-app/src/app/workouts/mod.rs"],
    shows: &["jobs"],
    reason: Some("Clippy's disallowed_methods could ban these calls but not their imports."),
};

pub(crate) const RENDER: Rule = Rule {
    id: "render-work",
    rejects: || {
        let mut types = vec![ELEMENT];
        types.extend(VIEW_TYPES);
        format!(
            "Method calls named {} in view code: `view` functions, functions returning {}, or functions they call in the same file. Excludes closures passed to `{HANDLER_PREFIX}*` methods or to {}, which run on an event",
            code_list(&render_work().collect::<Vec<_>>()),
            code_either(&types),
            code_either(&HANDLER_CALLS)
        )
    },
    scope: Scope {
        within: &[Area::Source],
        except: &[],
    },
    message: || {
        "Work started while building a view runs again on every frame. A view is a function that returns an element or a Sidebar, as those in crates/spur-app/src/ui/shell.rs do. Start work and change state in a handler, such as a closure passed to on_press. Copy the function that builds the band in crates/spur-app/src/screens/settings/view.rs.".into()
    },
    example: &[
        "crates/spur-app/src/screens/settings/view.rs",
        "crates/spur-app/src/ui/shell.rs",
    ],
    shows: &["view", "on_press", "band", "Sidebar"],
    reason: None,
};

pub(crate) const FAMILY: Family = Family {
    name: "Main-thread work",
    rules: &[&BLOCKING_IO, &PREFS_IN_FRAME, &UNBOUNDED_WORK, &RENDER],
};

pub(crate) fn check(node: &Node<'_>, cx: &Context<'_>, found: &mut Found) {
    if let Some((path, span)) = node.path() {
        if BLOCKING.iter().any(|prefix| starts(path, prefix)) {
            found.at(&BLOCKING_IO, cx, span);
        }
        if starts(path, &PREFS) {
            found.at(&PREFS_IN_FRAME, cx, span);
        }
        if UNBOUNDED.iter().any(|prefix| starts(path, prefix)) {
            found.at(&UNBOUNDED_WORK, cx, span);
        }
    }
    if let Node::MethodCall(call) = node
        && cx.code == Code::View
        && render_work().any(|name| call.method == name)
    {
        found.at(&RENDER, cx, call.span());
    }
}
