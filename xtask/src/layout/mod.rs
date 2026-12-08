mod area;
mod roots;

pub use area::Area;
pub use roots::{ROOT_SHAPES, roots};

use std::{fs, io, path::Path};

// why: this is the only place that names the app's crates, folders, files and module roles, each once; every rule's scope, description and message and the scaffold build their paths from here. xtask itself is tooling: its own source follows Clippy and rustfmt but not the app's policy.
pub const CRATES: &str = "crates";
pub const TOOLING: &str = "xtask";
pub const APP: &str = "spur-app";
pub const CORE: &str = "spur-core";
pub const PLATFORM: &str = "spur-platform";

const ROLES: [(&str, Role); 3] = [
    (APP, Role::App),
    (CORE, Role::Core),
    (PLATFORM, Role::Platform),
];

pub const SRC: &str = "src";
pub const TESTS: &str = "tests";
pub const MANIFEST: &str = "Cargo.toml";
const BUILD: &str = "build.rs";
const MOD_FILE: &str = "mod.rs";
const TEST_MAIN: &str = "main.rs";
const APP_TEST_TARGET: &str = "app";

pub const APP_JSON: &str = "app.json";
pub const TOOLCHAIN: &str = "rust-toolchain.toml";
pub const MISE: &str = "mise.toml";

pub const SCREENS_MODULE: &str = "screens";
pub const FRAME_MODULE: &str = "app";
pub const UI_MODULE: &str = "ui";
pub const GALLERY_MODULE: &str = "gallery";
pub const RECIPES_MODULE: &str = "recipes";
pub const TOKENS_MODULE: &str = "tokens";
pub const SHARED_MODULES: [&str; 2] = [UI_MODULE, RECIPES_MODULE];
pub const SERVICE: &str = "service";
pub const IO_MODULES: [&str; 2] = [SERVICE, "store"];
pub const PRINTERS: [&str; 2] = ["log.rs", "main.rs"];
pub const METRICS: &str = "metrics.rs";
pub const SUPPORT: &str = "support.rs";
pub const SCREEN_FILES: [&str; 4] = [MOD_FILE, "view.rs", "scenes.rs", "keys.rs"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    App,
    Core,
    Platform,
    Tooling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Source,
    Test,
    Build,
    Tooling,
    Manifest,
    Other,
}

pub fn in_app(parts: &[&str]) -> String {
    let mut path = vec![CRATES, APP, SRC];
    path.extend(parts);
    path.join("/")
}

pub fn screens() -> String {
    in_app(&[SCREENS_MODULE])
}

pub fn screen_list() -> String {
    in_app(&[SCREENS_MODULE, MOD_FILE])
}

pub fn ui() -> String {
    in_app(&[UI_MODULE])
}

pub fn app_tests() -> String {
    [CRATES, APP, TESTS, APP_TEST_TARGET].join("/")
}

pub fn app_tests_main() -> String {
    format!("{}/{TEST_MAIN}", app_tests())
}

pub fn app_manifest() -> String {
    Member::named(APP).manifest()
}

pub struct Member {
    pub dir: String,
    pub role: Option<Role>,
}

fn role_of(name: &str) -> Option<Role> {
    ROLES
        .iter()
        .find(|(folder, _)| *folder == name)
        .map(|(_, role)| *role)
}

pub fn folders() -> [&'static str; 3] {
    ROLES.map(|(folder, _)| folder)
}

pub fn dependencies(role: Role) -> Vec<&'static str> {
    let allowed: &[Role] = match role {
        Role::App => &[Role::Core, Role::Platform],
        Role::Core | Role::Platform | Role::Tooling => &[],
    };
    ROLES
        .iter()
        .filter(|(_, role)| allowed.contains(role))
        .map(|(folder, _)| *folder)
        .collect()
}

impl Member {
    pub fn named(name: &str) -> Member {
        if name == TOOLING {
            return Member {
                dir: TOOLING.into(),
                role: Some(Role::Tooling),
            };
        }
        Member {
            dir: format!("{CRATES}/{name}"),
            role: role_of(name),
        }
    }

    pub fn manifest(&self) -> String {
        format!("{}/{MANIFEST}", self.dir)
    }

    pub fn may_depend_on(&self) -> Vec<String> {
        self.role
            .map(dependencies)
            .unwrap_or_default()
            .iter()
            .map(|folder| format!("../{folder}"))
            .collect()
    }
}

pub fn members(root: &Path) -> io::Result<Vec<Member>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(root.join(CRATES))? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    names.push(TOOLING.into());
    Ok(names.iter().map(|name| Member::named(name)).collect())
}

pub struct Place<'a> {
    pub path: &'a str,
    pub kind: Kind,
    pub role: Option<Role>,
    within: &'a str,
}

impl<'a> Place<'a> {
    pub fn of(path: &'a str) -> Place<'a> {
        let (role, within) = match path.split_once('/') {
            Some((TOOLING, rest)) => (Some(Role::Tooling), Some(rest)),
            Some((CRATES, rest)) => rest
                .split_once('/')
                .map_or((None, None), |(name, rest)| (role_of(name), Some(rest))),
            Some(_) | None => (None, None),
        };
        let Some(within) = within else {
            return Place {
                path,
                kind: Kind::Other,
                role,
                within: "",
            };
        };
        let kind = match within.split_once('/').map_or(within, |(first, _)| first) {
            SRC if role == Some(Role::Tooling) => Kind::Tooling,
            SRC => Kind::Source,
            TESTS => Kind::Test,
            BUILD => Kind::Build,
            MANIFEST => Kind::Manifest,
            _ => Kind::Other,
        };
        Place {
            path,
            kind,
            role,
            within,
        }
    }

    pub fn checked(&self) -> bool {
        matches!(self.kind, Kind::Source | Kind::Test) && self.path.ends_with(".rs")
    }

    pub(crate) fn app_file(&self) -> Option<&'a str> {
        (self.kind == Kind::Source && self.role == Some(Role::App))
            .then(|| self.within.strip_prefix(SRC)?.strip_prefix('/'))
            .flatten()
    }

    pub(crate) fn module(&self) -> Option<Vec<&'a str>> {
        let mut module: Vec<&str> = self
            .app_file()?
            .trim_end_matches(".rs")
            .split('/')
            .collect();
        if matches!(module.last(), Some(&"mod" | &"lib" | &"main")) {
            module.pop();
        }
        Some(module)
    }
}
