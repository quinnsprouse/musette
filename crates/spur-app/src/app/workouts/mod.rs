mod folder;
mod shipped;
pub mod trainerroad;

pub use folder::{DOWNLOADED, EXTENSION, MAX_FILE_BYTES, MAX_FILES, MAX_FOLDERS};
pub use shipped::{MAX_ARCHIVE_BYTES, MAX_PATCHED_BYTES, MAX_PATCHED_FILES, load_shipped};

use super::Storage;
use super::ride::{
    self, Finder, Names,
    builtin::{Builtin, Places},
};
use crate::{
    jobs::{Jobs, Lost},
    log,
};
use rune::Waker;
use spur_core::workout::Plan;
use std::{path::PathBuf, sync::Arc};

// why: the name these workouts are offered to the overlay under.
pub const ORIGIN: &str = "zwift";

// why: everything the overlay can find a workout in. By name the rider's own files are asked first, then the workouts Zwift ships; only Zwift's answer to the number its log prints.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shelves {
    folder: Names,
    own: shipped::Cached,
    matched: trainerroad::Matched,
}

impl Shelves {
    pub fn folder(&self) -> &Names {
        &self.folder
    }

    pub fn own(&self) -> &Builtin {
        &self.own.workouts
    }
}

impl Finder for Shelves {
    fn find(&self, name: &str) -> Option<Plan> {
        self.folder
            .find(name)
            .or_else(|| self.own().find(name))
            .or_else(|| self.matched.find(name))
    }

    fn find_id(&self, id: &str) -> Option<Plan> {
        self.own().find_id(id)
    }

    fn find_unlisted(&self, name: &str) -> Option<Plan> {
        self.folder
            .find(name)
            .or_else(|| self.own().find_unlisted(name))
            .or_else(|| self.matched.find(name))
    }
}

// why: the workouts the overlay follows, read with no screen of their own. `folder` and `own_places` are named only on a live launch (`ride::workouts_folder`, `ride::builtin_places`) and by tests that make their own; `shelves` is what the last read found, and `read` says whether any read has answered yet.
pub struct State {
    folder: Option<PathBuf>,
    own_places: Option<Places>,
    trainerroad: Option<trainerroad::Places>,
    shelves: Arc<Shelves>,
    read: bool,
    overlay: Option<ride::Handle>,
    loads: Jobs<Shelves>,
}

impl State {
    // why: the first read starts here, before the window's setup, so its answer is usually there by the time the overlay asks for it.
    pub fn new(storage: &Storage, waker: Waker) -> State {
        let mut state = State {
            folder: storage.workouts().map(PathBuf::from),
            own_places: storage.builtin().cloned(),
            trainerroad: storage.trainerroad().cloned(),
            shelves: Arc::default(),
            read: false,
            overlay: None,
            loads: Jobs::new(waker),
        };
        reload(&mut state);
        state
    }

    pub fn on_offer(&self) -> &Shelves {
        &self.shelves
    }

    pub fn is_busy(&self) -> bool {
        self.loads.is_busy()
    }

    // why: a launch that put the overlay up. From here each read's answer is offered to the overlay, and the overlay asks for another read through the window when Zwift launches or starts a workout nothing on offer has. Tests, scenes and measurement runs never call it.
    pub fn live(&mut self, link: &ride::Link) {
        self.overlay = Some(link.overlay.clone());
        let window = link.window.clone();
        let again = move |name: Option<String>| {
            window.update_if(move |s, _| {
                find_workout(&mut s.workouts, name);
                false
            });
        };
        ride::ask_for_workouts_with(&link.overlay, Arc::new(again));
        if self.read {
            self.offer();
        }
    }

    // why: a read that ended without an answer keeps the last workouts on offer, so a ride under way is left alone; they are offered all the same, because the overlay may be holding its first log read for them. Nothing on screen changes, so this never asks for a frame.
    pub fn poll(&mut self) -> bool {
        let Some(((), loaded)) = self.loads.take() else {
            return false;
        };
        match loaded {
            Ok(shelves) => self.shelves = Arc::new(shelves),
            Err(Lost) => log::event("workouts", "the read ended without an answer"),
        }
        self.read = true;
        self.offer();
        false
    }

    fn offer(&self) {
        if let Some(overlay) = &self.overlay {
            let shelves: Arc<dyn Finder> = self.shelves.clone();
            ride::offer_workouts(overlay, ORIGIN, shelves);
        }
    }
}

// why: one read brings both the rider's folder and the workouts Zwift ships, so a folder that is missing or cannot be read still leaves Zwift's own on offer. A read started while another runs supersedes it. With nothing named, as in tests, scenes and checks, nothing is read.
pub fn reload(s: &mut State) {
    find_workout(s, None);
}

pub fn find_workout(s: &mut State, name: Option<String>) {
    if s.folder.is_none() && s.own_places.is_none() && s.trainerroad.is_none() {
        return;
    }
    let places = s.trainerroad.clone();
    let mut matched = if name.is_some() {
        s.shelves.matched.clone()
    } else {
        trainerroad::Matched::default()
    };
    let (root, own_places) = (s.folder.clone(), s.own_places.clone());
    let previous = s.shelves.own.clone();
    s.loads.start((), move |cancel| {
        let own = own_places
            .as_ref()
            .map(|p| previous.refresh(p))
            .unwrap_or_default();
        if cancel.is_cancelled() {
            return None;
        }
        let folder = match &root {
            Some(root) => folder::read(root, cancel)?,
            None => Names::default(),
        };
        if let (Some(places), Some(name)) = (places, name)
            && !cancel.is_cancelled()
            && folder.find(&name).is_none()
            && own.workouts.find_unlisted(&name).is_none()
        {
            matched.add(&places, &name);
        }
        Some(Shelves {
            folder,
            own,
            matched,
        })
    });
}
