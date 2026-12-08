use crate::tokens::{self, Palette};
use rune::{El, col, row};

#[derive(Clone, Copy)]
pub struct Dialog<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub open: bool,
}

// why: rune-kit's `Dialog::fit()` adds no body padding, so the body pads itself to line up with the kit's header, and the actions sit right-aligned beneath it.
pub fn dialog<S: 'static>(
    head: Dialog<'_>,
    body: impl IntoIterator<Item = El>,
    actions: impl IntoIterator<Item = El>,
    close: impl Fn(&mut S) + Clone + 'static,
    p: Palette,
    layers: &mut Vec<El>,
) {
    let body = col()
        .w_full()
        .px(tokens::SPACE_XXL)
        .pb(tokens::SPACE_XXL)
        .gap(tokens::SPACE_XL)
        .children(body)
        .child(row().justify_end().gap(tokens::SPACE_M).children(actions));
    let kit = rune_kit::Dialog::new(head.key, head.title)
        .open(head.open)
        .width(tokens::DIALOG)
        .fit()
        .on_close(close);
    let kit = match head.description {
        Some(description) => kit.description(description),
        None => kit,
    };
    kit.child(body).build(&tokens::kit(p), layers);
}
