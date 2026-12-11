mod preview;

use crate::log;
pub use spur_platform::login::Status;
use std::sync::Arc;

// why: macOS's list of login items, which a test and a scene replace so neither touches the real one. Each call asks the system's own service and waits for its answer, as the menu bar's and the screen's calls do.
pub trait Service: Send + Sync {
    fn status(&self) -> Status;
    // why: asks for the change and reports nothing; `status` afterwards says whether it held.
    fn set(&self, open: bool);
}

pub struct Live;
impl Service for Live {
    fn status(&self) -> Status {
        spur_platform::login::status()
    }
    fn set(&self, open: bool) {
        if let Err(refused) = spur_platform::login::set(open) {
            log::event("login", format_args!("open at login {open}: {refused:?}"));
        }
    }
}

// why: what macOS was asked: to say what it holds, or to change it and then say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Read,
    Change(bool),
}

// why: a change macOS did not make, kept until the next answer so the row can say what to do instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    NotAdded,
    NotRemoved,
}

pub const TITLE: &str = "Open Musette at login";

// why: whether Musette opens at login is macOS's to keep, and the rider can change it under Login Items in System Settings, so nothing here is saved: the row shows the last answer, asked for each time Settings comes forward and after each change. Nothing is asked at launch, when a Mac that is still logging in answers slowly.
pub struct State {
    status: Status,
    problem: Option<Problem>,
    service: Option<Arc<dyn Service>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            status: Status::Unavailable,
            problem: None,
            service: None,
        }
    }
}

impl State {
    pub fn service(&mut self, service: Arc<dyn Service>) {
        self.service = Some(service);
    }

    // why: only a live launch asks macOS; a replay, a test, a scene and a measurement run have no service, and there the row says it is unavailable.
    pub fn enable(&mut self) {
        self.service(Arc::new(Live));
    }

    pub fn refresh(&mut self) {
        self.ask(Ask::Read);
    }

    // why: the switch. It shows macOS's answer to the change, never the change itself, so it can't show one that did not happen.
    pub fn set(&mut self, open: bool) {
        if self.can_change() {
            self.ask(Ask::Change(open));
        }
    }

    fn ask(&mut self, ask: Ask) {
        let Some(service) = self.service.clone() else {
            return;
        };
        if let Ask::Change(open) = ask {
            service.set(open);
        }
        self.land(ask, service.status());
    }

    // why: macOS is the one to believe: a change counts as made only when its answer says so, whatever the call returned.
    fn land(&mut self, asked: Ask, status: Status) {
        self.status = status;
        self.problem = match (asked, status) {
            (Ask::Change(true), Status::Off) => Some(Problem::NotAdded),
            (Ask::Change(false), Status::On) => Some(Problem::NotRemoved),
            (Ask::Read | Ask::Change(_), _) => None,
        };
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn problem(&self) -> Option<Problem> {
        self.problem
    }

    pub fn is_on(&self) -> bool {
        self.status == Status::On
    }

    // why: the switch is drawn unavailable by the same rule that makes a press do nothing.
    pub fn can_change(&self) -> bool {
        self.service.is_some() && self.status != Status::Unavailable
    }

    // why: the line under the row's title: what the switch does, or, when it can't do it, why and what the rider can do instead.
    pub fn note(&self) -> &'static str {
        match (self.status, self.problem) {
            (Status::Unavailable, _) => "Needs the signed app",
            (Status::NeedsApproval, _) => "Allow Musette under Login Items in System Settings",
            (Status::Off | Status::On, Some(Problem::NotAdded)) => {
                "macOS didn't allow it. Add Musette under Login Items in System Settings"
            }
            (Status::Off | Status::On, Some(Problem::NotRemoved)) => {
                "macOS didn't allow it. Remove Musette under Login Items in System Settings"
            }
            (Status::Off | Status::On, None) => "Starts in the menu bar, ready for Zwift",
        }
    }
}
