use crate::api::{
    app::{VIEW, VIEW_TYPES},
    rune::ELEMENT,
};
use crate::layout::Place;
use crate::rule::Code;
use crate::walk::{self, Node, mentions};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet};

// why: syn resolves no names, so the call graph knows a function by its bare name within one file: a call to `header` reaches every `fn header` in the file and nothing in another. Calls inside handler closures are left out, since they run on an event, not while the view is built.
#[derive(Default)]
pub(crate) struct Graph {
    view: BTreeSet<String>,
    rows: BTreeSet<String>,
}

enum Caller {
    Rows,
    Function(String),
    Outside,
}

fn reach(calls: &BTreeMap<String, BTreeSet<String>>, roots: BTreeSet<String>) -> BTreeSet<String> {
    let mut reached = BTreeSet::new();
    let mut pending: Vec<String> = roots.into_iter().collect();
    while let Some(name) = pending.pop() {
        if reached.insert(name.clone())
            && let Some(next) = calls.get(&name)
        {
            pending.extend(next.iter().cloned());
        }
    }
    reached
}

// why: a function is row code when every call to it, its own calls to itself aside, is in a row closure or in row code; growing the set from row closures outward reaches exactly those.
fn row_code(callers: &BTreeMap<String, Vec<Caller>>) -> BTreeSet<String> {
    let mut rows = BTreeSet::new();
    loop {
        let next: BTreeSet<String> = callers
            .iter()
            .filter(|(name, sites)| {
                let mut others = sites
                    .iter()
                    .filter(|site| !matches!(site, Caller::Function(f) if f == *name))
                    .peekable();
                others.peek().is_some()
                    && others.all(|site| match site {
                        Caller::Rows => true,
                        Caller::Function(function) => rows.contains(function),
                        Caller::Outside => false,
                    })
            })
            .map(|(name, _)| name.clone())
            .collect();
        if next == rows {
            return rows;
        }
        rows = next;
    }
}

fn builds_view(signature: &syn::Signature) -> bool {
    let syn::ReturnType::Type(_, output) = &signature.output else {
        return false;
    };
    let mut types = VIEW_TYPES.to_vec();
    types.push(ELEMENT);
    mentions(output.to_token_stream(), &types)
}

impl Graph {
    pub(crate) fn of(file: &syn::File, place: &Place<'_>) -> Graph {
        let mut calls: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut callers: BTreeMap<String, Vec<Caller>> = BTreeMap::new();
        let mut roots = BTreeSet::from([VIEW.to_string()]);
        walk::file(file, place, &Graph::default(), |node, cx| {
            if let Node::Function { signature, .. } = node
                && builds_view(signature)
            {
                roots.insert(signature.ident.to_string());
            }
            let Some(name) = node.callee().filter(|_| cx.code != Code::Handler) else {
                return;
            };
            let caller = match (&cx.function, cx.rows) {
                (_, true) => Caller::Rows,
                (Some(function), false) => Caller::Function(function.clone()),
                (None, false) => Caller::Outside,
            };
            if let Some(function) = &cx.function {
                calls
                    .entry(function.clone())
                    .or_default()
                    .insert(name.clone());
            }
            callers.entry(name).or_default().push(caller);
        });
        Graph {
            view: reach(&calls, roots),
            rows: row_code(&callers),
        }
    }

    pub(crate) fn view(&self, function: &str) -> bool {
        self.view.contains(function)
    }

    pub(crate) fn rows(&self, function: &str) -> bool {
        self.rows.contains(function)
    }
}
