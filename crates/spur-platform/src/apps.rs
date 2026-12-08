use crate::{OffMainThread, observe::Observers};
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSRunningApplication, NSWorkspace, NSWorkspaceApplicationKey,
    NSWorkspaceDidLaunchApplicationNotification, NSWorkspaceDidTerminateApplicationNotification,
};
use objc2_foundation::{NSNotification, NSString};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppEvent {
    Launched,
    Ended,
}

pub fn is_running(bundle_id: &str) -> bool {
    NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(bundle_id))
        .iter()
        .any(|app| !app.isTerminated())
}

pub struct AppWatch {
    _observers: Observers,
}

impl AppWatch {
    pub fn new(
        bundle_id: &str,
        changed: impl Fn(AppEvent) + 'static,
    ) -> Result<Self, OffMainThread> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        let wanted = NSString::from_str(bundle_id);
        let changed: Rc<dyn Fn(AppEvent)> = Rc::new(changed);
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        let mut observers = Observers::new();
        // SAFETY: AppKit defines this name as a constant string.
        let launched = unsafe { NSWorkspaceDidLaunchApplicationNotification };
        // SAFETY: AppKit defines this name as a constant string.
        let ended = unsafe { NSWorkspaceDidTerminateApplicationNotification };
        for (name, event) in [(launched, AppEvent::Launched), (ended, AppEvent::Ended)] {
            let wanted = wanted.clone();
            let changed = changed.clone();
            observers.add(
                center.clone(),
                name,
                Rc::new(move |note| {
                    if names(note, &wanted) {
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

fn names(note: &NSNotification, wanted: &NSString) -> bool {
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
        .and_then(|app| app.bundleIdentifier())
        .is_some_and(|id| id.isEqualToString(wanted))
}
