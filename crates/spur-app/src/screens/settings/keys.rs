use crate::app;
use rune::{KeyEvent, Tx};

// why: Settings is the home screen and the only one, so Escape has nowhere to go back to; a screen added beside it goes home with `app::back_on_escape`.
pub(super) fn key(_: &mut app::State, _: &KeyEvent, _: &mut Tx) -> bool {
    false
}
