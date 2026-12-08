use super::Refusal;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
};

pub(super) struct Change {
    pub(super) path: String,
    pub(super) before: Option<String>,
    pub(super) after: String,
}

fn put(root: &Path, change: &Change) -> io::Result<()> {
    let path = root.join(&change.path);
    if change.before.is_some() {
        return fs::write(path, &change.after);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(change.after.as_bytes())
        .map_err(|error| match fs::remove_file(&path) {
            Ok(()) => error,
            Err(cleanup) => io::Error::other(format!(
                "{error}. Removing the partial file also failed: {cleanup}"
            )),
        })
}

fn undo(root: &Path, change: &Change) -> io::Result<()> {
    let path = root.join(&change.path);
    match &change.before {
        Some(before) if fs::read_to_string(&path).is_ok_and(|now| &now == before) => Ok(()),
        Some(before) => fs::write(path, before),
        None => fs::remove_file(path),
    }
}

pub(super) fn all(root: &Path, changes: &[Change], screen: &str) -> Result<(), Refusal> {
    for (index, change) in changes.iter().enumerate() {
        let Err(error) = put(root, change) else {
            continue;
        };
        let failed_edit = Some(change).filter(|change| change.before.is_some());
        let mut stuck: Vec<&str> = changes
            .iter()
            .take(index)
            .rev()
            .chain(failed_edit)
            .filter(|change| undo(root, change).is_err())
            .map(|change| change.path.as_str())
            .collect();
        if let Err(folder) = fs::remove_dir(root.join(screen))
            && folder.kind() != io::ErrorKind::NotFound
        {
            stuck.push(screen);
        }
        let outcome = if stuck.is_empty() {
            "Nothing was written.".into()
        } else {
            format!(
                "Restoring {} also failed. Check git status.",
                stuck.join(", ")
            )
        };
        return Err(Refusal::Io(format!(
            "could not write {}: {error}. {outcome}",
            change.path
        )));
    }
    Ok(())
}
