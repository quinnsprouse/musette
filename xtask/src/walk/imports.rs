use proc_macro2::Span;
use syn::spanned::Spanned;

pub(crate) struct Import {
    pub(crate) path: Vec<String>,
    pub(crate) alias: Option<syn::Ident>,
    pub(crate) glob: bool,
    pub(crate) span: Span,
}

pub(crate) fn imports(prefix: &[String], tree: &syn::UseTree, found: &mut Vec<Import>) {
    let joined = |ident: &syn::Ident| {
        let mut path = prefix.to_vec();
        path.push(ident.to_string());
        path
    };
    let import = |path, alias, glob, span| Import {
        path,
        alias,
        glob,
        span,
    };
    match tree {
        syn::UseTree::Path(path) => imports(&joined(&path.ident), &path.tree, found),
        syn::UseTree::Group(group) => group
            .items
            .iter()
            .for_each(|item| imports(prefix, item, found)),
        syn::UseTree::Name(name) => {
            found.push(import(joined(&name.ident), None, false, name.span()))
        }
        syn::UseTree::Rename(name) => found.push(import(
            joined(&name.ident),
            Some(name.rename.clone()),
            false,
            name.span(),
        )),
        syn::UseTree::Glob(glob) => found.push(import(prefix.to_vec(), None, true, glob.span())),
    }
}
