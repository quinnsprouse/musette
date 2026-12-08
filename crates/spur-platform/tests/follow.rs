use spur_platform::follow::{
    BATCH_LINES, Batch, Follower, LINE_BYTES, LOG_FILE, READ_BYTES, Start, now_ms,
};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "spur-follow-{}-{}-{n}",
            std::process::id(),
            now_ms()
        ));
        assert!(fs::create_dir_all(&path).is_ok());
        Self(path)
    }
    fn log(&self) -> PathBuf {
        self.0.join(LOG_FILE)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _removed = fs::remove_dir_all(&self.0);
    }
}

fn append(path: &Path, bytes: &[u8]) {
    let written = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(bytes));
    assert!(written.is_ok());
}

fn texts(batch: &Batch) -> Vec<&str> {
    batch.lines.iter().map(|line| line.text.as_str()).collect()
}

fn drain(follower: &mut Follower) -> Vec<String> {
    let mut all = Vec::new();
    loop {
        let batch = follower.read();
        all.extend(batch.lines.into_iter().map(|line| line.text));
        if !batch.more {
            return all;
        }
    }
}

#[test]
fn appended_lines_arrive_once_with_the_time_they_were_read() {
    let folder = Folder::new();
    append(&folder.log(), b"[9:05:01] one\n[9:05:02] two\r\n");
    let mut follower = Follower::new(&folder.0, Start::Top);
    let before = now_ms();
    let batch = follower.read();
    assert_eq!(texts(&batch), ["[9:05:01] one", "[9:05:02] two"]);
    assert!(batch.restarted && !batch.more);
    assert!(
        batch
            .lines
            .iter()
            .all(|line| line.read_at_ms >= before && line.read_at_ms <= now_ms())
    );
    assert!(follower.read().lines.is_empty());
    append(&folder.log(), b"[9:05:03] three\n");
    let batch = follower.read();
    assert_eq!(texts(&batch), ["[9:05:03] three"]);
    assert!(!batch.restarted);
}

#[test]
fn a_partial_line_waits_for_its_newline() {
    let folder = Folder::new();
    append(&folder.log(), b"[19:48:17] [GameState] ZSF_A");
    let mut follower = Follower::new(&folder.0, Start::Top);
    assert!(follower.read().lines.is_empty());
    append(&folder.log(), b" -> ZSF_B\n[19:48:18] next");
    assert_eq!(
        texts(&follower.read()),
        ["[19:48:17] [GameState] ZSF_A -> ZSF_B"]
    );
    append(&folder.log(), b"\n");
    assert_eq!(texts(&follower.read()), ["[19:48:18] next"]);
}

#[test]
fn a_renamed_log_is_finished_before_its_replacement_starts() {
    let folder = Folder::new();
    append(&folder.log(), b"a\n");
    let mut follower = Follower::new(&folder.0, Start::Top);
    assert_eq!(texts(&follower.read()), ["a"]);
    append(&folder.log(), b"b\nlast with no newline");
    assert!(fs::rename(folder.log(), folder.0.join("Log (old 1).txt")).is_ok());
    append(&folder.log(), b"Log Time: new\nc\n");
    let old = follower.read();
    assert_eq!(texts(&old), ["b", "last with no newline"]);
    assert!(old.more && !old.restarted);
    let new = follower.read();
    assert_eq!(texts(&new), ["Log Time: new", "c"]);
    assert!(new.restarted && !new.more);
    append(&folder.log(), b"d\n");
    assert_eq!(drain(&mut follower), ["d"]);
}

#[test]
fn a_shorter_file_is_read_again_from_the_top() {
    let folder = Folder::new();
    append(&folder.log(), b"first long line\nsecond long line\n");
    let mut follower = Follower::new(&folder.0, Start::Top);
    assert_eq!(drain(&mut follower).len(), 2);
    let written = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(folder.log())
        .and_then(|mut file| file.write_all(b"x\n"));
    assert!(written.is_ok());
    let batch = follower.read();
    assert_eq!(texts(&batch), ["x"]);
    assert!(batch.restarted);
}

#[test]
fn a_missing_file_is_read_from_the_top_when_it_appears() {
    let folder = Folder::new();
    let mut follower = Follower::new(&folder.0, Start::End);
    let empty = follower.read();
    assert!(empty.lines.is_empty() && !empty.more);
    append(&folder.log(), b"Log Time: today\n[7:00:00] up\n");
    let batch = follower.read();
    assert_eq!(texts(&batch), ["Log Time: today", "[7:00:00] up"]);
    assert!(batch.restarted);
}

#[test]
fn starting_at_the_end_skips_what_is_there_and_any_half_line() {
    let folder = Folder::new();
    append(&folder.log(), b"old\nhalf");
    let mut follower = Follower::new(&folder.0, Start::End);
    assert!(follower.read().lines.is_empty());
    append(&folder.log(), b" done\nnew\n");
    assert_eq!(drain(&mut follower), ["new"]);
}

#[test]
fn a_huge_line_is_cut_and_the_next_line_survives() {
    let folder = Folder::new();
    let mut bytes = vec![b'z'; LINE_BYTES * 3];
    bytes.extend_from_slice(b"\nnext\n");
    append(&folder.log(), &bytes);
    let mut follower = Follower::new(&folder.0, Start::Top);
    let mut lines = Vec::new();
    loop {
        let batch = follower.read();
        lines.extend(batch.lines);
        if !batch.more {
            break;
        }
    }
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].text.len(), LINE_BYTES);
    assert!(lines[0].cut);
    assert_eq!(lines[1].text, "next");
    assert!(!lines[1].cut);
}

#[test]
fn a_long_backlog_drains_over_several_bounded_reads() {
    let folder = Folder::new();
    let total = BATCH_LINES * 2 + 5;
    let text: String = (0..total)
        .map(|n| format!("[10:00:00] line {n}\n"))
        .collect();
    append(&folder.log(), text.as_bytes());
    let mut follower = Follower::new(&folder.0, Start::Top);
    let first = follower.read();
    assert_eq!(first.lines.len(), BATCH_LINES);
    assert!(first.more);
    let mut all: Vec<String> = first.lines.into_iter().map(|line| line.text).collect();
    all.extend(drain(&mut follower));
    let expected: Vec<String> = (0..total).map(|n| format!("[10:00:00] line {n}")).collect();
    assert_eq!(all, expected);
}

#[test]
fn a_read_stops_at_its_byte_budget() {
    let folder = Folder::new();
    let line = format!("{}\n", "w".repeat(LINE_BYTES / 2));
    let count = READ_BYTES / line.len() + 3;
    append(&folder.log(), line.repeat(count).as_bytes());
    let mut follower = Follower::new(&folder.0, Start::Top);
    let first = follower.read();
    assert!(first.more);
    assert!(first.lines.len() < count);
    assert_eq!(first.lines.len() + drain(&mut follower).len(), count);
}

#[test]
fn bytes_that_are_not_utf8_do_not_stop_the_follower() {
    let folder = Folder::new();
    append(&folder.log(), b"\xff\xfe ok\nafter\n");
    let mut follower = Follower::new(&folder.0, Start::Top);
    let batch = follower.read();
    assert_eq!(batch.lines.len(), 2);
    assert!(batch.lines[0].text.ends_with(" ok"));
    assert_eq!(batch.lines[1].text, "after");
}
