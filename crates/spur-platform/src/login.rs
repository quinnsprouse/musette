use objc2::rc::autoreleasepool;
use objc2_foundation::NSBundle;
use objc2_service_management::{SMAppService, SMAppServiceStatus};

// why: whether macOS opens the app when the person logs in. macOS keeps the answer and the person can change it under Login Items in System Settings, so it is asked for each time and nothing here remembers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    // why: a test, a story or `cargo run` is no app bundle, and macOS opens only a bundle at login; nothing is asked of it there.
    Unavailable,
    Off,
    On,
    // why: asked for, and held back until the person allows the app under Login Items in System Settings.
    NeedsApproval,
}

// why: a change macOS would not make, with the code of its error for the log; `status` says what holds afterwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    NotInBundle,
    System(isize),
}

const BUNDLE_KIND: &str = ".app";

pub fn in_bundle() -> bool {
    let bundle = NSBundle::mainBundle();
    bundle.bundleIdentifier().is_some() && bundle.bundlePath().to_string().ends_with(BUNDLE_KIND)
}

// why: macOS answers "not found" for an app it has never been asked to open, so that reads as off, and so does a number a later macOS adds.
pub fn status_of(raw: isize) -> Status {
    match SMAppServiceStatus(raw) {
        SMAppServiceStatus::Enabled => Status::On,
        SMAppServiceStatus::RequiresApproval => Status::NeedsApproval,
        _ => Status::Off,
    }
}

// why: asks the system's own service and waits for its answer, which takes it a moment, so the app asks only when Settings comes forward or its switch is pressed. The pool is for a caller whose thread has none for what Objective-C hands back.
pub fn status() -> Status {
    if !in_bundle() {
        return Status::Unavailable;
    }
    autoreleasepool(|_| {
        // SAFETY: a class method with no arguments that returns the service for this app's own bundle, from any thread.
        let service = unsafe { SMAppService::mainAppService() };
        // SAFETY: the service is alive, and reading its status takes no arguments and changes nothing.
        let raw = unsafe { service.status() };
        status_of(raw.0)
    })
}

// why: on adds the app to the person's login items and off takes it out; macOS shows its own notice the first time.
pub fn set(open: bool) -> Result<(), Refused> {
    if !in_bundle() {
        return Err(Refused::NotInBundle);
    }
    autoreleasepool(|_| {
        // SAFETY: a class method with no arguments that returns the service for this app's own bundle, from any thread.
        let service = unsafe { SMAppService::mainAppService() };
        let changed = if open {
            // SAFETY: the service is alive; the call takes only the error it may hand back, which the binding owns.
            unsafe { service.registerAndReturnError() }
        } else {
            // SAFETY: the service is alive; the call takes only the error it may hand back, which the binding owns.
            unsafe { service.unregisterAndReturnError() }
        };
        changed.map_err(|error| Refused::System(error.code()))
    })
}
