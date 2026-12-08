use crate::api::app::HANDLER_CALLS;
use crate::layout::{self, Area, Place, UI_MODULE};
use crate::rule::{Except, Found, Rejection, Rule, Scope, code_list, words};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::BTreeSet;
use syn::{
    FnArg, GenericParam, Generics, ImplItem, Item, Signature, Type, Visibility, WherePredicate,
};

const FN_TRAITS: [&str; 3] = ["Fn", "FnMut", "FnOnce"];

pub(crate) const HANDLER_CONTROLS: Rule = Rule {
    id: "handler-controls",
    rejects: || {
        format!(
            "A public function or method in `{UI_MODULE}/` that takes a handler, a parameter bound by `Fn(&mut S, ..)`, `FnMut` or `FnOnce`, but has no name in this list: {}. Also, a listed name with no such function",
            code_list(&HANDLER_CALLS)
        )
    },
    scope: Scope {
        within: &[Area::Ui],
        except: &[Except {
            area: Area::Gallery,
            because: "the page that shows the shared controls",
        }],
    },
    message: || {
        format!(
            "The linter's list of ui handler functions is out of date. The linter finds a handler closure by the ui function it is passed to, so a closure passed to an unlisted function is not checked by handler-size and can be checked as view code. Match HANDLER_CALLS in xtask/src/api/app.rs to the ui functions that take a handler. It now lists {}, as crates/spur-app/src/ui/mod.rs exports them.",
            words(&HANDLER_CALLS, "and")
        )
    },
    example: &["xtask/src/api/app.rs", "crates/spur-app/src/ui/mod.rs"],
    shows: &HANDLER_CALLS,
    reason: None,
};

fn starts_with_mut(tokens: TokenStream) -> bool {
    let trees: Vec<TokenTree> = tokens.into_iter().take(4).collect();
    match trees.as_slice() {
        [TokenTree::Punct(and), TokenTree::Ident(word), ..] => {
            and.as_char() == '&' && word == "mut"
        }
        [
            TokenTree::Punct(and),
            TokenTree::Punct(tick),
            TokenTree::Ident(_),
            TokenTree::Ident(word),
        ] => and.as_char() == '&' && tick.as_char() == '\'' && word == "mut",
        _ => false,
    }
}

// why: a handler is a closure whose first parameter is the state it changes, `&mut S`, under any of the Fn traits.
fn handler_bound(tokens: TokenStream) -> bool {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    trees.windows(2).any(|pair| {
        matches!(pair, [TokenTree::Ident(name), TokenTree::Group(group)]
            if FN_TRAITS.iter().any(|t| name == t)
                && group.delimiter() == Delimiter::Parenthesis
                && starts_with_mut(group.stream()))
    }) || trees
        .iter()
        .any(|tree| matches!(tree, TokenTree::Group(group) if handler_bound(group.stream())))
}

fn bounds(generics: &Generics, name: &syn::Ident) -> TokenStream {
    let mut tokens = TokenStream::new();
    for param in &generics.params {
        if let GenericParam::Type(param) = param
            && param.ident == *name
        {
            tokens.extend(param.bounds.to_token_stream());
        }
    }
    for predicate in generics
        .where_clause
        .iter()
        .flat_map(|clause| &clause.predicates)
    {
        if let WherePredicate::Type(predicate) = predicate
            && matches!(&predicate.bounded_ty, Type::Path(path) if path.path.is_ident(name))
        {
            tokens.extend(predicate.bounds.to_token_stream());
        }
    }
    tokens
}

fn takes_handler(signature: &Signature) -> bool {
    signature.inputs.iter().any(|input| {
        let FnArg::Typed(argument) = input else {
            return false;
        };
        let mut tokens = argument.ty.to_token_stream();
        if let Type::Path(path) = argument.ty.as_ref()
            && let Some(name) = path.path.get_ident()
        {
            tokens.extend(bounds(&signature.generics, name));
        }
        handler_bound(tokens)
    })
}

fn handler_functions(file: &syn::File) -> Vec<&syn::Ident> {
    let public = |vis: &Visibility| matches!(vis, Visibility::Public(_));
    let mut found = Vec::new();
    for item in &file.items {
        if let Item::Fn(function) = item
            && public(&function.vis)
            && takes_handler(&function.sig)
        {
            found.push(&function.sig.ident);
        }
        if let Item::Impl(block) = item {
            for member in &block.items {
                if let ImplItem::Fn(method) = member
                    && public(&method.vis)
                    && takes_handler(&method.sig)
                {
                    found.push(&method.sig.ident);
                }
            }
        }
    }
    found
}

pub fn handler_errors(ui: &[(String, String)]) -> Result<Vec<Rejection>, syn::Error> {
    let mut found = Found::default();
    let mut known = BTreeSet::new();
    for (path, source) in ui {
        let place = Place::of(path);
        if !HANDLER_CONTROLS.scope.covers(&place) {
            continue;
        }
        for name in handler_functions(&syn::parse_file(source)?) {
            let line = Some(name.span().start().line);
            let name = name.to_string();
            if HANDLER_CALLS.contains(&name.as_str()) {
                known.insert(name);
            } else {
                found.add(
                    &HANDLER_CONTROLS,
                    &place,
                    line,
                    format!("{name} takes a handler"),
                );
            }
        }
    }
    let folder = layout::ui();
    for name in HANDLER_CALLS.iter().filter(|name| !known.contains(**name)) {
        let text = format!("{name} is listed, but no ui function with that name takes a handler");
        found.add(&HANDLER_CONTROLS, &Place::of(&folder), None, text);
    }
    Ok(found.0)
}
