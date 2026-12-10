use crate::app::{self, Scene, State};
use crate::{recipes, tokens};
use rune::{App, AppSpec, Waker};
use std::sync::Arc;

pub fn scenes() -> &'static [Scene] {
    app::scenes()
}

// why: every story the playground lists: the recipes', then the test bench and the overlay's stories, which live in `app/ride/` because `recipes/` may not import core.
pub fn story_names() -> impl Iterator<Item = &'static str> {
    recipes::names()
        .chain(app::ride::bench::names())
        .chain(app::ride::names())
}

// why: the test bench's own window: the overlay's state is the window's state, with the app's fonts and nothing else of the app; `--bench` opens it.
pub fn bench_spec() -> AppSpec<app::ride::Overlay> {
    use app::ride::bench;
    AppSpec {
        poll: Some(bench::poll),
        on_key: Some(bench::key),
        min_size: Some(tokens::BENCH_MIN_WINDOW),
        fonts: tokens::FONT_FILES,
        families: (tokens::FONT_UI, tokens::FONT_DATA),
        ..AppSpec::new(bench::TITLE, tokens::BENCH_WINDOW, bench::init, bench::view)
    }
}

pub fn bench_app() -> App<app::ride::Overlay> {
    App::new(bench_spec())
}

// why: the Playground is drawn for a wide window, so a development build's window is left free to be dragged out to one.
pub fn sized(app: App<State>) -> App<State> {
    app
}

pub fn playground(app: App<State>) -> App<State> {
    // why: a story has no setup, so the remote story's Jobs takes its waker from the app's handle to run the story's poll.
    let handle = app.handle();
    let waker: Waker = Arc::new(move || handle.wake());
    let playground = recipes::playground(app::palette, app::playground_dark, &waker);
    let playground = app::ride::playground(app::ride::bench::playground(playground));
    app.playground(playground)
}
