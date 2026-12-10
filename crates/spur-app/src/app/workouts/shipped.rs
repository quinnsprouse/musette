use crate::{
    app::ride::builtin::{Builtin, Places},
    log,
};
use spur_core::zwift_wad;
use spur_platform::files;
use std::path::Path;

// why: the real archive is 5.5 MB packed and a downloaded workout about 15 KB; these leave room to grow and stop a strange folder from holding a worker.
pub const MAX_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_PATCHED_FILES: usize = 400;
pub const MAX_PATCHED_BYTES: u64 = 524_288;

// why: a missing cache is the usual case and is not worth a log line.
fn add_patched(found: &mut Builtin, folder: &Path) {
    let Ok(listing) = files::list(folder, MAX_PATCHED_FILES) else {
        return;
    };
    let texts = listing
        .iter()
        .filter_map(|item| files::read(&item.path, MAX_PATCHED_BYTES).ok());
    for text in texts {
        found.add(&text);
    }
}

fn add_archived(found: &mut Builtin, path: &Path) {
    let Ok(file) = files::read(path, MAX_ARCHIVE_BYTES) else {
        log::event("workouts", "Zwift's workout archive is missing or too big");
        return;
    };
    match zwift_wad::unpack(&file) {
        Ok(body) => {
            for entry in zwift_wad::entries(&body) {
                found.add(entry.data);
            }
        }
        Err(error) => log::event(
            "workouts",
            format_args!("Zwift's workout archive did not unpack: {error:?}"),
        ),
    }
}

// why: every cycling workout Zwift ships, read once. Nothing is found when Zwift is not installed or its archive is in a format this does not read. It reads up to 64 MB and unpacks it, so it runs on a worker, never the main thread.
pub fn load_shipped(places: &Places) -> Builtin {
    let mut found = Builtin::default();
    add_patched(&mut found, &places.patched);
    add_archived(&mut found, &places.archive);
    log::event(
        "workouts",
        format_args!("read {} of Zwift's own workouts", found.len()),
    );
    found
}
