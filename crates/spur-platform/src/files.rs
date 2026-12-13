use std::{
    fs,
    io::{Error, Read},
    path::{Path, PathBuf},
};

// why: only real folders and regular files belong in a workout search. Links can lead outside the library and opening pipes can hang a worker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub name: String,
    pub path: PathBuf,
    pub is_folder: bool,
}

// why: a folder's listing in name order. At most `max` names are read, so a strange folder never holds the caller; a name that is not text is left out. It blocks, so the app calls it only inside a job.
pub fn list(folder: &Path, max: usize) -> Result<Vec<Listed>, Error> {
    let mut found: Vec<Listed> = fs::read_dir(folder)?
        .take(max)
        .filter_map(Result::ok)
        .filter_map(|item| {
            let kind = item.file_type().ok()?;
            if !kind.is_dir() && !kind.is_file() {
                return None;
            }
            Some(Listed {
                name: item.file_name().into_string().ok()?,
                is_folder: kind.is_dir(),
                path: item.path(),
            })
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}

#[derive(Debug)]
pub enum Unread {
    TooBig,
    Failed(Error),
}

// why: a whole file, or nothing: one over `max_bytes` is refused after reading one byte past the limit, never kept in part. It blocks, so the app calls it only inside a job.
pub fn read(path: &Path, max_bytes: u64) -> Result<Vec<u8>, Unread> {
    let file = fs::File::open(path).map_err(Unread::Failed)?;
    let mut bytes = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(Unread::Failed)?;
    let fits = u64::try_from(bytes.len()).is_ok_and(|len| len <= max_bytes);
    if fits { Ok(bytes) } else { Err(Unread::TooBig) }
}
