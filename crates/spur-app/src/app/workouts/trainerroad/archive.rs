use rusqlite::{Connection, limits::Limit};
use serde::Deserialize;
use spur_platform::files;
use std::{
    io::{Cursor, Read, Seek, SeekFrom},
    path::Path,
};
use zip::ZipArchive;

// why: the Mac app's 168 MiB Electron resource has a 753 KiB index, a 15 MiB zip and a 33 MiB SQLite database. Bound each layer independently and never unpack to disk.
const MAX_APP_BYTES: u64 = 512 * 1024 * 1024;
const MAX_INDEX_BYTES: usize = 4 * 1024 * 1024;
const MAX_ZIP_BYTES: usize = 32 * 1024 * 1024;
const MAX_DATABASE_BYTES: usize = 64 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 16_000;
const MAX_ROW_BYTES: i32 = 512 * 1024;
const QUERY_INTERVAL: i32 = 10_000;
const MAX_INTERVALS: usize = 300;

#[derive(Deserialize)]
struct Directory<T> {
    files: T,
}

#[derive(Deserialize)]
struct Root {
    dist: Directory<Dist>,
}

#[derive(Deserialize)]
struct Dist {
    #[serde(rename = "TrainerRoadData.zip")]
    data: Member,
}

#[derive(Deserialize)]
struct Member {
    offset: String,
    size: usize,
}

fn word(reader: &mut impl Read) -> Option<u32> {
    let mut field = [0; 4];
    reader.read_exact(&mut field).ok()?;
    Some(u32::from_le_bytes(field))
}

// why: ASAR offsets are relative to the end of a padded index. Deserialize only the named path so no other packaged content or JS is loaded.
fn member(reader: &mut impl Read) -> Option<(u64, usize)> {
    if word(reader)? != 4 {
        return None;
    }
    let header = word(reader)?;
    let payload = word(reader)?;
    let json = word(reader)?;
    let padding = payload.checked_sub(json.checked_add(4)?)?;
    let len = usize::try_from(json).ok()?;
    if header != payload.checked_add(4)? || header % 4 != 0 || padding > 3 || len > MAX_INDEX_BYTES
    {
        return None;
    }
    let mut bytes = vec![0; len];
    reader.read_exact(&mut bytes).ok()?;
    let root: Directory<Root> = serde_json::from_slice(&bytes).ok()?;
    let data = root.files.dist.files.data;
    let offset = u64::from(header)
        .checked_add(8)?
        .checked_add(data.offset.parse().ok()?)?;
    (data.size > 0 && data.size <= MAX_ZIP_BYTES).then_some((offset, data.size))
}

fn archive(resource: &Path) -> Option<Vec<u8>> {
    let mut file = files::open_regular(resource, MAX_APP_BYTES)?;
    let (offset, size) = member(&mut file)?;
    if offset.checked_add(u64::try_from(size).ok()?)? > file.metadata().ok()?.len() {
        return None;
    }
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut bytes = vec![0; size];
    file.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

// why: SQLite reads a private in-memory copy. Reading through the zip entry's end also verifies its CRC. Restrict the schema, record size and query work before looking up a title.
pub(super) fn database(resource: &Path) -> Option<Connection> {
    let mut zip = ZipArchive::new(Cursor::new(archive(resource)?)).ok()?;
    if zip.len() > MAX_ZIP_ENTRIES {
        return None;
    }
    let mut file = zip.by_name("container.sqlite").ok()?;
    let size = usize::try_from(file.size()).ok()?;
    if size == 0 || size > MAX_DATABASE_BYTES {
        return None;
    }
    let mut db = Connection::open_in_memory().ok()?;
    db.deserialize_read_exact(c"main", &mut file, size, true)
        .ok()?;
    if file.read(&mut [0; 1]).ok()? != 0 {
        return None;
    }
    db.set_limit(Limit::SQLITE_LIMIT_LENGTH, MAX_ROW_BYTES)
        .ok()?;
    let mut budget = MAX_INTERVALS;
    db.progress_handler(
        QUERY_INTERVAL,
        Some(move || {
            budget = budget.saturating_sub(1);
            budget == 0
        }),
    )
    .ok()?;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; PRAGMA temp_store=MEMORY;")
        .ok()?;
    Some(db)
}
