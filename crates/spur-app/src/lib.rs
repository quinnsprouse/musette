#![forbid(unsafe_code)]

include!(concat!(env!("OUT_DIR"), "/identity.rs"));
pub mod app;
#[cfg(feature = "dev")]
mod dev;
pub mod jobs;
pub mod log;
#[cfg(feature = "dev")]
pub mod recipes;
pub mod screens;
pub mod tokens;
pub mod ui;

use app::{State, Storage};
#[cfg(feature = "dev")]
pub use dev::{bench_app, bench_spec, story_names};
use rune::{App, AppSpec, Chrome, ColorScheme};

// why: the shipped app has no scenes, stories or bench: a rider starts it one way, and `dev` (crates/spur-app/Cargo.toml) holds the rest.
#[cfg(not(feature = "dev"))]
mod dev {
    use crate::app::{Scene, State};
    use rune::App;

    pub fn scenes() -> &'static [Scene] {
        &[]
    }

    pub fn playground(app: App<State>) -> App<State> {
        app
    }

    // why: the window is as wide as its board and grows only downward. A development build's window is left free, because its Playground is drawn for a wide one.
    pub fn sized(app: App<State>) -> App<State> {
        app.window_options(rune::WindowOptions {
            max_size: Some(crate::tokens::MAX_WINDOW),
            ..rune::WindowOptions::default()
        })
    }
}

pub fn spec() -> AppSpec<State> {
    AppSpec {
        setup: Some(app::setup),
        poll: Some(app::poll),
        on_key: Some(app::key),
        scenes: dev::scenes(),
        min_size: Some(tokens::MIN_WINDOW),
        fonts: tokens::FONT_FILES,
        families: (tokens::FONT_UI, tokens::FONT_DATA),
        ..AppSpec::new(TITLE, tokens::WINDOW, app::init, app::view)
    }
}

pub fn app(storage: Storage) -> App<State> {
    // why: the window is dark whatever the Mac's appearance, so AppKit draws its lights, menus and caret for a dark window too.
    let app = App::new(spec())
        .init(move || State::new(storage))
        .color_scheme(ColorScheme::Dark)
        .on_focus(app::focused)
        .chrome(Chrome {
            full_size_content: true,
            traffic_lights: Some(screens::settings::TRAFFIC_LIGHTS),
            drag_regions: true,
        });
    app::menu_items().fold(dev::playground(dev::sized(app)), App::menu_item)
}
