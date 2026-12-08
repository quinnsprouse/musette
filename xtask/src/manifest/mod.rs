mod crates;
mod roots;
mod workspace;

pub use crates::crate_errors;
pub(crate) use crates::dependency_tables;
pub use roots::{declared_roots, role_errors, unsafe_errors};
pub use workspace::{version_errors, workspace_errors};

use crate::layout::{self, APP_JSON, MANIFEST, MISE, TOOLCHAIN};
use crate::rule::{Family, Rejection};
use std::{error::Error, fs, path::Path};

pub const FAMILY: Family = Family {
    name: "Manifests and crate roots",
    rules: &[
        &roots::CRATE_ROLE,
        &crates::CORE_DEPENDENCIES,
        &crates::PATH_DEPENDENCIES,
        &crates::WORKSPACE_VERSIONS,
        &crates::WORKSPACE_LINTS,
        &roots::FORBID_UNSAFE,
        &workspace::TABLE,
        &workspace::EXACT_PINS,
        &workspace::REGISTRY_ONLY,
        &workspace::RUNE_REVISION,
        &workspace::RUNE_TOGETHER,
        &workspace::VERSION_MATCH,
        &workspace::TOOLCHAIN_MATCH,
    ],
};

fn read(root: &Path, path: &str) -> Result<String, Box<dyn Error>> {
    fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}").into())
}

pub fn check(root: &Path) -> Result<Vec<Rejection>, Box<dyn Error>> {
    let workspace = read(root, MANIFEST)?;
    let mut found = workspace_errors(&workspace)?;
    for member in layout::members(root)? {
        let manifest = read(root, &member.manifest())?;
        found.extend(role_errors(&member));
        found.extend(crate_errors(&member, &manifest)?);
        let mut roots = layout::roots(root, &member)?;
        roots.extend(declared_roots(&member, &manifest)?);
        roots.retain(|path| root.join(path).is_file());
        roots.sort();
        roots.dedup();
        for path in roots {
            found.extend(unsafe_errors(&path, &read(root, &path)?)?);
        }
    }
    found.extend(version_errors(
        &workspace,
        &read(root, APP_JSON)?,
        &read(root, TOOLCHAIN)?,
        &read(root, MISE)?,
    )?);
    Ok(found)
}
