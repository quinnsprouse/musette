#![forbid(unsafe_code)]

use spur_platform::follow::now_ms;
use spur_platform::journal::{Journal, JournalError, MAX_LINE_BYTES};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        Self(std::env::temp_dir().join(format!(
            "spur-journal-{}-{}-{n}",
            std::process::id(),
            now_ms()
        )))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _removed = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn lines_are_appended_one_per_line_in_a_folder_it_makes() {
    let folder = Folder::new();
    let journal = Journal::create(&folder.0.join("rides"), "ride.jsonl");
    assert!(journal.is_ok(), "{:?}", journal.as_ref().err());
    let Ok(mut journal) = journal else { return };
    assert_eq!(journal.write_line("{\"a\":1}"), Ok(()));
    assert_eq!(journal.write_line("{\"b\":2}"), Ok(()));
    let text = fs::read_to_string(journal.path()).unwrap_or_default();
    assert_eq!(text, "{\"a\":1}\n{\"b\":2}\n");
    assert_eq!(journal.written(), 16);
    assert_eq!(journal.failures(), 0);
}

#[test]
fn a_long_line_or_a_broken_one_is_refused_whole_and_counted() {
    let folder = Folder::new();
    let journal = Journal::create(&folder.0, "ride.jsonl");
    assert!(journal.is_ok(), "{:?}", journal.as_ref().err());
    let Ok(mut journal) = journal else { return };
    let long = "x".repeat(MAX_LINE_BYTES);
    assert_eq!(journal.write_line(&long), Err(JournalError::LineTooLong));
    assert_eq!(journal.write_line("a\nb"), Err(JournalError::LineBreak));
    assert_eq!(journal.failures(), 2);
    assert_eq!(journal.written(), 0);
    assert_eq!(
        fs::read_to_string(journal.path()).unwrap_or_default(),
        String::new()
    );
}

#[test]
fn a_second_journal_never_writes_over_the_first() {
    let folder = Folder::new();
    let first = Journal::create(&folder.0, "ride.jsonl");
    assert!(first.is_ok());
    let second = Journal::create(&folder.0, "ride.jsonl");
    assert!(matches!(second, Err(JournalError::Open(_))));
}
