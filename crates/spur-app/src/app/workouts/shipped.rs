use crate::{
    app::ride::builtin::{Builtin, Places},
    log,
};
use spur_core::zwift_wad;
use spur_platform::files;
use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Arc,
};

// why: the real archive is 5.5 MB packed and a downloaded workout about 15 KB; these leave room to grow and stop a strange folder from holding a worker.
pub const MAX_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_PATCHED_FILES: usize = 400;
pub const MAX_PATCHED_BYTES: u64 = 524_288;

type Version = (files::Revision, Vec<(PathBuf, files::Revision)>);

// why: decoding thousands of unchanged workouts again on a miss can cost the whole log replay wait. Share the verified list and invalidate it on any archive or patch change.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Cached {
    version: Option<Arc<Version>>,
    pub(super) workouts: Arc<Builtin>,
}

fn version(places: &Places, listing: &[files::Listed]) -> Option<Version> {
    let archive = files::revision(&places.archive)?;
    let patches = listing
        .iter()
        .filter(|item| !item.is_folder)
        .map(|item| Some((item.path.clone(), files::revision(&item.path)?)))
        .collect::<Option<Vec<_>>>()?;
    Some((archive, patches))
}

fn add_patched(found: &mut Builtin, listing: &[files::Listed]) -> bool {
    let mut complete = true;
    for item in listing.iter().filter(|item| !item.is_folder) {
        match files::read(&item.path, MAX_PATCHED_BYTES) {
            Ok(text) => found.add(&text),
            Err(_) => complete = false,
        }
    }
    complete
}

fn add_archived(found: &mut Builtin, path: &Path) -> bool {
    let Ok(file) = files::read(path, MAX_ARCHIVE_BYTES) else {
        log::event("workouts", "Zwift's workout archive is missing or too big");
        return false;
    };
    match zwift_wad::unpack(&file) {
        Ok(body) => {
            for entry in zwift_wad::entries(&body) {
                found.add(entry.data);
            }
            true
        }
        Err(error) => {
            log::event(
                "workouts",
                format_args!("Zwift's workout archive did not unpack: {error:?}"),
            );
            false
        }
    }
}

// why: every cycling workout Zwift ships, read once. Nothing is found when Zwift is not installed or its archive is in a format this does not read. It reads up to 64 MB and unpacks it, so it runs on a worker, never the main thread.
pub fn load_shipped(places: &Places) -> Builtin {
    Arc::unwrap_or_clone(Cached::default().refresh(places).workouts)
}

impl Cached {
    pub(super) fn refresh(&self, places: &Places) -> Cached {
        let (listing, readable) = match files::list(&places.patched, MAX_PATCHED_FILES) {
            Ok(patches) => (patches, true),
            Err(error) => (Vec::new(), error.kind() == ErrorKind::NotFound),
        };
        let current = if readable {
            version(places, &listing)
        } else {
            None
        };
        if current.is_some() && current.as_ref() == self.version.as_deref() {
            return self.clone();
        }
        let mut found = Builtin::default();
        let patches_ok = add_patched(&mut found, &listing);
        let archive_ok = add_archived(&mut found, &places.archive);
        log::event(
            "workouts",
            format_args!("read {} of Zwift's own workouts", found.len()),
        );
        Cached {
            version: current.filter(|_| patches_ok && archive_ok).map(Arc::new),
            workouts: Arc::new(found),
        }
    }
}
