use crate::support::Folder;
use spur::app::ride::Finder;
use spur::app::ride::builtin::{ARCHIVE, PATCHED, Places, places};
use spur::screens::workouts::load_shipped as load;
use spur_core::workout::{NumbersOnlyReason, Plan};
use spur_core::zwift_wad::{HEADER_BYTES, VERSION, checksum};
use std::fs;

const TABLE_BYTES: usize = 8_192;
const ENTRY_HEADER_BYTES: usize = 0xC0;

fn le(value: usize) -> [u8; 4] {
    u32::try_from(value).unwrap_or(u32::MAX).to_le_bytes()
}

// why: written for these tests in the shape Zwift packs, so no workout of Zwift's is copied here.
pub fn workout(name: &str, id: &str) -> String {
    made(
        name,
        id,
        "ride",
        "<SteadyState Duration=\"600\" Power=\"0.65\" pace=\"0\"/>",
    )
}

fn made(name: &str, id: &str, sport: &str, block: &str) -> String {
    format!(
        "<workout_file><uniqueId>made-up-{id}</uniqueId><legacyIdHash>{id}</legacyIdHash>\
         <name>{name}</name><sportType>{sport}</sportType><workout>\
         <Warmup Duration=\"300\" PowerLow=\"0.4\" PowerHigh=\"0.7\" pace=\"0\"/>{block}\
         </workout></workout_file>"
    )
}

// why: an archive of these files as Zwift would pack it, except that the body is stored as one literal run; `spur-core`'s tests cover the compressed forms.
pub fn archive(items: &[(&str, &str)]) -> Vec<u8> {
    let mut body = vec![0; TABLE_BYTES];
    for (index, (name, text)) in items.iter().enumerate() {
        let start = body.len();
        let end = start
            .saturating_add(ENTRY_HEADER_BYTES)
            .saturating_add(text.len())
            .next_multiple_of(0x40);
        let last = index.saturating_add(1) == items.len();
        let link = if last {
            0
        } else {
            end.saturating_add(HEADER_BYTES)
        };
        body.extend([0; 4]);
        body.extend(name.bytes());
        body.resize(start.saturating_add(0x68), 0);
        body.extend(le(text.len()));
        body.resize(start.saturating_add(0x78), 0);
        body.extend(u64::try_from(link).unwrap_or(0).to_le_bytes());
        body.resize(start.saturating_add(ENTRY_HEADER_BYTES), 0);
        body.extend(text.bytes());
        body.resize(end, 0);
    }
    let [low, second, third, top] = le(body.len());
    let mut file = b"ZWF!".to_vec();
    file.resize(0xF0, 0);
    file.extend(checksum(&body).to_le_bytes());
    file.extend(VERSION.to_le_bytes());
    file.extend(le(body.len()));
    file.extend(le(body.len().saturating_add(7)));
    file.extend([0, low, 0, 0, top, second, third]);
    file.extend(body);
    file
}

pub fn home(name: &str, packed: &[u8]) -> (Folder, Places) {
    let folder = Folder::new(name);
    let places = places(folder.path());
    for made in [places.archive.parent(), Some(places.patched.as_path())] {
        assert!(made.is_some_and(|path| fs::create_dir_all(path).is_ok()));
    }
    assert!(fs::write(&places.archive, packed).is_ok());
    (folder, places)
}

fn name_of(plan: Option<Plan>) -> Option<String> {
    match plan? {
        Plan::Timed(workout) => Some(workout.name().to_string()),
        Plan::NumbersOnly { name, .. } => Some(name.to_string()),
        Plan::None => None,
    }
}

#[test]
fn the_places_are_zwifts_own_folders_under_home() {
    let folder = Folder::new("builtin-places");
    let places = places(folder.path());
    assert_eq!(places.archive, folder.path().join(ARCHIVE));
    assert_eq!(places.patched, folder.path().join(PATCHED));
}

