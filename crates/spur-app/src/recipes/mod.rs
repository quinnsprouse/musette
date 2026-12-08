use crate::{
    tokens::{Contrast, Palette, Scheme},
    ui,
};
use rune::{Cx, El, Playground, Waker, col};

pub const TOKENS: &str = "Design/Tokens";

// why: this list is the only place a recipe is registered. Each `"Group/Name" => module` line declares the module and adds its story to the Playground under that name; `(waker)` hands the story the window's waker, which only a story that polls needs.
macro_rules! recipes {
    ($waker:ident; $($name:literal => $module:ident $(($arg:ident))?),+ $(,)?) => {
        $(pub mod $module;)+

        const STORIES: &[&str] = &[$($name),+];

        fn stories<S: 'static>(playground: Playground<S>, $waker: &Waker) -> Playground<S> {
            $(let playground = playground.story($module::story($name $(, $arg.clone())?));)+
            playground
        }
    };
}

recipes! { waker;
    "Recipes/List" => list,
    "Recipes/Form" => form,
    "Recipes/Dialog" => dialog,
    "Recipes/Confirm" => confirm,
    "Recipes/Popup menu" => popup,
    "Recipes/Focus" => focus,
    "Recipes/Remote" => remote(waker),
}

pub fn names() -> impl Iterator<Item = &'static str> {
    std::iter::once(TOKENS).chain(STORIES.iter().copied())
}

// why: the Design/Tokens page draws from the app's own palette rule, Increase Contrast included; `dark` is the app's appearance for Playground::dark.
pub fn playground<S: 'static>(
    palette: fn(&S, bool) -> Palette,
    dark: fn(&S) -> bool,
    waker: &Waker,
) -> Playground<S> {
    let playground = Playground::new()
        .bar(false)
        .dark(dark)
        .page(TOKENS, move |s: &S, cx: &mut Cx<S>| {
            ui::token_gallery::<S>(palette(s, cx.system_dark()))
        });
    stories(playground, waker)
}

// why: Rune hands a story only its own state, not the app's, so a story takes the stage's appearance and can't see Increase Contrast.
fn palette<P>(cx: &Cx<P>) -> Palette {
    Palette::new(Scheme::from_dark(cx.system_dark()), Contrast::Standard)
}

fn stage(p: Palette) -> El {
    col().w_full().h_full().fill(p.panel)
}
