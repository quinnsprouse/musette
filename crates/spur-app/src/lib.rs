#![forbid(unsafe_code)]

include!(concat!(env!("OUT_DIR"), "/identity.rs"));
pub mod app;
pub mod jobs;
pub mod log;
pub mod recipes;
pub mod screens;
pub mod tokens;
pub mod ui;

use app::{State, Storage};
use rune::{App, AppSpec, Chrome, Waker};
use std::sync::Arc;

pub fn spec() -> AppSpec<State> {
    AppSpec {
        setup: Some(app::setup),
        poll: Some(app::poll),
        on_key: Some(app::key),
        scenes: app::scenes(),
        min_size: Some(tokens::MIN_WINDOW),
        fonts: tokens::FONT_FILES,
        families: (tokens::FONT_UI, tokens::FONT_DATA),
        ..AppSpec::new(TITLE, tokens::WINDOW, app::init, app::view)
    }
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

pub fn app(storage: Storage) -> App<State> {
    let app = App::new(spec())
        .init(move || State::new(storage))
        .chrome(Chrome {
            full_size_content: true,
            traffic_lights: Some(ui::TRAFFIC_LIGHTS),
            drag_regions: true,
        });
    // why: a story has no setup, so the remote story's Jobs takes its waker from the app's handle to run the story's poll.
    let handle = app.handle();
    let waker: Waker = Arc::new(move || handle.wake());
    let playground = recipes::playground(app::palette, app::playground_dark, &waker);
    let playground = app::ride::playground(app::ride::bench::playground(playground));
    let app = app.playground(playground);
    app::menu_items().fold(app, App::menu_item)
}
