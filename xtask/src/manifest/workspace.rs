use crate::layout::{APP_JSON, Area, MANIFEST, MISE, Place, TOOLCHAIN};
use crate::rule::{Found, Rejection, Rule, Scope};
use toml::{Table, Value};

const RUNE: [&str; 2] = ["rune", "rune-kit"];
const REVISION: usize = 40;

const WORKSPACE: Scope = Scope {
    within: &[Area::File(MANIFEST)],
    except: &[],
};

pub(crate) const TABLE: Rule = Rule {
    id: "workspace-table",
    rejects: || "A `Cargo.toml` without `[workspace.dependencies]`".into(),
    scope: WORKSPACE,
    message: || {
        "Without [workspace.dependencies], versions cannot be pinned in one place. Restore the table and declare each third-party version there, as docs/agents/ARCHITECTURE.md describes under Adding a client crate.".into()
    },
    example: &["docs/agents/ARCHITECTURE.md"],
    shows: &["Adding a client crate"],
    reason: None,
};

pub(crate) const RUNE_REVISION: Rule = Rule {
    id: "rune-revision",
    rejects: || format!("`rune` or `rune-kit` without a full {REVISION}-character `rev`"),
    scope: WORKSPACE,
    message: || {
        "A Rune pin without a full revision can make builds non-reproducible. Give rune and rune-kit the same full-length rev in Cargo.toml. To move the pin after that, use cargo xtask rune <revision>, which runs scripts/rune.mjs.".into()
    },
    example: &["scripts/rune.mjs"],
    shows: &[],
    reason: Some(
        "cargo-deny's sources check allows no Git repository except Rune's. It has no revision rule.",
    ),
};

pub(crate) const RUNE_TOGETHER: Rule = Rule {
    id: "rune-together",
    rejects: || {
        "`rune`, `rune-kit` and a crate patched from Rune's repository at different revisions"
            .into()
    },
    scope: WORKSPACE,
    message: || {
        "rune, rune-kit and the crates patched from Rune's repository must come from one revision, or they disagree about their types. Give each the same full-length rev in Cargo.toml. To move the pin after that, use cargo xtask rune <revision>, which runs scripts/rune.mjs.".into()
    },
    example: &["scripts/rune.mjs"],
    shows: &[],
    reason: None,
};

pub(crate) const EXACT_PINS: Rule = Rule {
    id: "exact-pins",
    rejects: || "A workspace dependency whose version does not start with `=`".into(),
    scope: WORKSPACE,
    message: || {
        "A version without = lets Cargo pick a different release on another machine. Pin the exact version with = and commit Cargo.lock, as the other entries under [workspace.dependencies] in Cargo.toml do.".into()
    },
    example: &["Cargo.toml"],
    shows: &["[workspace.dependencies]"],
    reason: Some("cargo-deny bans only wildcard versions. This rule requires an exact one."),
};

pub(crate) const REGISTRY_ONLY: Rule = Rule {
    id: "registry-only",
    rejects: || "A workspace dependency with a `path`".into(),
    scope: WORKSPACE,
    message: || {
        "This workspace dependency uses a path instead of the registry. Declare a local crate by path in the crate that uses it, as crates/spur-app/Cargo.toml does with spur-core.".into()
    },
    example: &["crates/spur-app/Cargo.toml"],
    shows: &["spur-core"],
    reason: Some(
        "cargo-deny's sources check rejects every Git source but Rune's. It has no rule for paths.",
    ),
};

pub(crate) const VERSION_MATCH: Rule = Rule {
    id: "version-match",
    rejects: || format!("Different versions in `{APP_JSON}` and `[workspace.package]`"),
    scope: Scope {
        within: &[Area::File(APP_JSON)],
        except: &[],
    },
    message: || {
        "When app.json and the Cargo workspace name different versions, the bundle reports the wrong one. Set the same version in app.json and under [workspace.package] in Cargo.toml.".into()
    },
    example: &["app.json", "Cargo.toml"],
    shows: &["version"],
    reason: None,
};

