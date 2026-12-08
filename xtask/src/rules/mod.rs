mod data;
mod errors;
mod escapes;
mod handlers;
mod layering;
mod main_thread;
mod testing;
mod text;
mod theme;

pub use handlers::MAX_HANDLER_STATEMENTS;
pub use text::MAX_LINES;

use crate::graph::Graph;
use crate::layout::Place;
use crate::rule::{Context, Family, Found, Rejection, Rule};
use crate::walk::{self, Node};
use crate::{manifest, whole};

type Check = fn(&Node<'_>, &Context<'_>, &mut Found);

const CHECKS: [Check; 8] = [
    theme::check,
    layering::check,
    main_thread::check,
    handlers::check,
    errors::check,
    data::check,
    escapes::check,
    testing::check,
];

pub static FAMILIES: [Family; 11] = [
    theme::FAMILY,
    layering::FAMILY,
    main_thread::FAMILY,
    handlers::FAMILY,
    errors::FAMILY,
    data::FAMILY,
    escapes::FAMILY,
    text::FAMILY,
    testing::FAMILY,
    whole::FAMILY,
    manifest::FAMILY,
];

pub fn all() -> impl Iterator<Item = &'static Rule> {
    FAMILIES
        .iter()
        .flat_map(|family| family.rules.iter().copied())
}

pub fn check_file(path: &str, source: &str) -> Result<Vec<Rejection>, syn::Error> {
    let place = Place::of(path);
    if !place.checked() {
        return Ok(Vec::new());
    }
    let file = syn::parse_file(source)?;
    let graph = Graph::of(&file, &place);
    let mut found = Found::default();
    walk::file(&file, &place, &graph, |node, cx| {
        for check in CHECKS {
            check(node, cx, &mut found);
        }
    });
    text::check(&place, source, &mut found);
    Ok(found.0)
}
