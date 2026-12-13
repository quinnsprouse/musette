use crate::{OffMainThread, observe::Observers};
use dispatch2::{DispatchQueue, DispatchTime, MainThreadBound};
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSRunningApplication, NSWorkspace, NSWorkspaceApplicationKey,
    NSWorkspaceDidLaunchApplicationNotification, NSWorkspaceDidTerminateApplicationNotification,
};
use objc2_foundation::NSNotification;
use std::{cell::Cell, rc::Rc};
mod process;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppEvent {
    Launched,
    Ended,
}

// why: which app is meant. An app in a bundle is known by its identifier. A bare program has none, so it is known by its program file's name: Zwift's game is started by its launcher as a bare program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub bundle_ids: &'static [&'static str],
    pub programs: &'static [&'static str],
}

impl Wanted {
    fn is(&self, app: &NSRunningApplication) -> bool {
        app.bundleIdentifier()
            .is_some_and(|id| self.bundle_ids.contains(&id.to_string().as_str()))
            || app
                .executableURL()
                .and_then(|url| url.lastPathComponent())
                .is_some_and(|name| self.programs.contains(&name.to_string().as_str()))
    }
}

pub fn is_running(wanted: Wanted) -> bool {
    running_pid(wanted).is_some()
}

pub(super) fn running_pid(wanted: Wanted) -> Option<i32> {
    NSWorkspace::sharedWorkspace()
        .runningApplications()
        .iter()
        .find(|app| !app.isTerminated() && wanted.is(app))
        .map(|app| app.processIdentifier())
        .filter(|pid| *pid > 0)
        .or_else(|| process::find(wanted.programs))
}

// why: Zwift's bare game can start without an AppKit launch notification. Reconcile on the main queue even if the overlay is asleep. The queued check owns no watch or window.
const RECHECK_NS: i64 = 2_000_000_000;

struct Presence {
    wanted: Wanted,
    running: Cell<bool>,
    changed: Rc<dyn Fn(AppEvent)>,
}

impl Presence {
    fn reconcile(&self) {
        let now = is_running(self.wanted);
        if self.running.replace(now) != now {
            (self.changed)(if now {
                AppEvent::Launched
            } else {
                AppEvent::Ended
            });
        }
    }

    fn schedule(this: &Rc<Self>, mtm: MainThreadMarker) {
        let weak = MainThreadBound::new(Rc::downgrade(this), mtm);
        let when = DispatchTime::NOW.time(RECHECK_NS);
        let _scheduled = DispatchQueue::main().after(when, move || {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            if let Some(watch) = weak.get(mtm).upgrade() {
                watch.reconcile();
                Self::schedule(&watch, mtm);
            }
        });
    }
}

pub struct AppWatch {
    _observers: Observers,
    _presence: Rc<Presence>,
}

impl AppWatch {
    pub fn new(
        wanted: Wanted,
        changed: impl Fn(AppEvent) + 'static,
    ) -> Result<Self, OffMainThread> {
        MainThreadMarker::new().ok_or(OffMainThread)?;
        Self::following(wanted, is_running(wanted), changed)
    }

    pub fn following(
        wanted: Wanted,
        running: bool,
        changed: impl Fn(AppEvent) + 'static,
    ) -> Result<Self, OffMainThread> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        let presence = Rc::new(Presence {
            wanted,
            running: Cell::new(running),
            changed: Rc::new(changed),
        });
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        let mut observers = Observers::new();
        // SAFETY: AppKit defines this name as a constant string.
        let launched = unsafe { NSWorkspaceDidLaunchApplicationNotification };
        // SAFETY: AppKit defines this name as a constant string.
        let ended = unsafe { NSWorkspaceDidTerminateApplicationNotification };
        for name in [launched, ended] {
            let presence = Rc::clone(&presence);
            observers.add(
                center.clone(),
                name,
                Rc::new(move |note| {
                    if names(note, wanted) {
                        presence.reconcile();
                    }
                }),
                mtm,
            );
        }
        presence.reconcile();
        Presence::schedule(&presence, mtm);
        Ok(Self {
            _observers: observers,
            _presence: presence,
        })
    }
}

fn names(note: &NSNotification, wanted: Wanted) -> bool {
    let Some(info) = note.userInfo() else {
        return false;
    };
    // SAFETY: AppKit defines this key as a constant string.
    let key = unsafe { NSWorkspaceApplicationKey };
    let Some(app) = info.objectForKey(key) else {
        return false;
    };
    app.downcast::<NSRunningApplication>()
        .ok()
        .is_some_and(|app| wanted.is(&app))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    ScreenRecording,
    Bluetooth,
    BluetoothPrivacy,
}

pub fn open_access(pane: Access) -> bool {
    use objc2_foundation::{NSString, NSURL};
    let address = match pane {
        Access::ScreenRecording => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
        }
        Access::BluetoothPrivacy => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Bluetooth"
        }
        Access::Bluetooth => "x-apple.systempreferences:com.apple.BluetoothSettings",
    };
    NSURL::URLWithString(&NSString::from_str(address))
        .is_some_and(|url| NSWorkspace::sharedWorkspace().openURL(&url))
}
