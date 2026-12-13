use super::library::{Finder, name_key};
use super::workout_file::{decode, label};
use spur_core::workout::{NumbersOnlyReason, Plan};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

// why: where Zwift keeps its own workouts, under the home folder. Seen with Zwift 1.126: one packed archive of about 2,500 files, and in its cache the few workout files it has downloaded since the archive was made, as plain text under names that say nothing.
pub const ARCHIVE: &str = "Library/Application Support/Zwift/assets/Workouts/workouts.wad";
pub const PATCHED: &str = "Library/Caches/Zwift/patcher/assets";

// why: Zwift 1.126 packs about 1,900 cycling workouts; this leaves room to grow and bounds what is kept.
pub const MAX_WORKOUTS: usize = 10_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    pub archive: PathBuf,
    pub patched: PathBuf,
}

pub fn places(home: &Path) -> Places {
    Places {
        archive: home.join(ARCHIVE),
        patched: home.join(PATCHED),
    }
}

// why: Zwift's own cycling workouts as the overlay finds them: by the number Zwift's log prints when one starts, which no two share, and by name for a log that gives only that. Several share a name, so the number is the one to trust. A workout with a block Musette does not read is kept as numbers only, so the overlay can say so by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Builtin {
    ids: BTreeMap<String, Plan>,
    names: BTreeMap<String, Named>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Named {
    plan: Plan,
    numbered: bool,
}

impl Builtin {
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    // why: one file's text, kept if it is a cycling workout. Of two files with one number the first is kept, and the reader adds the cache first, so a downloaded copy replaces the archive's. Of two with one name, one that can be timed is kept over one that cannot.
    pub fn add(&mut self, text: &[u8]) {
        const ROOT: &[u8] = b"<workout_file";
        let is_workout = text.windows(ROOT.len()).any(|window| window == ROOT);
        if !is_workout || self.ids.len() >= MAX_WORKOUTS {
            return;
        }
        let Ok(text) = std::str::from_utf8(text) else {
            return;
        };
        let read = decode(text)
            .ok()
            .map(|file| (file.plan, file.ids.legacy_id_hash));
        let unread = || {
            let (name, id) = label(text)?;
            let reason = NumbersOnlyReason::Unsupported;
            Some((Plan::NumbersOnly { name, reason }, id))
        };
        let Some((plan, id)) = read.or_else(unread) else {
            return;
        };
        let name = match &plan {
            Plan::Timed(workout) => Arc::clone(workout.name()),
            Plan::NumbersOnly { name, .. } => Arc::clone(name),
            Plan::None => return,
        };
        let numbered = id.is_some();
        if let Some(id) = id {
            self.ids
                .entry(id.to_string())
                .or_insert_with(|| plan.clone());
        }
        let candidate = Named { plan, numbered };
        self.names
            .entry(name_key(&name))
            .and_modify(|held| {
                if candidate.plan.workout().is_some() && held.plan.workout().is_none() {
                    *held = candidate.clone();
                }
            })
            .or_insert(candidate);
    }
}

impl Finder for Builtin {
    fn find(&self, name: &str) -> Option<Plan> {
        self.names
            .get(&name_key(name))
            .map(|held| held.plan.clone())
    }

    fn find_unlisted(&self, name: &str) -> Option<Plan> {
        self.names
            .get(&name_key(name))
            .filter(|held| !held.numbered)
            .map(|held| held.plan.clone())
    }

    fn find_id(&self, id: &str) -> Option<Plan> {
        self.ids.get(id.trim()).cloned()
    }
}
