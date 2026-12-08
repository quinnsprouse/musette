use crate::app;
use rune::{KeyEvent, Tx};

pub(super) fn key(s: &mut app::State, event: &KeyEvent, tx: &mut Tx) -> bool {
    app::back_on_escape(s, event, tx)
}
