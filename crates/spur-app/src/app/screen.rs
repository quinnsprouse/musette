use super::{Action, Preferences, Scene, State, Storage, ride};
use crate::{screens::Route, tokens::Palette};
use rune::{Cx, El, KeyEvent, Tx, Waker};

pub trait Screen: Sized {
    const TITLE: &'static str;
    const SCENES: &'static [Scene] = &[];
    const ACTIONS: &'static [Action] = &[];

    // why: `waker` wakes the window when an answer lands, and a `crate::jobs::Jobs` can only be built from one, so a screen's background work can't miss it.
    fn open(storage: &Storage, preferences: &Preferences, waker: &Waker) -> Self;

    // why: a scene must start from memory with no work in flight, which a screen that loads at open has to build differently.
    fn scene(storage: &Storage, preferences: &Preferences, waker: &Waker) -> Self {
        Self::open(storage, preferences, waker)
    }

    // why: a launch that put the overlay up; `storage` now names Zwift's folder and `overlay` takes what the screen chooses. Tests, scenes and measurement runs never call it.
    fn live(&mut self, _storage: &Storage, _overlay: &ride::Handle) {}

    fn view(app: &State, cx: &mut Cx<State>, p: Palette) -> El;

    fn key(_app: &mut State, _event: &KeyEvent, _tx: &mut Tx) -> bool {
        false
    }

    // why: these two have no default, so a screen with background work can't leave out its answers or its busy check and still compile; a screen without any writes the empty two, as settings does.
    fn poll(&mut self, tx: &mut Tx) -> bool;

    fn is_busy(&self) -> bool;

    fn is_modal(&self) -> bool {
        false
    }
}

pub trait Routed: Screen {
    const ROUTE: Route;
}
