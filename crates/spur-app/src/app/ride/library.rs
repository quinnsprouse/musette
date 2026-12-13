use crate::log;
use spur_core::workout::Plan;
use std::collections::BTreeMap;
use std::sync::Arc;

// why: the seam between the ride and wherever workouts come from: find one by the name Zwift logged, or by the number it logs when the workout starts. A source offers itself through `ride::offer_workouts` under a name of its own, and the ride asks each one without knowing what is behind it.
pub trait Finder: Send + Sync {
    fn find(&self, name: &str) -> Option<Plan>;

    // why: a number that none of Zwift's installed workouts owns can still name a rider's file or a synced plan. A numbered namesake with a different ID is a different ride.
    fn find_unlisted(&self, name: &str) -> Option<Plan> {
        self.find(name)
    }

    // why: only Zwift's own workouts carry the number its log prints, so a source without numbers finds nothing by one.
    fn find_id(&self, _id: &str) -> Option<Plan> {
        None
    }
}

// why: how many sources the overlay keeps. There is one today, the rider's Zwift folder with the workouts Zwift ships; one offered past the limit is not kept.
pub const MAX_SOURCES: usize = 4;

// why: ignore spacing around a trailing signed level, but keep both the sign and all the digits. A base workout must never stand in for a variant.
pub fn name_key(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let key = words.join(" ").to_lowercase();
    if let Some((base, level)) = key.rsplit_once('+') {
        let level = level.trim();
        if !level.is_empty() && level.bytes().all(|b| b.is_ascii_digit()) {
            return format!("{} +{level}", base.trim_end());
        }
    }
    key
}

// why: a source that already holds its workouts, each under its name; of two with one name the first is kept. It holds as many as its source read, which the source bounds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names(BTreeMap<String, Plan>);

impl Names {
    pub fn new<'a>(workouts: impl IntoIterator<Item = (&'a str, Plan)>) -> Names {
        let mut names = BTreeMap::new();
        for (name, plan) in workouts {
            names.entry(name_key(name)).or_insert(plan);
        }
        Names(names)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Finder for Names {
    fn find(&self, name: &str) -> Option<Plan> {
        self.0.get(&name_key(name)).cloned()
    }
}

// why: every source offered so far, asked in the order each first came.
#[derive(Clone, Default)]
pub struct Library {
    sources: Vec<(&'static str, Arc<dyn Finder>)>,
}

impl Library {
    // why: a source offered again replaces what it offered before, so a reloaded folder never leaves its old list behind.
    pub fn offer(&mut self, origin: &'static str, finder: Arc<dyn Finder>) {
        if let Some((_, held)) = self.sources.iter_mut().find(|(held, _)| *held == origin) {
            *held = finder;
        } else if self.sources.len() < MAX_SOURCES {
            self.sources.push((origin, finder));
        } else {
            log::event(
                "workouts",
                format_args!("no room for the workouts from {origin}"),
            );
        }
    }

    pub fn is_empty(&self) -> bool {
        self.sources.is_empty()
    }

    pub fn find(&self, name: &str) -> Option<Plan> {
        self.sources
            .iter()
            .find_map(|(_, finder)| finder.find(name))
    }

    pub fn find_id(&self, id: &str) -> Option<Plan> {
        self.sources
            .iter()
            .find_map(|(_, finder)| finder.find_id(id))
    }

    pub fn resolve(&self, name: Option<&str>, id: Option<&str>) -> Option<Plan> {
        let Some(id) = id else {
            return self.find(name?);
        };
        self.find_id(id).or_else(|| {
            let name = name?;
            self.sources
                .iter()
                .find_map(|(_, finder)| finder.find_unlisted(name))
        })
    }
}
