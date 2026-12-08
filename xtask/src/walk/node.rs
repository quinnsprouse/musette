use proc_macro2::{Group, Span, TokenStream, TokenTree};
use syn::{
    Expr, Item, Macro, MacroDelimiter, Token,
    parse::{ParseStream, Parser},
    punctuated::Punctuated,
};

pub(crate) enum Node<'a> {
    Path(&'a [String], Span),
    Import {
        path: &'a [String],
        alias: Option<&'a syn::Ident>,
        glob: bool,
        span: Span,
    },
    ExprPath(&'a syn::ExprPath),
    Call(&'a syn::ExprCall),
    MethodCall(&'a syn::ExprMethodCall),
    Handler(&'a syn::ExprClosure),
    Field(&'a syn::ExprField),
    Macro {
        mac: &'a Macro,
        logged: bool,
    },
    Attribute(&'a syn::Attribute),
    Function {
        signature: &'a syn::Signature,
        attrs: &'a [syn::Attribute],
        block: &'a syn::Block,
    },
    Struct(&'a syn::ExprStruct),
    Float(&'a syn::LitFloat),
    Int(&'a syn::LitInt),
    Cast(&'a syn::ExprCast),
}

impl<'a> Node<'a> {
    pub(crate) fn path(&self) -> Option<(&'a [String], Span)> {
        match self {
            Node::Path(path, span) | Node::Import { path, span, .. } => Some((path, *span)),
            Node::ExprPath(_)
            | Node::Call(_)
            | Node::MethodCall(_)
            | Node::Handler(_)
            | Node::Field(_)
            | Node::Macro { .. }
            | Node::Attribute(_)
            | Node::Function { .. }
            | Node::Struct(_)
            | Node::Float(_)
            | Node::Int(_)
            | Node::Cast(_) => None,
        }
    }

    pub(crate) fn callee(&self) -> Option<String> {
        match self {
            Node::Call(call) => callee(call).and_then(last).map(|ident| ident.to_string()),
            Node::MethodCall(call) => Some(call.method.to_string()),
            Node::Path(..)
            | Node::Import { .. }
            | Node::ExprPath(_)
            | Node::Handler(_)
            | Node::Field(_)
            | Node::Macro { .. }
            | Node::Attribute(_)
            | Node::Function { .. }
            | Node::Struct(_)
            | Node::Float(_)
            | Node::Int(_)
            | Node::Cast(_) => None,
        }
    }
}

pub(crate) fn segments(path: &syn::Path) -> Vec<String> {
    path.segments.iter().map(|s| s.ident.to_string()).collect()
}

pub(crate) fn callee(call: &syn::ExprCall) -> Option<&syn::Path> {
    if let Expr::Path(callee) = call.func.as_ref() {
        Some(&callee.path)
    } else {
        None
    }
}

pub(crate) fn last(path: &syn::Path) -> Option<&syn::Ident> {
    path.segments.last().map(|segment| &segment.ident)
}

pub(crate) fn named(path: &syn::Path, names: &[&str]) -> bool {
    last(path).is_some_and(|ident| names.iter().any(|name| ident == name))
}

pub(crate) fn starts(path: &[String], prefix: &[&str]) -> bool {
    path.len() >= prefix.len() && path.iter().zip(prefix).all(|(a, b)| a == b)
}

pub(crate) fn ends(path: &[String], tail: &[&str]) -> bool {
    path.len() >= tail.len()
        && path
            .iter()
            .rev()
            .zip(tail.iter().rev())
            .all(|(a, b)| a == b)
}

pub(crate) fn mentions(tokens: TokenStream, names: &[&str]) -> bool {
    tokens.into_iter().any(|tree| match tree {
        TokenTree::Ident(ident) => names.iter().any(|name| ident == name),
        TokenTree::Group(group) => mentions(group.stream(), names),
        TokenTree::Punct(_) | TokenTree::Literal(_) => false,
    })
}

// why: syn::visit skips macro bodies, which are only tokens; parse them as a comma list, or as vec!'s `value; count`, so rules see the code inside vec!, format! and assert!.
pub(crate) fn macro_arguments(mac: &Macro) -> Vec<Expr> {
    if let Ok(list) = mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
        return list.into_iter().collect();
    }
    mac.parse_body_with(|input: ParseStream| {
        let value: Expr = input.parse()?;
        input.parse::<Token![;]>()?;
        let count: Expr = input.parse()?;
        Ok(vec![value, count])
    })
    .unwrap_or_default()
}

fn items(tokens: TokenStream) -> Vec<Item> {
    let parse = |input: ParseStream| -> syn::Result<Vec<Item>> {
        let mut items = Vec::new();
        while !input.is_empty() {
            items.push(input.parse()?);
        }
        Ok(items)
    };
    parse.parse2(tokens).unwrap_or_default()
}

fn after_repetition(rest: &[TokenTree]) -> &[TokenTree] {
    let operator =
        |tree: &TokenTree| matches!(tree, TokenTree::Punct(p) if "*+?".contains(p.as_char()));
    match rest {
        [first, more @ ..] if operator(first) => more,
        [_, second, more @ ..] if operator(second) => more,
        _ => rest,
    }
}

// why: a transcriber names its fragments `$name` and repeats `$( .. ),*`, which aren't Rust; reading each `$name` as the plain name and each repetition once leaves code syn can parse.
fn plain(tokens: TokenStream) -> TokenStream {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let mut kept = Vec::new();
    let mut rest = trees.as_slice();
    while let Some((tree, tail)) = rest.split_first() {
        rest = tail;
        match tree {
            TokenTree::Punct(dollar) if dollar.as_char() == '$' => match rest {
                [TokenTree::Group(group), more @ ..] => {
                    kept.extend(plain(group.stream()));
                    rest = after_repetition(more);
                }
                [TokenTree::Ident(name), more @ ..] => {
                    kept.push(TokenTree::Ident(name.clone()));
                    rest = more;
                }
                _ => kept.push(tree.clone()),
            },
            TokenTree::Group(group) => {
                let mut copy = Group::new(group.delimiter(), plain(group.stream()));
                copy.set_span(group.span());
                kept.push(TokenTree::Group(copy));
            }
            TokenTree::Punct(_) | TokenTree::Ident(_) | TokenTree::Literal(_) => {
                kept.push(tree.clone());
            }
        }
    }
    kept.into_iter().collect()
}

// why: a brace-delimited macro body is read as items, and each macro_rules! transcriber (the groups after `=>`) as items once plain, so code the frame keeps in a macro, like the screens! dispatch, is checked like any other.
pub(crate) fn macro_items(mac: &Macro) -> Vec<Item> {
    if mac.path.is_ident("macro_rules") {
        let groups = mac.tokens.clone().into_iter().filter_map(|tree| {
            if let TokenTree::Group(group) = tree {
                Some(group.stream())
            } else {
                None
            }
        });
        return groups
            .skip(1)
            .step_by(2)
            .flat_map(|transcriber| items(plain(transcriber)))
            .collect();
    }
    if matches!(mac.delimiter, MacroDelimiter::Brace(_)) {
        items(mac.tokens.clone())
    } else {
        Vec::new()
    }
}
