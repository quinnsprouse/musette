use crate::files;
use crate::layout::{self, CRATES, Kind, MANIFEST, Place, SRC, TESTS, TOOLING};
use crate::rule::Rejection;
use crate::rules::check_file;
use crate::whole;
use std::{error::Error, fs, path::Path};

fn checked(path: &str, source: &str) -> Result<Vec<Rejection>, Box<dyn Error>> {
    check_file(path, source).map_err(|error| format!("{path}: {error}").into())
}

pub fn check_tree(root: &Path) -> Result<Vec<Rejection>, Box<dyn Error>> {
    let mut found = Vec::new();
    for member in layout::members(root)? {
        for folder in [SRC, TESTS] {
            for (path, source) in files::sources(root, &format!("{}/{folder}", member.dir))? {
                found.extend(checked(&path, &source)?);
            }
        }
    }
    found.extend(whole::check(root)?);
    Ok(found)
}

pub struct Named {
    pub rejections: Vec<Rejection>,
    pub checked: Vec<String>,
    pub not_covered: Vec<(String, String)>,
}

fn coverage(place: &Place<'_>) -> Option<String> {
    match place.kind {
        Kind::Source | Kind::Test if place.checked() => None,
        Kind::Source | Kind::Test => Some("not a Rust file".into()),
        Kind::Tooling | Kind::Build => {
            Some("tooling, which follows Clippy and rustfmt only".into())
        }
        Kind::Manifest => Some(format!("a {MANIFEST}, which cargo xtask check covers")),
        Kind::Other => Some(format!(
            "outside {CRATES}/*/{SRC}, {CRATES}/*/{TESTS} and {TOOLING}/{TESTS}"
        )),
    }
}

pub fn check_files(root: &Path, paths: &[String]) -> Result<Named, Box<dyn Error>> {
    let mut named = Named {
        rejections: Vec::new(),
        checked: Vec::new(),
        not_covered: Vec::new(),
    };
    for given in paths {
        let path = Path::new(given)
            .strip_prefix(root)
            .map_or(given.as_str(), |relative| {
                relative.to_str().unwrap_or(given)
            })
            .trim_start_matches("./");
        if !root.join(path).is_file() {
            return Err(format!("{given}: no such file, so nothing was checked.").into());
        }
        if let Some(reason) = coverage(&Place::of(path)) {
            named.not_covered.push((path.to_string(), reason));
            continue;
        }
        let source = fs::read_to_string(root.join(path))?;
        named.rejections.extend(checked(path, &source)?);
        named.checked.push(path.to_string());
    }
    Ok(named)
}
