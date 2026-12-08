use spur_core::workout::{NumbersOnlyReason, Plan, Workout};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Loading,
    Ready(Arc<[Entry]>),
    Failed(FolderError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderError {
    Missing,
    Unreadable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    Custom,
    Downloaded,
}

impl Place {
    pub fn label(self) -> &'static str {
        match self {
            Place::Custom => "Custom",
            Place::Downloaded => "Downloaded",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Timed(Arc<Workout>),
    NumbersOnly(NumbersOnlyReason),
    Unreadable(Arc<str>),
}

// why: `id` is what is remembered across launches: the place and the file's name, never a path with the home folder or Zwift's account number in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: Arc<str>,
    pub name: Arc<str>,
    pub kind: Kind,
}

impl Entry {
    pub fn new(place: Place, file: &str, name: Option<&str>, kind: Kind) -> Entry {
        let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem).trim();
        let name = name.map(str::trim).filter(|name| !name.is_empty());
        Entry {
            id: Arc::from(format!("{}/{file}", place.label())),
            name: Arc::from(name.unwrap_or(stem)),
            kind,
        }
    }

    pub fn plan(&self) -> Plan {
        match &self.kind {
            Kind::Timed(workout) => Plan::Timed(Arc::clone(workout)),
            Kind::NumbersOnly(reason) => Plan::NumbersOnly {
                name: Arc::clone(&self.name),
                reason: *reason,
            },
            Kind::Unreadable(_) => Plan::None,
        }
    }
}

pub fn reason(reason: NumbersOnlyReason) -> &'static str {
    match reason {
        NumbersOnlyReason::DistanceBlock => "It has a block measured in distance",
        NumbersOnlyReason::RouteBased => "It follows a route",
    }
}

// why: by name as a person reads it, then by where it came from, so two copies keep one order.
pub fn sort(entries: &mut [Entry]) {
    entries.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
}
