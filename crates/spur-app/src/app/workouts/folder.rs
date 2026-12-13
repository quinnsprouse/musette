use crate::{
    app::ride::{
        Names,
        workout_file::{self, MAX_TEXT_BYTES},
    },
    jobs::Cancel,
    log,
};
use spur_core::workout::Plan;
use spur_platform::files::{self, Listed, Unread};
use std::{collections::VecDeque, io::ErrorKind, path::Path, sync::Arc};

// why: Zwift makes one folder per account number; a handful is plenty, and the cap stops a strange folder from holding a worker.
pub const MAX_FOLDERS: usize = 8;
pub const MAX_FILES: usize = 500;
const MAX_SUBFOLDERS: usize = 64;
// why: how many names a folder's listing is read for before it gives up, files that aren't workouts included.
pub const MAX_NAMES_PER_FOLDER: usize = 2_000;
pub const MAX_FILE_BYTES: usize = MAX_TEXT_BYTES;
pub const EXTENSION: &str = "zwo";
// why: the folder name comes from Zwift's program, beside the custom folders; no file has been seen landing there yet.
pub const DOWNLOADED: &str = "Downloaded";

// why: most riders have no workout files of their own, so a folder that is not there is the usual case and gets no line; one that is there and cannot be read is logged in full, and either way nothing is listed.
fn listing(folder: &Path) -> Vec<Listed> {
    match files::list(folder, MAX_NAMES_PER_FOLDER) {
        Ok(listed) => listed,
        Err(error) => {
            if error.kind() != ErrorKind::NotFound {
                log::event("workouts", format_args!("{}: {error}", folder.display()));
            }
            Vec::new()
        }
    }
}

fn is_account(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_digit())
}

// why: the custom folders first, then Downloaded, so of two workouts with one name the rider's own is the one found.
fn places(root: &Path) -> Vec<Listed> {
    let listed = listing(root);
    let within = |keep: fn(&str) -> bool| {
        listed
            .iter()
            .filter(move |item| item.is_folder && keep(&item.name))
            .cloned()
    };
    within(is_account)
        .take(MAX_FOLDERS)
        .chain(within(|name| name == DOWNLOADED))
        .collect()
}

fn is_workout(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(stem, extension)| {
        !stem.is_empty() && extension.eq_ignore_ascii_case(EXTENSION)
    })
}

// why: a file's workout under the name Zwift would log for it: the name inside the file, or the file's own when that is blank. A file Musette cannot use is logged with its reason and has no workout to find.
fn workout(file: &Listed) -> Option<(Arc<str>, Plan)> {
    let limit = u64::try_from(MAX_FILE_BYTES).unwrap_or(u64::MAX);
    let text = match files::read(&file.path, limit) {
        Ok(bytes) => String::from_utf8(bytes).ok(),
        Err(Unread::TooBig) => None,
        Err(Unread::Failed(error)) => {
            log::event("workouts", format_args!("{}: {error}", file.path.display()));
            return None;
        }
    };
    let Some(text) = text else {
        let said = "too big or not text, so not a workout";
        log::event("workouts", format_args!("{}: {said}", file.path.display()));
        return None;
    };
    let found = match workout_file::decode(&text) {
        Ok(found) => found,
        Err(error) => {
            log::event(
                "workouts",
                format_args!("{}: {error:?}", file.path.display()),
            );
            return None;
        }
    };
    let stem = file.name.rsplit_once('.').map_or("", |(stem, _)| stem);
    let name: Arc<str> = match found.name.trim() {
        "" => Arc::from(stem.trim()),
        name => Arc::from(name),
    };
    match found.plan {
        Plan::Timed(workout) => Some((name, Plan::Timed(workout))),
        Plan::NumbersOnly { reason, .. } => {
            let plan = Plan::NumbersOnly {
                name: Arc::clone(&name),
                reason,
            };
            Some((name, plan))
        }
        Plan::None => None,
    }
}

// why: None when the job was superseded; the newer one answers. It runs on a worker, inside the job `reload` starts.
pub(super) fn read(root: &Path, cancel: &Cancel) -> Option<Names> {
    let mut found = Vec::new();
    let mut read: usize = 0;
    let mut remaining = MAX_SUBFOLDERS;
    for place in places(root) {
        let mut folders = VecDeque::from([place.path]);
        while let Some(folder) = folders.pop_front() {
            if cancel.is_cancelled() {
                return None;
            }
            if read >= MAX_FILES {
                break;
            }
            for file in listing(&folder) {
                if file.is_folder && remaining > 0 {
                    folders.push_back(file.path);
                    remaining = remaining.saturating_sub(1);
                } else if !file.is_folder && is_workout(&file.name) {
                    if cancel.is_cancelled() {
                        return None;
                    }
                    read = read.saturating_add(1);
                    found.extend(workout(&file));
                    if read >= MAX_FILES {
                        break;
                    }
                }
            }
        }
    }
    let named = found.iter().map(|(name, plan)| (&**name, plan.clone()));
    Some(Names::new(named))
}
