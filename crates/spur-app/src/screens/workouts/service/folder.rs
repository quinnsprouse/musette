use super::super::{
    source::{Entry, FolderError, Kind, Place, sort},
    words,
};
use super::Background;
use crate::{
    app::ride::workout_file::{self, MAX_TEXT_BYTES},
    jobs::Cancel,
    log,
};
use spur_core::workout::Plan;
use std::{
    fs,
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
};

// why: Zwift makes one folder per account number; a handful is plenty, and the cap stops a strange folder from holding a worker.
pub const MAX_FOLDERS: usize = 8;
pub const MAX_FILES: usize = 500;
// why: how many names a folder's listing is read for before it gives up, files that aren't workouts included.
pub const MAX_NAMES_PER_FOLDER: usize = 2_000;
pub const MAX_FILE_BYTES: usize = MAX_TEXT_BYTES;
pub const EXTENSION: &str = "zwo";
// why: the folder name comes from Zwift's program, beside the custom folders; no file has been seen landing there yet.
pub const DOWNLOADED: &str = "Downloaded";

fn names(folder: &Path) -> Result<Vec<(String, PathBuf)>, FolderError> {
    let listing = fs::read_dir(folder).map_err(|error| {
        if error.kind() == ErrorKind::NotFound {
            return FolderError::Missing;
        }
        log::event("workouts", format_args!("{}: {error}", folder.display()));
        FolderError::Unreadable
    })?;
    let mut found: Vec<(String, PathBuf)> = listing
        .take(MAX_NAMES_PER_FOLDER)
        .filter_map(Result::ok)
        .filter_map(|item| Some((item.file_name().into_string().ok()?, item.path())))
        .collect();
    found.sort();
    Ok(found)
}

fn is_account(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_digit())
}

// why: the custom folders first, then Downloaded; a folder that vanished between the listing and the read is skipped.
fn places(root: &Path) -> Result<Vec<(Place, PathBuf)>, FolderError> {
    let mut places: Vec<(Place, PathBuf)> = names(root)?
        .into_iter()
        .filter(|(name, path)| is_account(name) && path.is_dir())
        .map(|(_, path)| (Place::Custom, path))
        .take(MAX_FOLDERS)
        .collect();
    let downloaded = root.join(DOWNLOADED);
    if downloaded.is_dir() {
        places.push((Place::Downloaded, downloaded));
    }
    Ok(places)
}

fn is_workout(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(stem, extension)| {
        !stem.is_empty() && extension.eq_ignore_ascii_case(EXTENSION)
    })
}

fn text(path: &Path) -> Result<String, String> {
    let file = fs::File::open(path).map_err(|error| {
        log::event("workouts", format_args!("{}: {error}", path.display()));
        words::UNOPENED.to_string()
    })?;
    let limit = u64::try_from(MAX_FILE_BYTES)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut bytes = Vec::new();
    file.take(limit).read_to_end(&mut bytes).map_err(|error| {
        log::event("workouts", format_args!("{}: {error}", path.display()));
        words::UNOPENED.to_string()
    })?;
    if bytes.len() > MAX_FILE_BYTES {
        return Err(words::problem(&workout_file::ReadError::TooBig));
    }
    String::from_utf8(bytes)
        .ok()
        .ok_or_else(|| words::NOT_TEXT.to_string())
}

fn entry(place: Place, file: &str, path: &Path) -> Entry {
    let decoded = text(path)
        .and_then(|text| workout_file::decode(&text).map_err(|error| words::problem(&error)));
    match decoded {
        Ok(found) => {
            let kind = match found.plan {
                Plan::Timed(workout) => Kind::Timed(workout),
                Plan::NumbersOnly { reason, .. } => Kind::NumbersOnly(reason),
                Plan::None => {
                    Kind::Unreadable(words::problem(&workout_file::ReadError::NoBlocks).into())
                }
            };
            Entry::new(place, file, Some(&found.name), kind)
        }
        Err(problem) => Entry::new(place, file, None, Kind::Unreadable(problem.into())),
    }
}

// why: None when the job was superseded; the newer one answers.
pub(in super::super) fn read(
    root: &Path,
    cancel: &Cancel,
    _: &Background,
) -> Option<Result<Vec<Entry>, FolderError>> {
    let places = match places(root) {
        Ok(places) => places,
        Err(error) => return Some(Err(error)),
    };
    let mut entries = Vec::new();
    for (place, folder) in places {
        let Ok(files) = names(&folder) else {
            continue;
        };
        for (file, path) in files.into_iter().filter(|(name, _)| is_workout(name)) {
            if cancel.is_cancelled() {
                return None;
            }
            if entries.len() >= MAX_FILES {
                break;
            }
            entries.push(entry(place, &file, &path));
        }
    }
    sort(&mut entries);
    Some(Ok(entries))
}
