mod archive;

use crate::app::ride::{Finder, MAX_ASKED, name_key};
use rusqlite::Connection;
use spur_core::workout::{MAX_WORKOUT_NAME_CHARS, Plan, Workout, trainerroad_workout};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

const RESOURCE: &str = "TrainerRoad.app/Contents/Resources/app.asar";
const MAX_TITLES: u32 = 12_000;

// why: use the installed app's unpersonalized library. Never open a rider's account database, calendar, ride history or private workout files.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Places([PathBuf; 2]);

impl Places {
    pub fn installed(home: &Path) -> Self {
        Self::new(&home.join("Applications"), Path::new("/Applications"))
    }

    pub fn new(user_apps: &Path, system_apps: &Path) -> Self {
        Self([user_apps.join(RESOURCE), system_apps.join(RESOURCE)])
    }
}

// why: active indoor rides (809) and their outdoor namesakes (810) share a title. Only accept a unique indoor match. A missing or different variant must stay missing.
fn matching_id(db: &Connection, key: &str) -> Option<i64> {
    let mut query = db
        .prepare(
            "SELECT id, name FROM Workout WHERE isActive = 1 AND type = 809
         AND clientSupportLevel = 0 AND ftpMultiplier = 0 AND length(coursePoints) > 0
         LIMIT ?1",
        )
        .ok()?;
    let mut rows = query.query([MAX_TITLES.saturating_add(1)]).ok()?;
    let mut found = None;
    let mut remaining = MAX_TITLES;
    while let Some(row) = rows.next().ok()? {
        remaining = remaining.checked_sub(1)?;
        let name = row.get_ref(1).ok()?.as_str().ok()?;
        if name.chars().count() <= MAX_WORKOUT_NAME_CHARS && name_key(name) == key {
            if found.is_some() {
                return None;
            }
            found = Some(row.get(0).ok()?);
        }
    }
    found
}

pub fn lookup(places: &Places, name: &str) -> Option<Workout> {
    if name.trim().is_empty() || name.chars().count() > MAX_WORKOUT_NAME_CHARS {
        return None;
    }
    let db = places.0.iter().find_map(|path| archive::database(path))?;
    let id = matching_id(&db, &name_key(name))?;
    let mut statement = db
        .prepare("SELECT name, duration, coursePoints FROM Workout WHERE id = ?1 LIMIT 2")
        .ok()?;
    let mut rows = statement.query([id]).ok()?;
    let row = rows.next().ok()??;
    let title = row.get_ref(0).ok()?.as_str().ok()?;
    let points = row.get_ref(2).ok()?.as_str().ok()?;
    let duration = u64::try_from(row.get::<_, i64>(1).ok()?).ok()?;
    let workout = trainerroad_workout(title, duration, points)?;
    (name_key(title) == name_key(name) && rows.next().ok()?.is_none()).then_some(workout)
}

// why: keep only the few titles Zwift actually asked for this session. Switching back to a previous workout must not need another database read.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Matched(Vec<(String, Arc<Workout>)>);

impl Matched {
    pub(super) fn add(&mut self, places: &Places, name: &str) {
        if self.find(name).is_some() {
            return;
        }
        if let Some(workout) = lookup(places, name) {
            if self.0.len() >= MAX_ASKED {
                self.0.remove(0);
            }
            self.0.push((name_key(name), Arc::new(workout)));
        }
    }
}

impl Finder for Matched {
    fn find(&self, name: &str) -> Option<Plan> {
        let key = name_key(name);
        self.0
            .iter()
            .find(|(held, _)| *held == key)
            .map(|(_, workout)| Plan::Timed(Arc::clone(workout)))
    }
}
