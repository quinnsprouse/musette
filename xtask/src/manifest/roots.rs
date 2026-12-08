use crate::layout::{APP, Area, CORE, CRATES, Member, PLATFORM, Place, ROOT_SHAPES, folders};
use crate::rule::{Except, Found, Rejection, Rule, Scope, code_list, words};
use crate::walk::mentions;
use syn::Meta;
use toml::{Table, Value};

const TARGETS: [&str; 4] = ["bin", "example", "test", "bench"];

pub(crate) const FORBID_UNSAFE: Rule = Rule {
    id: "forbid-unsafe",
    rejects: || {
        format!(
            "A crate root without `#![forbid(unsafe_code)]` among its inner attributes: {}, and any target `path` the manifest names",
            code_list(&ROOT_SHAPES)
        )
    },
    scope: Scope {
        within: &[Area::Members],
        except: &[Except {
            area: Area::Platform,
            because: "the one audited boundary for native calls Rune does not expose, where Clippy requires a `SAFETY:` proof on each unsafe block",
        }],
    },
    message: || {
        "This crate root does not forbid unsafe code. Start it with #![forbid(unsafe_code)], which no inner attribute can override, as crates/spur-app/src/lib.rs does. Unsafe code belongs only in crates/spur-platform, where Clippy requires a SAFETY: proof on each block.".into()
    },
    example: &["crates/spur-platform", "crates/spur-app/src/lib.rs"],
    shows: &["#![forbid(unsafe_code)]"],
    reason: Some(
        "Cargo can't override one inherited lint for one crate. The attribute replaces a workspace-wide unsafe_code level that would require spur-platform to copy every other lint to opt out.",
    ),
};

pub(crate) const CRATE_ROLE: Rule = Rule {
    id: "crate-role",
    rejects: || format!("A folder under `{CRATES}/` that the layout map gives no role"),
    scope: Scope {
        within: &[Area::Crates],
        except: &[],
    },
    message: || {
        format!(
            "This crate has no role. Only the rules common to all crates apply, with none for what its code may do. Give its folder a role in ROLES in xtask/src/layout/mod.rs, as {} have.",
            words(&folders(), "and")
        )
    },
    example: &["xtask/src/layout/mod.rs"],
    shows: &["ROLES", APP, CORE, PLATFORM],
    reason: None,
};

// why: syn::File keeps a file's inner attributes in attrs and an item's outer ones on the item, so only #![forbid] at the root counts here.
pub fn unsafe_errors(path: &str, source: &str) -> Result<Vec<Rejection>, syn::Error> {
    let file = syn::parse_file(source)?;
    let forbidden = file.attrs.iter().any(|attribute| {
        matches!(&attribute.meta, Meta::List(list)
            if list.path.is_ident("forbid") && mentions(list.tokens.clone(), &["unsafe_code"]))
    });
    let mut found = Found::default();
    if !forbidden {
        found.add(&FORBID_UNSAFE, &Place::of(path), Some(1), String::new());
    }
    Ok(found.0)
}

fn path_of(target: &Value) -> Option<&str> {
    target.get("path").and_then(Value::as_str)
}

// why: a target the manifest gives its own `path` is a crate root wherever it lives, so the forbid-unsafe check reads it beside the ones ROOT_SHAPES finds.
pub fn declared_roots(member: &Member, manifest: &str) -> Result<Vec<String>, toml::de::Error> {
    let manifest: Table = toml::from_str(manifest)?;
    let mut paths: Vec<&str> = manifest.get("lib").and_then(path_of).into_iter().collect();
    for kind in TARGETS {
        let targets = manifest.get(kind).and_then(Value::as_array);
        paths.extend(targets.into_iter().flatten().filter_map(path_of));
    }
    let build = manifest
        .get("package")
        .and_then(|package| package.get("build"));
    paths.extend(build.and_then(Value::as_str));
    Ok(paths
        .iter()
        .map(|path| format!("{}/{path}", member.dir))
        .collect())
}

pub fn role_errors(member: &Member) -> Vec<Rejection> {
    let mut found = Found::default();
    if member.role.is_none() {
        found.add(&CRATE_ROLE, &Place::of(&member.dir), None, String::new());
    }
    found.0
}
