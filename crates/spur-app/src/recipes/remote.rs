mod fake;
mod view;

pub use fake::{Fake, Reply};

use crate::{jobs::Jobs, log};
use rune::{Story, Tx, Waker};
use serde::Deserialize;
use std::{io::Read, sync::Arc, time::Duration};

pub const MAX_RESPONSE: usize = 256 * 1024;
pub const ATTEMPTS: u32 = 3;
pub const FIRST_BACKOFF: Duration = Duration::from_millis(250);
const PATH: &str = "/articles";

// why: what a transport can say about a request it couldn't complete. It can't say the answer is too large or unreadable: `fetch` reads the answer and decides those itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Offline,
    TimedOut,
    Unavailable(u16),
    Refused(u16),
}

impl Refusal {
    pub fn retries(self) -> bool {
        matches!(self, Refusal::TimedOut | Refusal::Unavailable(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Offline,
    TimedOut,
    Unavailable(u16),
    Refused(u16),
    TooLarge,
    Unreadable,
    Interrupted,
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Failure {
        match refusal {
            Refusal::Offline => Failure::Offline,
            Refusal::TimedOut => Failure::TimedOut,
            Refusal::Unavailable(code) => Failure::Unavailable(code),
            Refusal::Refused(code) => Failure::Refused(code),
        }
    }
}

impl Failure {
    pub fn title(self) -> &'static str {
        match self {
            Failure::Offline => "You're offline",
            Failure::TimedOut
            | Failure::Unavailable(_)
            | Failure::Refused(_)
            | Failure::TooLarge
            | Failure::Unreadable
            | Failure::Interrupted => "Couldn't load articles",
        }
    }

    pub fn message(self) -> String {
        match self {
            Failure::Offline => "Connect to the internet, then try again.".into(),
            Failure::TimedOut => "The server didn't respond in time. Try again in a moment.".into(),
            Failure::Unavailable(code) => {
                format!("The server is having trouble (error {code}). Try again in a moment.")
            }
            Failure::Refused(code) => {
                format!(
                    "The server refused the request (error {code}). Check your account, then try again."
                )
            }
            Failure::TooLarge => format!(
                "The server sent more than {} KB, so the list wasn't loaded. Try again later.",
                MAX_RESPONSE / 1024
            ),
            Failure::Unreadable => "The server's answer couldn't be read. Try again later.".into(),
            Failure::Interrupted => "Loading stopped unexpectedly. Try again.".into(),
        }
    }
}

// why: the real client blocks on a socket inside a Latest job; the fake answers at once, so neither needs an async runtime. It hands back the answer to read, and `fetch` reads at most MAX_RESPONSE bytes of it, so the bound is applied in one place.
pub trait Transport: Send + Sync {
    fn get(&self, path: &str, cancelled: &dyn Fn() -> bool) -> Result<Box<dyn Read>, Refusal>;
    fn wait(&self, delay: Duration, cancelled: &dyn Fn() -> bool);
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Article {
    pub id: u64,
    pub title: String,
}

#[derive(Deserialize)]
struct Page {
    articles: Vec<Article>,
}

type Answer = Result<Vec<Article>, Failure>;

pub fn fetch(transport: &dyn Transport, cancelled: &dyn Fn() -> bool) -> Option<Answer> {
    let mut retries = 1..ATTEMPTS;
    let mut backoff = FIRST_BACKOFF;
    loop {
        if cancelled() {
            return None;
        }
        let refusal = match transport.get(PATH, cancelled) {
            Ok(body) => return Some(read(body)),
            Err(refusal) => refusal,
        };
        if !refusal.retries() || retries.next().is_none() {
            return Some(Err(refusal.into()));
        }
        transport.wait(backoff, cancelled);
        backoff = backoff.saturating_mul(2);
    }
}

fn read(body: Box<dyn Read>) -> Answer {
    let limit = u64::try_from(MAX_RESPONSE.saturating_add(1)).unwrap_or(u64::MAX);
    let mut bytes = Vec::new();
    if let Err(error) = body.take(limit).read_to_end(&mut bytes) {
        log::event("remote", format_args!("answer cut off: {error}"));
        return Err(Failure::Unreadable);
    }
    if bytes.len() > MAX_RESPONSE {
        return Err(Failure::TooLarge);
    }
    serde_json::from_slice::<Page>(&bytes)
        .map(|page| page.articles)
        .map_err(|error| {
            log::event("remote", format_args!("unreadable answer: {error}"));
            Failure::Unreadable
        })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Load {
    Loading,
    Ready(Vec<Article>),
    Failed(Failure),
}

pub struct State {
    pub load: Load,
    pub transport: Arc<dyn Transport>,
    // why: the selection is an article's id, so it stays on that article when a reload moves it.
    selected: Option<u64>,
    reads: Jobs<Answer>,
}

impl State {
    pub fn new(transport: Arc<dyn Transport>, waker: Waker) -> State {
        let mut s = State {
            load: Load::Loading,
            transport,
            selected: None,
            reads: Jobs::new(waker),
        };
        load(&mut s);
        s
    }

    pub fn is_busy(&self) -> bool {
        self.reads.is_busy()
    }

    fn articles(&self) -> &[Article] {
        match &self.load {
            Load::Ready(articles) => articles,
            Load::Loading | Load::Failed(_) => &[],
        }
    }
}

pub fn load(s: &mut State) {
    s.load = Load::Loading;
    let transport = s.transport.clone();
    s.reads.start((), move |cancel| {
        fetch(transport.as_ref(), &|| cancel.is_cancelled())
    });
}

pub fn poll(s: &mut State, tx: &mut Tx) -> bool {
    let Some(((), answer)) = s.reads.take() else {
        return false;
    };
    s.load = match answer.unwrap_or(Err(Failure::Interrupted)) {
        Ok(articles) => Load::Ready(articles),
        Err(failure) => Load::Failed(failure),
    };
    tx.instant();
    true
}

fn next(s: &mut State, fake: Fake) {
    s.transport = Arc::new(fake);
    load(s);
}

pub fn story(name: &'static str, waker: Waker) -> Story<State> {
    let init = move || State::new(Arc::new(Fake::answering()), waker.clone());
    Story::new(name, init, |s, cx| view::view(s, super::palette(cx)))
        .poll(|s, _, tx| poll(s, tx))
        .trigger('s', "Answer the next request", |s, _| {
            next(s, Fake::answering());
        })
        .trigger('f', "Fail every attempt of the next request", |s, _| {
            next(s, Fake::failing());
        })
        .trigger('o', "Be offline for the next request", |s, _| {
            next(s, Fake::new([Reply::Fail(Refusal::Offline)]));
        })
        .trigger('b', "Send too much for the next request", |s, _| {
            next(s, Fake::new([Reply::Oversized]));
        })
}
