mod install;
mod metrics;
mod scenes;
pub mod service;
mod view;
use crate::{jobs::Jobs, log};
pub use install::Step;
use rune::{Tx, Waker};
pub use scenes::SCENES;
use service::Transport;
use spur_core::Version;
use std::{
    sync::Arc,
    time::{Duration, SystemTime},
};
pub use view::{dialog, sidebar};

const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub url: String,
    pub notes: String,
    pub archive: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Offline,
    TimedOut,
    Unavailable,
    Refused,
    TooLarge,
    Unreadable,
    Interrupted,
    Unopened,
    Uninstalled,
}
impl From<spur_platform::update::Refusal> for Failure {
    fn from(value: spur_platform::update::Refusal) -> Self {
        use spur_platform::update::Refusal as R;
        match value {
            R::Offline => Self::Offline,
            R::TimedOut => Self::TimedOut,
            R::Unavailable => Self::Unavailable,
            R::Refused => Self::Refused,
            R::TooLarge => Self::TooLarge,
            R::Interrupted => Self::Interrupted,
        }
    }
}
impl Failure {
    pub fn title(self) -> &'static str {
        match self {
            Self::Offline => "You're offline",
            Self::Unopened => "Couldn't open the download page",
            Self::Uninstalled => "Couldn't install the update",
            Self::TimedOut
            | Self::Unavailable
            | Self::Refused
            | Self::TooLarge
            | Self::Unreadable
            | Self::Interrupted => "Couldn't check for updates",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::Offline => "Connect to the internet, then try again.",
            Self::TimedOut => "The server didn't answer in time. Try again in a moment.",
            Self::Unavailable => "The server is having trouble. Try again in a moment.",
            Self::Refused => "The request was refused. Try again later.",
            Self::TooLarge => "The update feed was too large. Try again later.",
            Self::Unreadable => "The update feed couldn't be read. Try again later.",
            Self::Interrupted => "The check stopped unexpectedly. Try again.",
            Self::Unopened => "Your browser didn't open. Try again.",
            Self::Uninstalled => "Download it from the website instead.",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Load {
    Idle,
    Checking,
    Current,
    Available,
    Installing,
    Failed(Failure),
}
pub struct State {
    pub load: Load,
    pub available: Option<Release>,
    pub open: bool,
    source: Option<Arc<dyn Transport>>,
    // why: each check carries whether the person asked for it, so only an answer they are waiting for changes what the dialog says.
    reads: Jobs<Result<Release, Failure>, bool>,
    opens: Jobs<Result<(), Failure>>,
    installs: Jobs<Result<(), Failure>>,
    step: Option<Step>,
    // why: the wall clock counts the hours a Mac sleeps and Instant doesn't, so a laptop that sleeps each night still checks daily. A clock that was set back counts as due.
    checked: Option<SystemTime>,
    // why: set by each check that answered, until `report` has handed its answer on; the pill offers a version again each time the checker reports it.
    answered: bool,
}
impl State {
    pub fn new(waker: Waker) -> Self {
        Self {
            load: Load::Idle,
            available: None,
            open: false,
            source: None,
            reads: Jobs::new(waker.clone()),
            opens: Jobs::new(waker.clone()),
            installs: Jobs::new(waker),
            step: None,
            checked: None,
            answered: false,
        }
    }
    pub fn source(&mut self, source: Arc<dyn Transport>) {
        self.source = Some(source);
    }
    pub fn enable(&mut self) {
        if let Some(feed) = crate::UPDATE_FEED {
            self.source(Arc::new(service::Live(feed)));
            self.checked = Some(SystemTime::now());
            self.check(false);
        }
    }
    pub fn check(&mut self, requested: bool) {
        let Some(source) = self.source.clone() else {
            return;
        };
        // why: an install in flight owns what the dialog says until it ends.
        if self.installs.is_busy() {
            return;
        }
        if requested {
            self.open = true;
            self.load = Load::Checking;
        }
        self.reads.start(requested, move |cancel| {
            if cancel.is_cancelled() {
                return None;
            }
            Some(
                source
                    .get(&|| cancel.is_cancelled())
                    .and_then(|bytes| service::decode(&bytes)),
            )
        });
    }
    pub fn reveal(&mut self) {
        if self.available.is_some() {
            self.load = Load::Available;
            self.open = true;
        }
    }
    pub fn close(&mut self) {
        self.open = false;
    }
    pub fn download(&mut self) {
        let (Some(release), Some(source)) = (&self.available, self.source.clone()) else {
            return;
        };
        if self.opens.is_busy() {
            return;
        }
        let url = release.url.clone();
        self.opens.start((), move |_| Some(source.open(&url)));
        self.close();
    }
    // why: what the last check found, once for each check: the newer version, or none. `app::poll` hands it to the overlay, which offers it in the pill and the menu.
    pub fn report(&mut self) -> Option<Option<Version>> {
        let newer = self.available.as_ref().map(|release| release.version);
        std::mem::take(&mut self.answered).then_some(newer)
    }
    pub fn is_busy(&self) -> bool {
        self.reads.is_busy() || self.opens.is_busy() || self.installs.is_busy()
    }
    pub fn poll(&mut self, tx: &mut Tx) -> bool {
        if let Some(checked) = self.checked {
            let left = checked
                .elapsed()
                .ok()
                .and_then(|waited| CHECK_INTERVAL.checked_sub(waited))
                .filter(|left| !left.is_zero());
            if left.is_none() {
                self.checked = Some(SystemTime::now());
                if !self.open && !self.is_busy() {
                    self.check(false);
                }
            }
            tx.wake_after(left.unwrap_or(CHECK_INTERVAL));
        }
        let mut changed = false;
        if let Some((requested, result)) = self.reads.take() {
            self.publish(requested, result.unwrap_or(Err(Failure::Interrupted)));
            changed = true;
        }
        if let Some(((), result)) = self.opens.take() {
            if let Err(error) = result.unwrap_or(Err(Failure::Interrupted)) {
                log::event("update", format_args!("open failed: {error:?}"));
                self.load = Load::Failed(Failure::Unopened);
                self.open = true;
            }
            changed = true;
        }
        if let Some(((), result)) = self.installs.take() {
            self.installed(result.unwrap_or(Err(Failure::Interrupted)));
            changed = true;
        }
        if changed {
            tx.instant();
        }
        changed
    }
    pub(super) fn publish(&mut self, requested: bool, result: Result<Release, Failure>) {
        match result {
            Ok(release) => {
                let current = crate::VERSION
                    .parse::<Version>()
                    .unwrap_or(Version(0, 0, 0));
                self.available = (release.version > current).then_some(release);
                if let Some(newer) = &self.available {
                    log::event("update", format_args!("{} is available", newer.version));
                }
                self.answered = true;
                self.load = if self.available.is_some() {
                    Load::Available
                } else {
                    Load::Current
                };
            }
            Err(error) => {
                log::event("update", format_args!("check failed: {error:?}"));
                // why: a check nobody asked for needs nothing from the person when it fails, and must not replace what an open dialog shows.
                if requested {
                    self.load = Load::Failed(error);
                }
            }
        }
    }
}

pub fn requested(s: &mut super::State, tx: &mut Tx) {
    if !s.is_modal() {
        s.update.check(true);
        tx.instant();
    }
}