#[test]
fn a_packed_workout_is_found_by_the_number_zwift_logs_and_can_be_followed() {
    let packed = archive(&[
        ("TrainingPlans/made-up.xml", "<plan name=\"Made up\" />"),
        (
            "Workouts/Made Up/first.xml",
            &workout("First", "1234567890"),
        ),
        ("Workouts/Made Up/second.xml", &workout("Second", "77")),
    ]);
    let (_folder, places) = home("builtin-found", &packed);
    let found = load(&places);
    assert_eq!(found.len(), 2);
    assert_eq!(name_of(found.find_id("77")), Some("Second".to_owned()));
    let first = found.find_id("1234567890");
    let workout = first.as_ref().and_then(Plan::workout);
    assert!(
        workout.is_some_and(|workout| workout.len() == 2 && workout.total_ms() == 900_000),
        "{first:?}"
    );
    for id in ["78", "7", "", "-77", "12345678901", "</legacyIdHash>"] {
        assert_eq!(found.find_id(id), None, "{id:?}");
    }
}

#[test]
fn a_workout_is_found_by_name_however_the_name_is_spaced_or_cased() {
    let packed = archive(&[(
        "Workouts/Made Up/one.xml",
        &workout("Sweet  Spot One", "77"),
    )]);
    let (_folder, places) = home("builtin-named", &packed);
    let found = load(&places);
    assert_eq!(found.find(" sweet spot ONE "), found.find_id("77"));
    assert!(found.find_id("77").is_some());
    assert_eq!(found.find("Sweet Spot"), None);
}

// why: several of Zwift's workouts share a name, so only the number tells them apart.
#[test]
fn workouts_that_share_a_name_are_told_apart_by_number() {
    let short = "<SteadyState Duration=\"60\" Power=\"0.5\"/>";
    let packed = archive(&[
        ("Workouts/Plan A/day.xml", &workout("Day 1", "1")),
        (
            "Workouts/Plan B/day.xml",
            &made("Day 1", "2", "bike", short),
        ),
    ]);
    let (_folder, places) = home("builtin-shared", &packed);
    let found = load(&places);
    let total = |plan: Option<Plan>| plan.and_then(|plan| plan.workout().map(|w| w.total_ms()));
    assert_eq!(total(found.find_id("1")), Some(900_000));
    assert_eq!(total(found.find_id("2")), Some(360_000));
    assert_eq!(found.find("Day 1"), found.find_id("1"));
}

#[test]
fn a_workout_with_a_block_musette_cannot_read_is_numbers_only_by_name() {
    let odd = "<MadeUpBlock Duration=\"60\"/>";
    let packed = archive(&[
        ("Workouts/Made Up/odd.xml", &made("Odd", "5", "bike", odd)),
        ("Workouts/Made Up/same.xml", &made("Same", "6", "bike", odd)),
        ("Workouts/Made Up/same2.xml", &workout("Same", "7")),
        ("Workouts/Made Up/run.xml", &made("Run", "8", "run", "")),
    ]);
    let (_folder, places) = home("builtin-unread", &packed);
    let found = load(&places);
    let unread = Plan::NumbersOnly {
        name: "Odd".into(),
        reason: NumbersOnlyReason::Unsupported,
    };
    assert_eq!(found.find_id("5"), Some(unread.clone()));
    assert_eq!(found.find("Odd"), Some(unread));
    assert_eq!(found.find("Same"), found.find_id("7"));
    assert_eq!(found.find_id("8"), None);
    assert_eq!(found.find("Run"), None);
}

#[test]
fn a_downloaded_copy_is_used_before_the_archives() {
    let packed = archive(&[("Workouts/Made Up/old.xml", &workout("Packed", "77"))]);
    let (_folder, places) = home("builtin-patched", &packed);
    let downloaded = places.patched.join("0123ABCD");
    assert!(fs::write(&downloaded, workout("Downloaded", "77")).is_ok());
    assert!(fs::write(places.patched.join("FFEE"), [0xFF, 0xFE, 0x00]).is_ok());
    assert_eq!(
        name_of(load(&places).find_id("77")),
        Some("Downloaded".to_owned())
    );
    assert!(fs::remove_file(&downloaded).is_ok());
    assert_eq!(
        name_of(load(&places).find_id("77")),
        Some("Packed".to_owned())
    );
}

#[test]
fn nothing_is_found_in_a_damaged_or_missing_archive() {
    let packed = archive(&[("Workouts/Made Up/one.xml", &workout("One", "77"))]);
    let (_folder, places) = home("builtin-missing", &packed);
    assert_eq!(load(&places).len(), 1);
    assert!(fs::write(&places.archive, b"not an archive").is_ok());
    assert!(load(&places).is_empty());
    assert!(fs::remove_file(&places.archive).is_ok());
    assert!(load(&places).is_empty());
}
