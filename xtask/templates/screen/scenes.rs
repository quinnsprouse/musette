use crate::app::{self, Route, Scene};

pub(super) const SCENES: &[Scene] = &[("scaffold_screen/empty", empty)];

fn empty(s: &mut app::State) {
    *s = app::State::scene();
    s.route = Route::ScaffoldScreen;
}
