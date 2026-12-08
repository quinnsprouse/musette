use crate::graph::Graph;
use crate::layout::{Area, Place};
use crate::rule::{Found, Rejection, Rule, Scope};
use crate::walk::{self, Node};
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::BTreeMap;

pub const MIN_DUPLICATE_TOKENS: usize = 30;

pub(crate) const DUPLICATES: Rule = Rule {
    id: "duplicates",
    rejects: || {
        format!(
            "Two functions whose bodies are token-for-token identical and at least {MIN_DUPLICATE_TOKENS} tokens long, unless one is a recipe's and the other is a copy outside `recipes/`"
        )
    },
    scope: Scope {
        within: &[Area::Source],
        except: &[],
    },
    message: || {
        "Two copies of one function body stop matching when one of them changes. Keep one in a module both callers may import: crate::ui for shared controls, a screen's own module, or spur_core. Call it from both places, as crates/spur-app/src/ui/table.rs shares tracked between table_row and header_row. A screen may copy a recipe's function, because recipes are there to be copied.".into()
    },
    example: &["crates/spur-app/src/ui/table.rs"],
    shows: &["tracked", "table_row", "header_row"],
    reason: None,
};

struct Body {
    path: String,
    line: usize,
    name: String,
}

fn count(tokens: TokenStream) -> usize {
    tokens.into_iter().fold(0, |total, tree| match tree {
        TokenTree::Group(group) => total
            .saturating_add(1)
            .saturating_add(count(group.stream())),
        TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => {
            total.saturating_add(1)
        }
    })
}

pub fn duplicate_errors(files: &[(String, String)]) -> Result<Vec<Rejection>, syn::Error> {
    let mut bodies: BTreeMap<String, Vec<Body>> = BTreeMap::new();
    for (path, source) in files {
        let place = Place::of(path);
        walk::file(
            &syn::parse_file(source)?,
            &place,
            &Graph::default(),
            |node, _| {
                let Node::Function {
                    signature, block, ..
                } = node
                else {
                    return;
                };
                let name = &signature.ident;
                let tokens = block.to_token_stream();
                if count(tokens.clone()) >= MIN_DUPLICATE_TOKENS {
                    bodies.entry(tokens.to_string()).or_default().push(Body {
                        path: path.clone(),
                        line: name.span().start().line,
                        name: name.to_string(),
                    });
                }
            },
        );
    }
    let mut found = Found::default();
    for copies in bodies.values() {
        // why: a recipe is there to be copied into a screen, so its bodies are compared only with other recipes'.
        let (recipes, others): (Vec<&Body>, Vec<&Body>) = copies
            .iter()
            .partition(|body| Area::Recipes.covers(&Place::of(&body.path)));
        for group in [recipes, others] {
            let Some((first, rest)) = group.split_first() else {
                continue;
            };
            for copy in rest {
                let text = format!(
                    "{} has the same body as {} in {}:{}",
                    copy.name, first.name, first.path, first.line
                );
                found.add(&DUPLICATES, &Place::of(&copy.path), Some(copy.line), text);
            }
        }
    }
    Ok(found.0)
}
