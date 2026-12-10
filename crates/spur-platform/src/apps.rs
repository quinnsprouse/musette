use crate::{OffMainThread, observe::Observers};
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSRunningApplication, NSWorkspace, NSWorkspaceApplicationKey,
    NSWorkspaceDidLaunchApplicationNotification, NSWorkspaceDidTerminateApplicationNotification,
};
use objc2_foundation::NSNotification;
use std::rc::Rc;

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
        match app.bundleIdentifier() {
            Some(id) => self.bundle_ids.contains(&id.to_string().as_str()),
            None => app
                .executableURL()
                .and_then(|url| url.lastPathComponent())
                .is_some_and(|name| self.programs.contains(&name.to_string().as_str())),
        }
    }
}

pub fn is_running(wanted: Wanted) -> bool {
    NSWorkspace::sharedWorkspace()
        .runningApplications()
        .iter()
        .any(|app| !app.isTerminated() && wanted.is(&app))
}

pub struct AppWatch {
    _observers: Observers,
}

impl AppWatch {
    pub fn new(
        wanted: Wanted,
        changed: impl Fn(AppEvent) + 'static,
    ) -> Result<Self, OffMainThread> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        let changed: Rc<dyn Fn(AppEvent)> = Rc::new(changed);
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        let mut observers = Observers::new();
        // SAFETY: AppKit defines this name as a constant string.
        let launched = unsafe { NSWorkspaceDidLaunchApplicationNotification };
        // SAFETY: AppKit defines this name as a constant string.
        let ended = unsafe { NSWorkspaceDidTerminateApplicationNotification };
        for (name, event) in [(launched, AppEvent::Launched), (ended, AppEvent::Ended)] {
            let changed = changed.clone();
            observers.add(
                center.clone(),
                name,
                Rc::new(move |note| {
                    if names(note, wanted) {
                        changed(event);
                    }
                }),
                mtm,
            );
        }
        Ok(Self {
            _observers: observers,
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
