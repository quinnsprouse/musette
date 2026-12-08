use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

mod lines;
use lines::Pending;

// why: Zwift names its live log this in its Logs folder and renames the old one at launch.
pub const LOG_FILE: &str = "Log.txt";
pub const READ_BYTES: usize = 64 * 1024;
pub const LINE_BYTES: usize = 4 * 1024;
pub const BATCH_LINES: usize = 512;
const CHUNK: usize = 8 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Top,
    End,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    // why: Rune's clock inside an update is the last drawn frame, so the app needs the moment the bytes were read.
    pub read_at_ms: u64,
    // why: a line longer than LINE_BYTES keeps its start and loses the rest.
    pub cut: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Batch {
    pub lines: Vec<Line>,
    pub more: bool,
    // why: every line in this batch comes from the top of a new or rewritten file, so the reader drops what it knew of the old one.
    pub restarted: bool,
}

type Identity = (u64, u64);

struct Open {
    file: File,
    identity: Identity,
    offset: u64,
}

enum AtPath {
    Same,
    Missing,
    Replaced,
}

pub struct Follower {
    path: PathBuf,
    start: Option<Start>,
    open: Option<Open>,
    pending: Pending,
}

impl Follower {
    pub fn new(folder: &Path, start: Start) -> Self {
        Self {
            path: folder.join(LOG_FILE),
            start: Some(start),
            open: None,
            pending: Pending::default(),
        }
    }

    pub fn read(&mut self) -> Batch {
        let mut batch = Batch::default();
        let mut budget = READ_BYTES;
        loop {
            if self.open.is_none() && !self.reopen(&mut batch) {
                return batch;
            }
            if self.truncated() {
                if !batch.lines.is_empty() {
                    batch.more = true;
                    return batch;
                }
                self.rewind(&mut batch);
            }
            if !self.drain(&mut batch, &mut budget) {
                batch.more = true;
                return batch;
            }
            match self.path_state() {
                AtPath::Same | AtPath::Missing => return batch,
                AtPath::Replaced => {
                    // why: the renamed file is finished, so a last line with no newline is still a line.
                    self.pending.flush(now_ms(), &mut batch.lines);
                    if !batch.lines.is_empty() {
                        batch.more = true;
                        return batch;
                    }
                    self.open = None;
                }
            }
        }
    }

    fn reopen(&mut self, batch: &mut Batch) -> bool {
        let start = self.start.take().unwrap_or(Start::Top);
        let Ok(mut file) = File::open(&self.path) else {
            return false;
        };
        let Ok(meta) = file.metadata() else {
            return false;
        };
        let len = meta.len();
        self.pending.clear();
        let offset = match start {
            Start::Top => 0,
            Start::End => {
                self.pending.skip_to_newline(ends_mid_line(&mut file, len));
                len
            }
        };
        if file.seek(SeekFrom::Start(offset)).is_err() {
            return false;
        }
        batch.restarted = start == Start::Top;
        self.open = Some(Open {
            file,
            identity: (meta.dev(), meta.ino()),
            offset,
        });
        true
    }

    fn truncated(&self) -> bool {
        self.open.as_ref().is_some_and(|open| {
            open.file
                .metadata()
                .is_ok_and(|meta| meta.len() < open.offset)
        })
    }

    fn rewind(&mut self, batch: &mut Batch) {
        let Some(open) = &mut self.open else {
            return;
        };
        if open.file.seek(SeekFrom::Start(0)).is_err() {
            self.open = None;
            return;
        }
        open.offset = 0;
        self.pending.clear();
        batch.restarted = true;
    }

    // why: returns false when a limit stopped it before the end of the file.
    fn drain(&mut self, batch: &mut Batch, budget: &mut usize) -> bool {
        let Some(open) = &mut self.open else {
            return true;
        };
        let mut chunk = [0_u8; CHUNK];
        loop {
            if batch.lines.len() >= BATCH_LINES {
                return false;
            }
            if *budget == 0 {
                return open
                    .file
                    .metadata()
                    .map_or(true, |meta| meta.len() <= open.offset);
            }
            let want = (*budget).min(CHUNK);
            let Some(buffer) = chunk.get_mut(..want) else {
                return true;
            };
            let read = match open.file.read(buffer) {
                Ok(0) | Err(_) => return true,
                Ok(read) => read,
            };
            let read_at = now_ms();
            let bytes = buffer.get(..read).unwrap_or_default();
            let used = self
                .pending
                .take(bytes, read_at, &mut batch.lines, BATCH_LINES);
            *budget = budget.saturating_sub(used);
            let used = u64::try_from(used).unwrap_or(u64::MAX);
            open.offset = open.offset.saturating_add(used);
            if used < u64::try_from(read).unwrap_or(u64::MAX) {
                // why: the batch filled mid-chunk; the rest is read again next time rather than held in memory.
                if open.file.seek(SeekFrom::Start(open.offset)).is_err() {
                    self.open = None;
                }
                return false;
            }
        }
    }

    fn path_state(&self) -> AtPath {
        let Some(open) = &self.open else {
            return AtPath::Missing;
        };
        match std::fs::metadata(&self.path) {
            Ok(meta) if (meta.dev(), meta.ino()) == open.identity => AtPath::Same,
            Ok(_) => AtPath::Replaced,
            Err(_) => AtPath::Missing,
        }
    }
}

fn ends_mid_line(file: &mut File, len: u64) -> bool {
    let Some(last) = len.checked_sub(1) else {
        return false;
    };
    let mut byte = [0_u8; 1];
    file.seek(SeekFrom::Start(last)).is_ok() && file.read_exact(&mut byte).is_ok() && byte != *b"\n"
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}
