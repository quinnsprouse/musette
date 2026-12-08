mod duplicates;
mod gallery;
mod handlers;
mod screens;

pub use duplicates::{MIN_DUPLICATE_TOKENS, duplicate_errors};
pub use gallery::gallery_errors;
pub use handlers::handler_errors;
pub use screens::{Screens, screen_errors};
pub(crate) use screens::{bound, screen_list};

use crate::files::{self, Sources};
use crate::layout::{self, Area, CRATES, Place, SRC};
use crate::rule::{Family, Rejection};
use std::{error::Error, path::Path};

pub const FAMILY: Family = Family {
    name: "Whole tree",
    rules: &[
        &gallery::GALLERY,
        &handlers::HANDLER_CONTROLS,
        &duplicates::DUPLICATES,
        &screens::SHAPE,
    ],
};

pub fn check(root: &Path) -> Result<Vec<Rejection>, Box<dyn Error>> {
    let ui = files::sources(root, &layout::ui())?;
    let gallery: Sources = ui
        .iter()
        .filter(|(path, _)| Area::Gallery.covers(&Place::of(path)))
        .cloned()
        .collect();
    let mut found = gallery_errors(&ui, &gallery)?;
    found.extend(handler_errors(&ui)?);
    found.extend(screen_errors(&Screens::read(root)?)?);
    let mut sources = Vec::new();
    for member in layout::members(root)? {
        if member.dir.starts_with(&format!("{CRATES}/")) {
            sources.extend(files::sources(root, &format!("{}/{SRC}", member.dir))?);
        }
    }
    found.extend(duplicate_errors(&sources)?);
    Ok(found)
}
