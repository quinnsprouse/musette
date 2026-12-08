use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

// why: a journal line is one small JSON object; anything longer is a bug, so it is refused whole rather than written in part.
pub const MAX_LINE_BYTES: usize = 1024;
// why: a ride writes a few lines a second for a few hours, a few megabytes; past this the file stops growing, so a journal left on can never fill the disk.
pub const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalError {
    Open(ErrorKind),
    LineTooLong,
    // why: a line break inside a line would split one record into two broken ones.
    LineBreak,
    Full,
    Write(ErrorKind),
}

// why: append-only and bounded. Each line goes out in one short `write`, so the main thread never waits long, and a failure is counted, never retried.
pub struct Journal {
    file: File,
    path: PathBuf,
    written: u64,
    failures: u64,
}

impl Journal {
    // why: `create_new`, so a second journal started in the same second never writes over the first.
    pub fn create(folder: &Path, name: &str) -> Result<Self, JournalError> {
        std::fs::create_dir_all(folder).map_err(|error| JournalError::Open(error.kind()))?;
        let path = folder.join(name);
        let file = OpenOptions::new()
            .create_new(true)
            .append(true)
            .open(&path)
            .map_err(|error| JournalError::Open(error.kind()))?;
        Ok(Self {
            file,
            path,
            written: 0,
            failures: 0,
        })
    }

    pub fn write_line(&mut self, line: &str) -> Result<(), JournalError> {
        let result = self.append(line);
        if result.is_err() {
            self.failures = self.failures.saturating_add(1);
        }
        result
    }

    fn append(&mut self, line: &str) -> Result<(), JournalError> {
        if line.contains('\n') {
            return Err(JournalError::LineBreak);
        }
        let length = line.len().saturating_add(1);
        if length > MAX_LINE_BYTES {
            return Err(JournalError::LineTooLong);
        }
        let grown = self
            .written
            .saturating_add(u64::try_from(length).unwrap_or(u64::MAX));
        if grown > MAX_FILE_BYTES {
            return Err(JournalError::Full);
        }
        let mut bytes = Vec::with_capacity(length);
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
        self.file
            .write_all(&bytes)
            .map_err(|error| JournalError::Write(error.kind()))?;
        self.written = grown;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn written(&self) -> u64 {
        self.written
    }

    pub fn failures(&self) -> u64 {
        self.failures
    }
}
