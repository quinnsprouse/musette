use super::{Failure, Load, service};
use crate::app::{Scene, State};
use std::sync::Arc;

pub const SCENES: &[Scene] = &[
    ("app/update-chip", chip),
    ("app/update-available", available),
    ("app/update-installing", installing),
    ("app/update-checking", checking),
    ("app/update-current", current),
    ("app/update-failed", failed),
];
fn chip(s: &mut State) {
    *s = State::scene();
    s.update.source(Arc::new(Preview));
    s.update.publish(false, service::decode(br#"{"version":"999.0.0","url":"https://example.com/app.zip","notes":"A steadier ride overlay.\n\nNew\nThe pill can sit at the top right of the screen.\nThe journal counts sensor packets that could not be read.\nSettings has its own Overlay section.\n\nImproved\nThe window opens in about half the time.\nThe bar keeps its place when the film changes Space.\nThe menu bar's Position choice is saved like Settings' own.\n\nFixed\nA workout started before Musette opens is followed once Musette opens.\nA workout Musette cannot follow says why in the menu.\nThe heart-rate field keeps what you typed when saving fails.\nKeyboard focus returns to Settings after a dialog closes."}"#));
}
fn available(s: &mut State) {
    chip(s);
    s.update.reveal();
}
fn installing(s: &mut State) {
    available(s);
    s.update.load = Load::Installing;
}
fn checking(s: &mut State) {
    *s = State::scene();
    s.update.source(Arc::new(Preview));
    s.update.load = Load::Checking;
    s.update.open = true;
}
fn current(s: &mut State) {
    *s = State::scene();
    s.update.source(Arc::new(Preview));
    s.update.load = Load::Current;
    s.update.open = true;
}
fn failed(s: &mut State) {
    *s = State::scene();
    s.update.source(Arc::new(Preview));
    s.update.publish(true, Err(Failure::Offline));
    s.update.open = true;
}

struct Preview;
impl service::Transport for Preview {
    fn get(&self, _: &dyn Fn() -> bool) -> Result<Vec<u8>, Failure> {
        Ok(format!(
            r#"{{"version":"{}","url":"https://example.com/app.zip","notes":""}}"#,
            crate::VERSION
        )
        .into_bytes())
    }
    fn open(&self, _: &str) -> Result<(), Failure> {
        Ok(())
    }
}
