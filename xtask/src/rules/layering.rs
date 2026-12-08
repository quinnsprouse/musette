use crate::api::app::{CORE_CRATE, CORE_MACRO, SCREENS_FIELD};
use crate::layout::{Area, FRAME_MODULE, SCREENS_MODULE, SHARED_MODULES};
use crate::rule::{Context, Family, Found, Rule, Scope, words};
use crate::walk::Node;
use syn::{Expr, Member, spanned::Spanned};

pub(crate) const SHARED_IMPORTS: Rule = Rule {
    id: "shared-imports",
    rejects: || {
        format!(
            "Paths into `{SCREENS_MODULE}`, `{FRAME_MODULE}` or `{CORE_CRATE}`, through `crate::`, `self::` or `super::`, except the `{CORE_CRATE}::{CORE_MACRO}!` macro"
        )
    },
    scope: Scope {
        within: &[Area::Shared],
        except: &[],
    },
    message: || {
        format!(
            "This file is reusable code, as everything in {} is, and it imports a screen, the app frame or a {CORE_CRATE} domain type. Take plain values such as text, numbers, El and handlers as parameters instead, as crates/spur-app/src/ui/table.rs does. The one exception is {CORE_CRATE}::{CORE_MACRO}!, as crates/spur-app/src/recipes/form.rs shows.",
            words(&SHARED_MODULES, "and")
        )
    },
    example: &[
        "crates/spur-app/src/ui/table.rs",
        "crates/spur-app/src/recipes/form.rs",
    ],
    shows: &["spur_core::listed!"],
    reason: None,
};

pub(crate) const SCREEN_IMPORTS: Rule = Rule {
    id: "screen-imports",
    rejects: || {
        format!(
            "Paths into another screen, through `crate::`, `self::` or any number of `super::`, and a field of `.{SCREENS_FIELD}` other than the screen's own"
        )
    },
    scope: Scope {
        within: &[Area::Screens],
        except: &[],
    },
    message: || {
        format!(
            "This screen imports another screen or reads its state through s.{SCREENS_FIELD}. Move what both screens need into crate::{FRAME_MODULE}, as crates/spur-app/src/app/preferences.rs does with Appearance and Position. Only the frame, in crates/spur-app/src/app/mod.rs, reads every screen's state."
        )
    },
    example: &[
        "crates/spur-app/src/app/mod.rs",
        "crates/spur-app/src/app/preferences.rs",
    ],
    shows: &["s.screens", "Appearance", "Position"],
    reason: None,
};

pub(crate) const STD_GLOB: Rule = Rule {
    id: "std-glob",
    rejects: || "Glob imports from `std`".into(),
    scope: Scope {
        within: &[Area::Source],
        except: &[],
    },
    message: || {
        "A glob import from std hides names from the boundary checks. Import each name explicitly, as crates/spur-app/src/screens/workouts/service/folder.rs does.".into()
    },
    example: &["crates/spur-app/src/screens/workouts/service/folder.rs"],
    shows: &[],
    reason: Some(
        "Clippy's wildcard_imports would ban every glob. This rule bans only std's, whose names the boundary rules match.",
    ),
};

pub(crate) const FAMILY: Family = Family {
    name: "Layering",
    rules: &[&SHARED_IMPORTS, &SCREEN_IMPORTS, &STD_GLOB],
};

fn resolve(module: Option<&[&str]>, path: &[String]) -> Option<Vec<String>> {
    let mut segments = path.iter().map(String::as_str).peekable();
    let mut resolved: Vec<String> = match *segments.peek()? {
        "crate" => Vec::new(),
        "self" | "super" => module?.iter().map(|s| s.to_string()).collect(),
        _ => return None,
    };
    if segments.peek() != Some(&"super") {
        segments.next();
    }
    while segments.peek() == Some(&"super") {
        segments.next();
        resolved.pop();
    }
    resolved.extend(segments.map(str::to_string));
    Some(resolved)
}

fn first_is(path: &[String], name: &str) -> bool {
    path.first().is_some_and(|first| first == name)
}

fn is_named(member: &Member, name: &str) -> bool {
    matches!(member, Member::Named(ident) if ident == name)
}

fn other_screen(field: &syn::ExprField, own: &str) -> bool {
    matches!(field.base.as_ref(), Expr::Field(base) if is_named(&base.member, SCREENS_FIELD))
        && !is_named(&field.member, own)
}

pub(crate) fn check(node: &Node<'_>, cx: &Context<'_>, found: &mut Found) {
    let module = cx.place.module();
    let own = match module.as_deref() {
        Some([screens, own, ..]) if *screens == SCREENS_MODULE => Some(*own),
        Some(_) | None => None,
    };
    if let Node::Field(field) = node
        && own.is_some_and(|own| other_screen(field, own))
    {
        found.at(&SCREEN_IMPORTS, cx, field.span());
    }
    let Some((path, span)) = node.path() else {
        return;
    };
    if let Node::Import { glob: true, .. } = node
        && first_is(path, "std")
    {
        found.at(&STD_GLOB, cx, span);
    }
    let target = resolve(module.as_deref(), path).unwrap_or_default();
    let domain = first_is(path, CORE_CRATE) && path != [CORE_CRATE, CORE_MACRO];
    if first_is(&target, SCREENS_MODULE) || first_is(&target, FRAME_MODULE) || domain {
        found.at(&SHARED_IMPORTS, cx, span);
    }
    if let Some(own) = own
        && first_is(&target, SCREENS_MODULE)
        && target.get(1).is_some_and(|other| other != own)
    {
        found.at(&SCREEN_IMPORTS, cx, span);
    }
}
