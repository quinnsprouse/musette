use spur_core::zwift_hud::{self, Interval, Label};
use spur_platform::window_text;

use super::{Handle, Overlay, ZWIFT};
use crate::app::Pref;
use spur_core::ride::{Phase, Shown, Snapshot};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

// why: no recognized text is retained in the overlay, sent to the journal or used as a file name.
pub fn read_interval(labels: &[window_text::Label]) -> Option<Interval> {
    zwift_hud::read(labels.iter().map(|label| Label {
        text: &label.text,
        center_x: label.center_x,
        center_y: label.center_y,
        height: label.height,
    }))
}

pub const READ_WINDOW: Pref<bool> = Pref::new("read_zwift_window");
pub const MAX_FRAME_AGE_MS: u64 = 2_500;
const SAMPLE_MS: u64 = 1_000;
const RETRY_MS: u64 = 4_000;
const TIMEOUT_MS: u64 = 60_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowState {
    #[default]
    Unavailable,
    Off,
    On,
    Permission,
    NoWindow,
    NoInterval,
    Failed,
}

impl WindowState {
    fn enabled(self) -> bool {
        matches!(
            self,
            Self::On | Self::NoWindow | Self::NoInterval | Self::Failed
        )
    }
}

pub type Observation = Result<Option<Interval>, window_text::Failure>;
pub type RequestWindow = Arc<dyn Fn(Request) + Send + Sync>;

#[derive(Clone)]
pub struct Request {
    pub at_ms: u64,
    active: Arc<AtomicBool>,
}

impl Request {
    pub fn active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }
}

pub(super) fn attach(handle: &Handle, enabled: bool) {
    let target = handle.clone();
    let ask: RequestWindow = Arc::new(move |request| {
        let target = target.clone();
        window_text::read(ZWIFT, Arc::clone(&request.active), move |answer| {
            if !request.active() {
                return;
            }
            let request = request.clone();
            let answer = answer.map(|labels| read_interval(&labels));
            target.update_if(move |s: &mut Overlay, tx| s.receive_window(&request, answer, tx));
        });
    });
    handle.update_if(move |s, tx| s.attach_window(ask, enabled, tx));
}

#[derive(Default)]
pub(super) struct WindowReader {
    pub state: WindowState,
    pub ask: Option<RequestWindow>,
    pending: Option<Request>,
    next: Option<u64>,
    latest: Option<(u64, Interval)>,
}

impl WindowReader {
    pub fn reset(&mut self) {
        self.latest = None;
        self.next = None;
        if let Some(request) = self.pending.take() {
            request.active.store(false, Ordering::Release);
        }
        if self.state.enabled() {
            self.state = WindowState::On;
        }
    }

    pub fn wake(&self) -> Option<u64> {
        let expires = self
            .latest
            .map(|(at, _)| at.saturating_add(MAX_FRAME_AGE_MS));
        self.next.into_iter().chain(expires).min()
    }

    pub fn accept(&mut self, request: &Request, result: Observation, now: u64) -> bool {
        if !self
            .pending
            .as_ref()
            .is_some_and(|active| Arc::ptr_eq(&active.active, &request.active))
        {
            return false;
        }
        self.reset();
        if now < request.at_ms || now.saturating_sub(request.at_ms) >= MAX_FRAME_AGE_MS {
            return true;
        }
        self.state = match result {
            Ok(Some(interval)) => {
                self.latest = Some((request.at_ms, interval));
                WindowState::On
            }
            Ok(None) => WindowState::NoInterval,
            Err(window_text::Failure::Permission) => WindowState::Permission,
            Err(window_text::Failure::NoWindow) => WindowState::NoWindow,
            Err(window_text::Failure::Image | window_text::Failure::Recognition) => {
                WindowState::Failed
            }
        };
        let delay = match self.state {
            WindowState::On | WindowState::NoInterval => SAMPLE_MS,
            WindowState::Unavailable
            | WindowState::Off
            | WindowState::Permission
            | WindowState::NoWindow
            | WindowState::Failed => RETRY_MS,
        };
        self.next = self
            .state
            .enabled()
            .then(|| request.at_ms.saturating_add(delay));
        true
    }

    // why: sample a single window only when the pill can use it. Both the deadline and the freshness limit start before the asynchronous request, so a slow reply cannot revive an old interval.
    pub fn settle(&mut self, snapshot: &mut Snapshot, now: u64) {
        let missing = !matches!(snapshot.power, Shown::Fresh(_));
        let needs_interval = matches!(snapshot.phase, Phase::NumbersOnly(_));
        let needs_power = missing && matches!(snapshot.phase, Phase::Workout(_));
        if !self.state.enabled() || snapshot.hidden || !(needs_interval || needs_power) {
            self.reset();
            return;
        }
        if let Some((at, interval)) = self.latest {
            if now < at || now.saturating_sub(at) >= MAX_FRAME_AGE_MS {
                self.latest = None;
            } else {
                if needs_interval {
                    snapshot.interval = Some(interval);
                }
                if missing
                    && !interval.paused
                    && let Some(watts) = interval.power
                {
                    snapshot.power = Shown::Fresh(watts);
                    snapshot.window_power = true;
                }
            }
        }
        if self.next.is_some_and(|due| now < due) {
            return;
        }
        if self.pending.is_some() {
            self.reset();
        }
        if let Some(ask) = &self.ask {
            let request = Request {
                at_ms: now,
                active: Arc::new(AtomicBool::new(true)),
            };
            self.pending = Some(request.clone());
            self.next = Some(now.saturating_add(TIMEOUT_MS));
            ask(request);
        }
    }
}

impl Drop for WindowReader {
    fn drop(&mut self) {
        self.reset();
    }
}