pub(crate) const TOOLCHAIN_MATCH: Rule = Rule {
    id: "toolchain-match",
    rejects: || format!("A `{TOOLCHAIN}` channel that differs from the Rust version in `{MISE}`"),
    scope: Scope {
        within: &[Area::File(TOOLCHAIN)],
        except: &[],
    },
    message: || {
        "When rust-toolchain.toml and mise.toml name different Rust toolchains, builds differ by tool. Set the same version in rust-toolchain.toml and mise.toml.".into()
    },
    example: &["rust-toolchain.toml", "mise.toml"],
    shows: &["rust"],
    reason: None,
};

fn version(dependency: &Value) -> Option<&str> {
    dependency
        .as_str()
        .or_else(|| dependency.get("version").and_then(Value::as_str))
}

fn git(dependency: &Value) -> Option<&str> {
    dependency.get("git").and_then(Value::as_str)
}

pub fn workspace_errors(manifest: &str) -> Result<Vec<Rejection>, toml::de::Error> {
    let manifest: Table = toml::from_str(manifest)?;
    let place = Place::of(MANIFEST);
    let mut found = Found::default();
    let Some(dependencies) = manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(Value::as_table)
    else {
        found.add(&TABLE, &place, None, String::new());
        return Ok(found.0);
    };
    let rune = dependencies.get(RUNE[0]).and_then(git);
    // why: Rune builds with its own copies of some crates, which the workspace repeats under [patch]; one from another revision is a different Rune.
    let patched = manifest
        .get("patch")
        .and_then(Value::as_table)
        .into_iter()
        .flat_map(|registries| registries.values().filter_map(Value::as_table))
        .flat_map(Table::values)
        .filter(|patch| rune.is_some() && git(patch) == rune);
    let mut revisions: Vec<&str> = patched
        .map(|patch| patch.get("rev").and_then(Value::as_str).unwrap_or(""))
        .collect();
    for (name, dependency) in dependencies {
        if RUNE.contains(&name.as_str()) {
            let revision = dependency.get("rev").and_then(Value::as_str).unwrap_or("");
            if revision.len() != REVISION || !revision.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                found.add(&RUNE_REVISION, &place, None, name.clone());
            }
            revisions.push(revision);
            continue;
        }
        if !version(dependency).is_some_and(|version| version.starts_with('=')) {
            found.add(&EXACT_PINS, &place, None, name.clone());
        }
        if dependency.get("path").is_some() {
            found.add(&REGISTRY_ONLY, &place, None, name.clone());
        }
    }
    if revisions
        .first()
        .is_some_and(|first| revisions.iter().any(|revision| revision != first))
    {
        found.add(&RUNE_TOGETHER, &place, None, String::new());
    }
    Ok(found.0)
}

fn lookup<'a>(table: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .try_fold(table, |value, key| value.get(key))?
        .as_str()
}

pub fn version_errors(
    workspace: &str,
    app: &str,
    toolchain: &str,
    mise: &str,
) -> Result<Vec<Rejection>, Box<dyn std::error::Error>> {
    let workspace: Value = toml::from_str(workspace)?;
    let app: serde_json::Value = serde_json::from_str(app)?;
    let toolchain: Value = toml::from_str(toolchain)?;
    let mise: Value = toml::from_str(mise)?;
    let mut found = Found::default();
    let package = lookup(&workspace, &["workspace", "package", "version"]);
    if app.get("version").and_then(serde_json::Value::as_str) != package {
        found.add(&VERSION_MATCH, &Place::of(APP_JSON), None, String::new());
    }
    if lookup(&toolchain, &["toolchain", "channel"]) != lookup(&mise, &["tools", "rust"]) {
        found.add(&TOOLCHAIN_MATCH, &Place::of(TOOLCHAIN), None, String::new());
    }
    Ok(found.0)
}
