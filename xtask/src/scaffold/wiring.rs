use super::{Names, Refusal, edit::Edit};
use crate::api::app::SCREEN_MACRO;
use crate::whole::screen_list;
use syn::{File, Item, punctuated::Pair, spanned::Spanned};

const MODULES: &str = "one `mod <name>;` line per module";

fn list_shape() -> String {
    format!("a `{SCREEN_MACRO}! {{ Name => name, .. }}` list with a line per screen")
}

pub(super) fn shape(file: &str, expected: &str) -> Refusal {
    Refusal::Shape {
        file: file.into(),
        expected: expected.into(),
    }
}

pub(super) fn parse(path: &str, source: &str) -> Result<File, Refusal> {
    syn::parse_file(source).map_err(|error| shape(path, &format!("Rust that parses ({error})")))
}

pub(super) fn listed(path: &str, file: &File) -> Result<Vec<String>, Refusal> {
    let entries = screen_list(file).ok_or_else(|| shape(path, &list_shape()))?;
    Ok(entries
        .iter()
        .map(|entry| entry.module.to_string())
        .collect())
}

pub(super) fn add_module(path: &str, file: &File, line: &str) -> Result<Vec<Edit>, Refusal> {
    let last = file
        .items
        .iter()
        .filter_map(|item| {
            let Item::Mod(module) = item else {
                return None;
            };
            module.semi.filter(|_| module.content.is_none())
        })
        .next_back()
        .ok_or_else(|| shape(path, MODULES))?;
    Ok(vec![Edit::after(last.span(), format!("\n{line}"))])
}

pub(super) fn add_screen(path: &str, file: &File, names: &Names) -> Result<Vec<Edit>, Refusal> {
    let entries = screen_list(file).ok_or_else(|| shape(path, &list_shape()))?;
    let last = entries
        .pairs()
        .next_back()
        .ok_or_else(|| shape(path, &list_shape()))?;
    let indent = " ".repeat(last.value().route.span().start().column);
    let line = format!("{} => {},", names.camel, names.snake);
    Ok(vec![match last {
        Pair::Punctuated(_, comma) => Edit::after(comma.span(), format!("\n{indent}{line}")),
        Pair::End(entry) => Edit::after(entry.module.span(), format!(",\n{indent}{line}")),
    }])
}
