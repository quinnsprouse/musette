use crate::api::{app::WINDOW, rune::ELEMENT};
use crate::graph::Graph;
use crate::layout::{Area, Place, UI_MODULE};
use crate::rule::{Except, Found, Rejection, Rule, Scope, code_list};
use crate::walk::{self, Node};
use std::collections::{BTreeMap, BTreeSet};

const PARENT: &str = "super";

pub(crate) const GALLERY: Rule = Rule {
    id: "gallery",
    rejects: || {
        format!(
            "A `pub fn` returning `{ELEMENT}` with no gallery call through a path into `{UI_MODULE}`, such as `{UI_MODULE}::avatar`, or an imported name. Excludes {}, which draw the window itself",
            code_list(&WINDOW)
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
        let [shell, band] = WINDOW;
        format!(
            "A shared control missing from the gallery goes unseen in light and dark. Add it to a section of crates/spur-app/src/ui/gallery/, as crates/spur-app/src/ui/gallery/controls.rs does for buttons. Only {shell} and {band} in crates/spur-app/src/ui/shell.rs are excluded, because a copy inside the page would not work: {band} is the window's drag region beside the traffic lights, and {shell} holds the panel that ui::panel_width measures."
        )
    },
    example: &[
        "crates/spur-app/src/ui/gallery/",
        "crates/spur-app/src/ui/gallery/controls.rs",
        "crates/spur-app/src/ui/shell.rs",
    ],
    shows: &["shell", "title_band"],
    reason: None,
};

fn returns_el(signature: &syn::Signature) -> bool {
    matches!(&signature.output, syn::ReturnType::Type(_, ty)
        if matches!(ty.as_ref(), syn::Type::Path(path)
            if path.path.segments.last().is_some_and(|s| s.ident == ELEMENT)))
}

// why: a path shows a control only through a module that holds controls, so `Appearance::label` is not `ui::label`; a bare name shows one only when the file imports it.
fn shown(
    gallery: &[(String, String)],
    modules: &BTreeSet<String>,
) -> Result<BTreeSet<String>, syn::Error> {
    let mut shown = BTreeSet::new();
    for (path, source) in gallery {
        let place = Place::of(path);
        let mut imported: BTreeMap<String, String> = BTreeMap::new();
        let mut bare: Vec<String> = Vec::new();
        let file = syn::parse_file(source)?;
        walk::file(&file, &place, &Graph::default(), |node, _| {
            if let Node::Import {
                path,
                alias,
                glob: false,
                ..
            } = node
                && let Some(original) = path.last()
            {
                let local = alias.map_or_else(|| original.clone(), ToString::to_string);
                imported.insert(local, original.clone());
            }
            if let Node::ExprPath(expression) = node {
                match walk::segments(&expression.path).as_slice() {
                    [only] => bare.push(only.clone()),
                    [.., module, last] if modules.contains(module) => {
                        shown.insert(last.clone());
                    }
                    _ => {}
                }
            }
        });
        shown.extend(bare.iter().filter_map(|name| imported.get(name)).cloned());
    }
    Ok(shown)
}

fn modules(controls: &[(String, String)]) -> BTreeSet<String> {
    let mut modules = BTreeSet::from([UI_MODULE.to_string(), PARENT.to_string()]);
    for (path, _) in controls {
        if let Some(module) = Place::of(path)
            .module()
            .and_then(|module| module.last().copied())
        {
            modules.insert(module.to_string());
        }
    }
    modules
}

pub fn gallery_errors(
    controls: &[(String, String)],
    gallery: &[(String, String)],
) -> Result<Vec<Rejection>, syn::Error> {
    let shown = shown(gallery, &modules(controls))?;
    let mut found = Found::default();
    for (path, source) in controls {
        let place = Place::of(path);
        for item in syn::parse_file(source)?.items {
            let syn::Item::Fn(function) = item else {
                continue;
            };
            let name = function.sig.ident.to_string();
            if matches!(function.vis, syn::Visibility::Public(_))
                && returns_el(&function.sig)
                && !shown.contains(&name)
                && !WINDOW.contains(&name.as_str())
            {
                let line = function.sig.ident.span().start().line;
                found.add(&GALLERY, &place, Some(line), name);
            }
        }
    }
    Ok(found.0)
}
