#![forbid(unsafe_code)]

use spur_platform::files::{Unread, list, read};
use spur_platform::follow::now_ms;
use std::{
    fs,
    io::ErrorKind,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "spur-files-{}-{}-{n}",
            std::process::id(),
            now_ms()
        ));
        assert!(fs::create_dir_all(&path).is_ok(), "{path:?} can be made");
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _removed = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_folder_is_listed_by_name_and_says_which_names_are_folders() {
    let folder = Folder::new();
    assert!(fs::write(folder.0.join("b.txt"), "b").is_ok());
    assert!(fs::write(folder.0.join("a.txt"), "a").is_ok());
    assert!(fs::create_dir(folder.0.join("c")).is_ok());
    let listed = list(&folder.0, 10).unwrap_or_default();
    let names: Vec<(&str, bool)> = listed
        .iter()
        .map(|item| (item.name.as_str(), item.is_folder))
        .collect();
    assert_eq!(names, [("a.txt", false), ("b.txt", false), ("c", true)]);
    assert_eq!(
        listed.first().map(|item| item.path.clone()),
        Some(folder.0.join("a.txt"))
    );
}

#[test]
fn a_listing_stops_at_its_limit_and_a_missing_folder_says_so() {
    let folder = Folder::new();
    for name in ["a", "b", "c"] {
        assert!(fs::write(folder.0.join(name), name).is_ok());
    }
    assert_eq!(list(&folder.0, 2).map(|listed| listed.len()).ok(), Some(2));
    let missing = list(&folder.0.join("nowhere"), 2);
    assert_eq!(
        missing.err().map(|error| error.kind()),
        Some(ErrorKind::NotFound)
    );
}

#[test]
fn a_file_is_read_whole_up_to_its_limit_and_refused_past_it() {
    let folder = Folder::new();
    let path = folder.0.join("five");
    assert!(fs::write(&path, "12345").is_ok());
    assert_eq!(read(&path, 5).ok(), Some(b"12345".to_vec()));
    assert!(matches!(read(&path, 4), Err(Unread::TooBig)));
    let missing = read(&folder.0.join("nowhere"), 5);
    assert!(
        matches!(&missing, Err(Unread::Failed(error)) if error.kind() == ErrorKind::NotFound),
        "{missing:?}"
    );
}
