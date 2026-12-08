use super::{FolderError, MAX_FILES, Source, sample, service};
use crate::app::{self, Route, Scene};
use std::sync::Arc;

pub(super) const SCENES: &[Scene] = &[
    ("workouts/chosen", chosen),
    ("workouts/none-chosen", none_chosen),
    ("workouts/numbers-only", numbers_only),
    ("workouts/unreadable-file", unreadable_file),
    ("workouts/collapsed", collapsed),
    ("workouts/contrast", contrast),
    ("workouts/full", full),
    ("workouts/empty", empty),
    ("workouts/missing", missing),
    ("workouts/unreadable-folder", unreadable_folder),
    ("workouts/loading", loading),
];

const CHOSEN: &str = "Custom/threshold-5x4.zwo";

fn showing(s: &mut app::State, source: Source) {
    *s = app::State::scene();
    s.route = Route::Workouts;
    service::publish(&mut s.screens.workouts, source);
}

// why: chosen the way a press chooses, so the preference and the selection agree.
fn choose(s: &mut app::State, id: &str) {
    let index = s
        .screens
        .workouts
        .entries()
        .iter()
        .position(|entry| &*entry.id == id);
    if let Some(index) = index {
        service::choose(s, index);
    }
}

fn awkward(s: &mut app::State, id: &str) {
    let mut entries = sample::timed_entries();
    entries.extend(sample::awkward_entries());
    showing(s, Source::Ready(sample::sorted(entries)));
    choose(s, id);
}

fn chosen(s: &mut app::State) {
    none_chosen(s);
    choose(s, CHOSEN);
}

fn none_chosen(s: &mut app::State) {
    showing(s, Source::Ready(sample::entries()));
}

fn numbers_only(s: &mut app::State) {
    awkward(s, "Downloaded/harbour-loop.zwo");
}

fn unreadable_file(s: &mut app::State) {
    awkward(s, "Custom/half-saved.zwo");
}

fn collapsed(s: &mut app::State) {
    chosen(s);
    s.screens.workouts.toggle_sidebar();
}

fn contrast(s: &mut app::State) {
    chosen(s);
    s.increase_contrast = true;
}

fn full(s: &mut app::State) {
    showing(s, Source::Ready(sample::full(MAX_FILES)));
    choose(s, "Custom/workout-002.zwo");
}

fn empty(s: &mut app::State) {
    showing(s, Source::Ready(Arc::from(Vec::new())));
}

fn missing(s: &mut app::State) {
    showing(s, Source::Failed(FolderError::Missing));
}

fn unreadable_folder(s: &mut app::State) {
    showing(s, Source::Failed(FolderError::Unreadable));
}

fn loading(s: &mut app::State) {
    showing(s, Source::Loading);
}
