use crate::api::app::SCREEN_MACRO;
use crate::files;
use crate::layout::{self, Area, Place, SCREEN_FILES};
use crate::rule::{Found, Rejection, Rule, Scope, code_list};
use crate::walk::imports;
use std::{collections::BTreeMap, error::Error, fs, path::Path};
use syn::{
    File, Ident, Item, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

pub(crate) const SHAPE: Rule = Rule {
    id: "screen-shape",
    rejects: || {
        format!(
            "A screen folder missing any of {}, a line in the `{SCREEN_MACRO}!` list, a test file in `{}` or its `mod` line",
            code_list(&SCREEN_FILES),
            layout::app_tests()
        )
    },
    scope: Scope {
        within: &[Area::Screens],
        except: &[],
    },
    message: || {
        format!(
            "This screen is missing parts the frame or its tests need. Start screens with cargo xtask new screen <name>. It writes every part and registers the screen in the {SCREEN_MACRO}! list in crates/spur-app/src/screens/mod.rs, as crates/spur-app/src/screens/settings/ shows."
        )
    },
    example: &[
        "crates/spur-app/src/screens/mod.rs",
        "crates/spur-app/src/screens/settings/",
    ],
    shows: &["screens!"],
    reason: None,
};

pub struct Screens {
    pub folders: BTreeMap<String, Vec<String>>,
    pub list: String,
    pub tests: Vec<String>,
    pub tests_main: String,
}

pub(crate) struct Listed {
    pub(crate) route: Ident,
    pub(crate) module: Ident,
}

impl Parse for Listed {
    fn parse(input: ParseStream<'_>) -> syn::Result<Listed> {
        let route = input.parse()?;
        input.parse::<Token![=>]>()?;
        let module = input.parse()?;
        Ok(Listed { route, module })
    }
}

pub(crate) fn screen_list(file: &File) -> Option<Punctuated<Listed, Token![,]>> {
    file.items.iter().find_map(|item| {
        let Item::Macro(invocation) = item else {
            return None;
        };
        let mac = &invocation.mac;
        if !mac.path.is_ident(SCREEN_MACRO) {
            return None;
        }
        mac.parse_body_with(Punctuated::parse_terminated).ok()
    })
}

pub(crate) fn modules(file: &File) -> Vec<String> {
    file.items
        .iter()
        .filter_map(|item| {
            let Item::Mod(module) = item else {
                return None;
            };
            module.content.is_none().then(|| module.ident.to_string())
        })
        .collect()
}

// why: a new `mod name;` collides with any module or `use` binding of that name in the same file.
pub(crate) fn bound(file: &File) -> Vec<String> {
    let mut names = modules(file);
    for item in &file.items {
        let Item::Use(used) = item else {
            continue;
        };
        let mut found = Vec::new();
        imports(&[], &used.tree, &mut found);
        for import in found.iter().filter(|import| !import.glob) {
            let mut path = import.path.iter().rev();
            let binding = match (&import.alias, path.next()) {
                (Some(alias), _) => Some(alias.to_string()),
                (None, Some(last)) if last == "self" => path.next().cloned(),
                (None, last) => last.cloned(),
            };
            names.extend(binding);
        }
    }
    names
}

fn listed_modules(source: &str) -> Result<Vec<String>, syn::Error> {
    let file = syn::parse_file(source)?;
    Ok(screen_list(&file)
        .map(|entries| {
            entries
                .iter()
                .map(|entry| entry.module.to_string())
                .collect()
        })
        .unwrap_or_default())
}

impl Screens {
    pub fn read(root: &Path) -> Result<Screens, Box<dyn Error>> {
        let mut folders = BTreeMap::new();
        for entry in fs::read_dir(root.join(layout::screens()))? {
            let path = entry?.path();
            if path.is_dir() {
                let files = fs::read_dir(&path)?
                    .map(|file| file.map(|file| file.file_name().to_string_lossy().into_owned()))
                    .collect::<Result<_, _>>()?;
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned());
                folders.insert(name.unwrap_or_default(), files);
            }
        }
        let prefix = format!("{}/", layout::app_tests());
        let tests = files::sources(root, &layout::app_tests())?
            .into_iter()
            .filter_map(|(path, _)| path.strip_prefix(&prefix).map(str::to_string))
            .collect();
        Ok(Screens {
            folders,
            list: fs::read_to_string(root.join(layout::screen_list()))?,
            tests,
            tests_main: fs::read_to_string(root.join(layout::app_tests_main()))?,
        })
    }
}

fn lacking(
    name: &str,
    files: &[String],
    tests: &[String],
    listed: &[String],
    compiled: &[String],
) -> Vec<String> {
    let screens_folder = layout::screens();
    let mut missing: Vec<String> = SCREEN_FILES
        .iter()
        .filter(|file| !files.iter().any(|present| present == *file))
        .map(|file| format!("{screens_folder}/{name}/{file}"))
        .collect();
    if !listed.iter().any(|listed| listed == name) {
        missing.push(format!(
            "a {name} line in the {SCREEN_MACRO}! list in {}",
            layout::screen_list()
        ));
    }
    let test = [format!("{name}.rs"), format!("{name}/mod.rs")];
    if !tests.iter().any(|path| test.contains(path)) {
        missing.push(format!("{}/{name}.rs", layout::app_tests()));
    }
    if !compiled.iter().any(|module| module == name) {
        missing.push(format!(
            "a `mod {name};` line in {}",
            layout::app_tests_main()
        ));
    }
    missing
}

pub fn screen_errors(screens: &Screens) -> Result<Vec<Rejection>, syn::Error> {
    let listed = listed_modules(&screens.list)?;
    let compiled = modules(&syn::parse_file(&screens.tests_main)?);
    let mut found = Found::default();
    for (name, files) in &screens.folders {
        let missing = lacking(name, files, &screens.tests, &listed, &compiled);
        if !missing.is_empty() {
            let folder = format!("{}/{name}", layout::screens());
            let text = format!("The {name} screen is missing {}", missing.join(", "));
            found.add(&SHAPE, &Place::of(&folder), None, text);
        }
    }
    Ok(found.0)
}
