mod folder;

pub use folder::{DOWNLOADED, EXTENSION, MAX_FILE_BYTES, MAX_FILES, MAX_FOLDERS};

use super::{CHOSEN, Entry, FolderError, Source, State, list, row_key, source};
use crate::{
    app::{self, ride},
    jobs::Lost,
    log, ui,
};
use rune::Tx;
use std::sync::Arc;

pub(super) struct Background(());

pub fn poll(s: &mut State, tx: &mut Tx) -> bool {
    let Some(((), loaded)) = s.loads.take() else {
        return false;
    };
    let source = match loaded {
        Ok(Ok(entries)) => Source::Ready(Arc::from(entries)),
        Ok(Err(error)) => Source::Failed(error),
        Err(Lost) => {
            log::event("workouts", "the folder read ended without an answer");
            Source::Failed(FolderError::Unreadable)
        }
    };
    publish(s, source);
    reveal(s, tx);
    tx.instant();
    true
}

// why: the name this screen offers its workouts to the overlay under.
pub const FOLDER: &str = "zwift-folder";

// why: the one place the list changes. The overlay is told when the remembered workout's plan differs from what it has, which is how a launch hands it the saved choice, and then given the list to find the workout Zwift names in. The choice goes first, so a name nothing matches finds it already there.
pub(super) fn publish(s: &mut State, source: Source) {
    s.source = source;
    if matches!(s.source, Source::Ready(_)) {
        send(s, ride::Picked::Earlier);
        offer(s);
    }
}

fn offer(s: &State) {
    if let Some(overlay) = &s.overlay {
        let names = source::names(s.entries());
        ride::offer_workouts(overlay, FOLDER, Arc::new(names));
    }
}

// why: a choice the rider makes now is always sent, even when it is the plan last sent, because it takes the lead back from the workout Zwift named.
fn send(s: &mut State, picked: ride::Picked) {
    let plan = s.chosen_entry().map(Entry::plan).unwrap_or_default();
    let Some(overlay) = &s.overlay else {
        return;
    };
    if picked == ride::Picked::Now || plan != s.sent {
        ride::choose_plan(overlay, plan.clone(), picked);
        s.sent = plan;
    }
}

fn reveal(s: &State, tx: &mut Tx) {
    match s.chosen_index() {
        Some(index) => tx.scroll_into_view(row_key(index)),
        None => ui::scroll_to_top(tx, list::TABLE),
    }
}

// why: with no folder named, as in tests and scenes, there is nothing to read and the screen says so.
pub fn reload(s: &mut State) {
    let Some(root) = s.folder.clone() else {
        s.loads.cancel();
        publish(s, Source::Failed(FolderError::Missing));
        return;
    };
    publish(s, Source::Loading);
    s.loads.start((), move |cancel| {
        folder::read(&root, cancel, &Background(()))
    });
}

// why: choosing a row makes it what the overlay follows, over the workout Zwift named, and remembers it; an unreadable file is chosen too, so its reason shows, and the overlay is told there is nothing chosen to follow.
pub fn choose(s: &mut app::State, index: usize) {
    let workouts = &mut s.screens.workouts;
    let Some(id) = workouts.entry(index).map(|entry| Arc::clone(&entry.id)) else {
        return;
    };
    workouts.chosen = Some(Arc::clone(&id));
    send(workouts, ride::Picked::Now);
    s.preferences.set(CHOSEN, Some(id.to_string()));
}

pub fn clear(s: &mut app::State) {
    let workouts = &mut s.screens.workouts;
    workouts.chosen = None;
    send(workouts, ride::Picked::Now);
    s.preferences.set(CHOSEN, None);
}
