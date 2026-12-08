use super::{ATTEMPTS, Refusal, Transport};
use std::{
    io::{self, Read},
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

const ARTICLES: &str = r#"{"articles": [
    {"id": 1, "title": "Field notes from the spring survey"},
    {"id": 2, "title": "How the archive is organized"},
    {"id": 3, "title": "Reading the tide tables"},
    {"id": 4, "title": "A short history of the lighthouse"},
    {"id": 5, "title": "Volunteer schedule for June"},
    {"id": 6, "title": "Notes on the new trail markers"}
]}"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Answer,
    Oversized,
    Fail(Refusal),
}

pub struct Fake {
    script: Vec<Reply>,
    calls: AtomicUsize,
    waited_ms: AtomicU64,
    served: Arc<AtomicUsize>,
}

// why: an answer counts the bytes taken from it, so a test can see how much of an endless answer the reader took.
struct Counted<R> {
    answer: R,
    served: Arc<AtomicUsize>,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = self.answer.read(buf)?;
        self.served.fetch_add(read, Ordering::Relaxed);
        Ok(read)
    }
}

impl Fake {
    pub fn new(script: impl IntoIterator<Item = Reply>) -> Fake {
        Fake {
            script: script.into_iter().collect(),
            calls: AtomicUsize::new(0),
            waited_ms: AtomicU64::new(0),
            served: Arc::default(),
        }
    }

    pub fn answering() -> Fake {
        Fake::new([])
    }

    pub fn failing() -> Fake {
        Fake::new((0..ATTEMPTS).map(|_| Reply::Fail(Refusal::Unavailable(503))))
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::Relaxed)
    }

    pub fn waited(&self) -> Duration {
        Duration::from_millis(self.waited_ms.load(Ordering::Relaxed))
    }

    pub fn served(&self) -> usize {
        self.served.load(Ordering::Relaxed)
    }

    fn counted(&self, answer: impl Read + 'static) -> Box<dyn Read> {
        Box::new(Counted {
            answer,
            served: self.served.clone(),
        })
    }
}

impl Transport for Fake {
    fn get(&self, _path: &str, _cancelled: &dyn Fn() -> bool) -> Result<Box<dyn Read>, Refusal> {
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        match self.script.get(call).copied().unwrap_or(Reply::Answer) {
            Reply::Answer => Ok(self.counted(ARTICLES.as_bytes())),
            Reply::Oversized => Ok(self.counted(io::repeat(b' '))),
            Reply::Fail(refusal) => Err(refusal),
        }
    }

    fn wait(&self, delay: Duration, _cancelled: &dyn Fn() -> bool) {
        let ms = u64::try_from(delay.as_millis()).unwrap_or(u64::MAX);
        self.waited_ms.fetch_add(ms, Ordering::Relaxed);
    }
}
