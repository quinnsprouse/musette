use rune::{Latest, Waker};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

// why: one kind of background work, newest first, built from the waker its answers wake the window with. A newer start supersedes the job in flight, which sees it through Cancel; `take` hands back what the newest job was asked with and how it ended, including a job that ended with no answer, which Latest settles without an answer or a wake.
pub struct Jobs<Out: Send + 'static, In = ()> {
    latest: Latest<Out>,
    generation: Arc<AtomicU64>,
    asked: Option<In>,
}

#[derive(Clone, Debug)]
pub struct Cancel {
    generation: Arc<AtomicU64>,
    mine: u64,
}

impl Cancel {
    pub fn is_cancelled(&self) -> bool {
        self.generation.load(Ordering::Relaxed) != self.mine
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lost;

impl<Out: Send + 'static, In> Jobs<Out, In> {
    pub fn new(waker: Waker) -> Self {
        Jobs {
            latest: Latest::new(waker),
            generation: Arc::default(),
            asked: None,
        }
    }

    pub fn start(&mut self, input: In, work: impl FnOnce(&Cancel) -> Option<Out> + Send + 'static) {
        let mine = self
            .generation
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1);
        let cancel = Cancel {
            generation: self.generation.clone(),
            mine,
        };
        self.asked = Some(input);
        self.latest.request_opt((), move |()| work(&cancel));
    }

    pub fn cancel(&mut self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
        self.latest.cancel();
        self.asked = None;
    }

    pub fn asked(&self) -> Option<&In> {
        self.asked.as_ref()
    }

    pub fn is_busy(&self) -> bool {
        self.asked.is_some()
    }

    pub fn take(&mut self) -> Option<(In, Result<Out, Lost>)> {
        if self.latest.is_pending() {
            return None;
        }
        let input = self.asked.take()?;
        Some((input, self.latest.take().ok_or(Lost)))
    }
}
