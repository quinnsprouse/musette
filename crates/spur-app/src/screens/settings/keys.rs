use crate::app;
use rune::{Key, KeyEvent, Tx};

// why: Settings is the home screen and the only one, so Escape has nowhere to go back to; all it does is put away the update card when one is showing. A screen added beside it goes home with `app::back_on_escape`.
pub(super) fn key(s: &mut app::State, event: &KeyEvent, _: &mut Tx) -> bool {
    if event.key != Key::Escape || !s.update.open {
        return false;
    }
    s.update.close();
    true
}
