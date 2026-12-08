use crate::api::app::CORE_CRATE;
use crate::layout::{Area, CORE, Member, PLATFORM, Place, Role, dependencies};
use crate::rule::{Except, Found, Rejection, Rule, Scope, code_list, words};
use toml::{Table, Value};

const SECTIONS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

const NONE_IN_CORE: Except = Except {
    area: Area::CoreManifest,
    because: "where no dependencies are allowed",
};

pub(crate) const CORE_DEPENDENCIES: Rule = Rule {
    id: "core-dependencies",
    rejects: || "Any dependency, in any section or target table".into(),
    scope: Scope {
        within: &[Area::CoreManifest],
        except: &[],
    },
    message: || {
        format!(
            "This adds a dependency to the core, which must stay deterministic and build alone. Put the integration in an app service and pass {CORE_CRATE} plain values, as crates/spur-app/src/app/ride/workout_file/mod.rs does with roxmltree."
        )
    },
    example: &["crates/spur-app/src/app/ride/workout_file/mod.rs"],
    shows: &["roxmltree"],
    reason: None,
};

pub(crate) const PATH_DEPENDENCIES: Rule = Rule {
    id: "path-dependencies",
    rejects: || {
        format!(
            "A path dependency other than the app's on {}",
            code_list(&dependencies(Role::App))
        )
    },
    scope: Scope {
        within: &[Area::CrateManifests],
        except: &[NONE_IN_CORE],
    },
    message: || {
        format!(
            "This path dependency does not go from the app to the core or platform. Move the shared code into {}, as the dependencies in crates/spur-app/Cargo.toml show.",
            words(&dependencies(Role::App), "or")
        )
    },
    example: &["crates/spur-app/Cargo.toml"],
    shows: &[CORE, PLATFORM],
    reason: None,
};

pub(crate) const WORKSPACE_VERSIONS: Rule = Rule {
    id: "workspace-versions",
    rejects: || "A dependency without a `path` that does not inherit `.workspace = true`".into(),
    scope: Scope {
        within: &[Area::CrateManifests],
        except: &[NONE_IN_CORE],
    },
    message: || {
        "This dependency's version is declared in one crate, so it can differ from the version another crate declares. Declare it once in [workspace.dependencies] and inherit it with .workspace = true, as crates/spur-app/Cargo.toml does.".into()
    },
    example: &["crates/spur-app/Cargo.toml"],
    shows: &[".workspace = true"],
    reason: None,
};

pub(crate) const WORKSPACE_LINTS: Rule = Rule {
    id: "workspace-lints",
    rejects: || "A crate without `[lints] workspace = true`".into(),
    scope: Scope {
        within: &[Area::Manifests],
        except: &[],
    },
    message: || {
        "This crate skips the shared lints in Cargo.toml. Add [lints] workspace = true, as crates/spur-app/Cargo.toml does.".into()
    },
    example: &["Cargo.toml", "crates/spur-app/Cargo.toml"],
    shows: &["[lints]"],
    reason: None,
};

fn sections<'a>(prefix: &str, table: &'a Table) -> Vec<(String, &'a Table)> {
    SECTIONS
        .iter()
        .filter_map(|section| {
            let dependencies = table.get(*section)?.as_table()?;
            Some((format!("{prefix}{section}"), dependencies))
        })
        .collect()
}

pub(crate) fn dependency_tables(manifest: &Table) -> Vec<(String, &Table)> {
    let mut tables = sections("", manifest);
    if let Some(targets) = manifest.get("target").and_then(Value::as_table) {
        for (platform, target) in targets {
            if let Some(target) = target.as_table() {
                tables.extend(sections(&format!("target.'{platform}'."), target));
            }
        }
    }
    tables
}

pub fn crate_errors(member: &Member, manifest: &str) -> Result<Vec<Rejection>, toml::de::Error> {
    let manifest: Table = toml::from_str(manifest)?;
    let path = member.manifest();
    let place = Place::of(&path);
    let allowed = member.may_depend_on();
    let mut found = Found::default();
    for (section, dependencies) in dependency_tables(&manifest) {
        for (name, dependency) in dependencies {
            let at = format!("[{section}] {name}");
            found.add(&CORE_DEPENDENCIES, &place, None, at.clone());
            if let Some(local) = dependency.get("path").and_then(Value::as_str) {
                if !allowed.iter().any(|path| path == local) {
                    found.add(
                        &PATH_DEPENDENCIES,
                        &place,
                        None,
                        format!("{at}, a path to {local}"),
                    );
                }
            } else if dependency.get("workspace").and_then(Value::as_bool) != Some(true) {
                found.add(&WORKSPACE_VERSIONS, &place, None, at);
            }
        }
    }
    let inherits = manifest
        .get("lints")
        .and_then(|lints| lints.get("workspace"))
        .and_then(Value::as_bool)
        == Some(true);
    if !inherits {
        found.add(&WORKSPACE_LINTS, &place, None, String::new());
    }
    Ok(found.0)
}
