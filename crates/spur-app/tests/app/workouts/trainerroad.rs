use super::{ACCOUNT, on_offer, put, steady, storage};
use crate::support::{Folder, launch, settle};
use rusqlite::Connection;
use spur::app::ride::Finder;
use spur::app::workouts::{
    find_workout,
    trainerroad::{Places, lookup},
};
use spur::tokens::WINDOW;
use std::error::Error;
use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const RESOURCE: &str = "Apps/TrainerRoad.app/Contents/Resources/app.asar";
const TITLE: &str = "Coastal +2";
type Test = Result<(), Box<dyn Error>>;

fn places(folder: &Folder) -> Places {
    Places::new(&folder.file("UserApps"), &folder.file("Apps"))
}

// why: build the real three containers entirely from made-up data. The ZIP begins after another member and the header is padded as it is in the Mac app.
fn install(path: &Path, extra: &str) -> Test {
    let mut db = Connection::open_in_memory()?;
    db.execute_batch("CREATE TABLE Workout(id INTEGER PRIMARY KEY, name TEXT, duration INTEGER,
        coursePoints TEXT, type INTEGER, isActive INTEGER, clientSupportLevel INTEGER, ftpMultiplier REAL);
        INSERT INTO Workout VALUES
        (1,'Coastal',120000,'0,60;120,60',809,1,0,0),
        (2,'Coastal +2',180000,'',810,1,5,0),
        (3,'Coastal +2',180000,'0,55;60,55;60,90;180,90',809,1,0,0),
        (4,'Coastal +2',120000,'0,50;120,50',809,0,0,0),
        (5,'Short',120000,'0,60;100,60',809,1,0,0),
        (6,'Other',120000,'0,60;120,60',810,1,0,0);")?;
    db.execute_batch(extra)?;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("container.sqlite", options)?;
    zip.write_all(&db.serialize(c"main")?)?;
    let bytes = zip.finish()?.into_inner();
    let json = serde_json::json!({"files":{"dist":{"files":{
        "TrainerRoadData.zip":{"size":bytes.len(),"offset":"5"}
    }}}})
    .to_string();
    let len = u32::try_from(json.len())?;
    let size = len.next_multiple_of(4).saturating_add(4);
    let mut data = Vec::new();
    for word in [4, size.saturating_add(4), size, len] {
        data.extend(word.to_le_bytes());
    }
    data.extend(json.as_bytes());
    data.resize(data.len().next_multiple_of(4), 0);
    data.extend(b"other");
    data.extend(bytes);
    fs::create_dir_all(path.parent().ok_or("missing folder")?)?;
    fs::write(path, data)?;
    Ok(())
}

#[test]
fn the_worker_matches_only_on_request_and_keeps_zwift_first() {
    let folder = Folder::new("tr-worker");
    let path = folder.file(RESOURCE);
    assert!(install(&path, "").is_ok());
    let untouched = fs::read(&path).unwrap_or_default();
    let mut rt = launch(storage(&folder).with_trainerroad(places(&folder)), WINDOW);
    assert!(on_offer(&rt).find(TITLE).is_none());
    find_workout(&mut rt.state.workouts, Some("coastal+ 2".into()));
    settle(&mut rt);
    let plan = on_offer(&rt).find(TITLE);
    assert!(
        plan.as_ref()
            .and_then(|p| p.workout())
            .is_some_and(|w| w.len() == 2 && w.total_ms() == 180_000 && w.whole_watts())
    );
    assert!(on_offer(&rt).find("Coastal").is_none());
    find_workout(&mut rt.state.workouts, Some("Coastal".into()));
    settle(&mut rt);
    assert_eq!(on_offer(&rt).find(TITLE), plan);
    assert!(on_offer(&rt).find("Coastal").is_some());
    put(&folder, &format!("{ACCOUNT}/custom.zwo"), &steady(TITLE));
    find_workout(&mut rt.state.workouts, Some(TITLE.into()));
    settle(&mut rt);
    let local = on_offer(&rt).find(TITLE);
    assert!(local.is_some_and(|p| p.workout().is_some_and(|w| w.total_ms() == 900_000)));
    assert_eq!(fs::read(&path).unwrap_or_default(), untouched);
}

#[test]
fn a_number_excludes_a_different_zwift_ride_even_when_the_synced_title_is_identical() {
    use crate::ride::builtin::{archive, home, workout};
    use spur::app::ride::Library;
    use std::sync::Arc;
    let packed = archive(&[("Workouts/one.xml", &workout(TITLE, "71"))]);
    let (folder, builtin) = home("tr-shared-name", &packed);
    assert!(install(&folder.file(RESOURCE), "").is_ok());
    let storage = storage(&folder)
        .with_builtin(builtin)
        .with_trainerroad(places(&folder));
    let mut rt = launch(storage, WINDOW);
    let mut library = Library::default();
    library.offer("zwift", Arc::new(on_offer(&rt).clone()));
    let shipped = library.find_id("71");
    assert!(shipped.is_some());
    assert_eq!(library.resolve(Some(TITLE), None), shipped);
    assert_eq!(library.resolve(Some(TITLE), Some("72")), None);
    find_workout(&mut rt.state.workouts, Some(TITLE.into()));
    settle(&mut rt);
    library.offer("zwift", Arc::new(on_offer(&rt).clone()));
    let partner = library.resolve(Some(TITLE), Some("72"));
    assert!(partner.is_some_and(|p| p.workout().is_some_and(|w| w.total_ms() == 180_000)));
    assert_eq!(library.resolve(Some(TITLE), Some("71")), shipped);
    assert_eq!(library.resolve(Some(TITLE), None), shipped);
}

#[test]
fn a_different_level_an_ambiguous_title_or_bad_duration_never_fills_the_chart() {
    let folder = Folder::new("tr-ambiguity");
    let path = folder.file(RESOURCE);
    assert!(
        install(
            &path,
            "INSERT INTO Workout VALUES (7,'Coastal+2',120000,'0,50;120,50',809,1,0,0);",
        )
        .is_ok()
    );
    let apps = places(&folder);
    for name in [TITLE, "Coastal +1", "Coastal -2", "Short", "Other", ""] {
        assert_eq!(lookup(&apps, name), None, "{name}");
    }
    assert_eq!(
        lookup(&apps, "Coastal").map(|w| w.total_ms()),
        Some(120_000)
    );
}

#[test]
fn missing_corrupt_oversized_or_linked_resources_do_not_supply_a_plan() {
    let folder = Folder::new("tr-read-failed");
    let path = folder.file(RESOURCE);
    let apps = places(&folder);
    assert!(lookup(&apps, TITLE).is_none());
    assert!(install(&path, "").is_ok());
    let mut archive = fs::read(&path).unwrap_or_default();
    archive.truncate(archive.len().saturating_sub(40));
    assert!(fs::write(&path, archive).is_ok());
    assert!(lookup(&apps, TITLE).is_none());
    let huge = [4, u32::MAX - 3, u32::MAX - 7, u32::MAX - 11];
    assert!(
        fs::write(
            &path,
            huge.into_iter()
                .flat_map(u32::to_le_bytes)
                .collect::<Vec<_>>(),
        )
        .is_ok()
    );
    assert!(lookup(&apps, TITLE).is_none());
    assert!(fs::remove_file(&path).is_ok());
    let other = folder.file("other.asar");
    assert!(install(&other, "").is_ok());
    assert!(std::os::unix::fs::symlink(other, path).is_ok());
    assert!(lookup(&apps, TITLE).is_none());
}
