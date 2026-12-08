mod keys;
mod scenes;
mod view;

use crate::{
    app::{self, Preferences, Scene, Screen, Storage},
    tokens::Palette,
};
use rune::{Cx, El, KeyEvent, Tx, Waker};

#[derive(Default)]
pub struct State {}

impl Screen for State {
    const TITLE: &'static str = "Scaffold Screen";
    const SCENES: &'static [Scene] = scenes::SCENES;

    fn open(_: &Storage, _: &Preferences, _: &Waker) -> State {
        State::default()
    }

    fn view(app: &app::State, _: &mut Cx<app::State>, p: Palette) -> El {
        view::view(app, p)
    }

    fn key(app: &mut app::State, event: &KeyEvent, tx: &mut Tx) -> bool {
        keys::key(app, event, tx)
    }

    fn poll(&mut self, _: &mut Tx) -> bool {
        false
    }

    fn is_busy(&self) -> bool {
        false
    }
}
