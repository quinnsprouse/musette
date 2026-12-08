use super::{Preferences, Route, State, Storage, Wake, forward};
use crate::screens::Screens;
use std::sync::LazyLock;

pub type Scene = (&'static str, fn(&mut State));

pub fn scenes() -> &'static [Scene] {
    // why: AppSpec::scenes takes a 'static slice, and each screen lists its own; they are joined once.
    static SCENES: LazyLock<Vec<Scene>> = LazyLock::new(|| {
        Route::ALL
            .into_iter()
            .flat_map(Route::scenes)
            .chain(super::update::SCENES)
            .copied()
            .collect()
    });
    &SCENES
}

impl State {
    pub fn scene() -> State {
        let wake = Wake::default();
        let storage = Storage::memory();
        let preferences = Preferences::open(&storage);
        let screens = Screens::scene(&storage, &preferences, &forward(&wake));
        State::with(storage, preferences, screens, wake)
    }
}
