mod vision;
#[cfg(debug_assertions)]
pub use vision::replay;

use crate::apps::{Wanted, running_pid};
use block2::RcBlock;
use dispatch2::{DispatchQoS, DispatchQueue, GlobalQueueIdentifier};
use objc2::{AnyThread, rc::Retained};
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{CGImage, CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};
use objc2_foundation::{NSError, NSNumber};
use objc2_screen_capture_kit::{
    SCContentFilter, SCScreenshotManager, SCShareableContent, SCStreamConfiguration, SCWindow,
};
use std::{
    ptr::NonNull,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub struct Label {
    pub text: String,
    pub center_x: f64,
    pub center_y: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Permission,
    NoWindow,
    Image,
    Recognition,
}

pub type Answer = Result<Vec<Label>, Failure>;
type Callback = Arc<dyn Fn(Answer) + Send + Sync>;

// why: only the explicit menu action may ask macOS for access. A saved choice or a retry from the clock can only check it.
pub fn request_access() -> bool {
    CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess()
}

const MAX_WINDOWS: usize = 512;
const MAX_WIDTH: f64 = 1_920.0;
const MAX_HEIGHT: f64 = 1_440.0;
const MIN_WIDTH: f64 = 400.0;
const MIN_HEIGHT: f64 = 240.0;

fn game_window(content: &SCShareableContent, pid: i32) -> Option<Retained<SCWindow>> {
    // SAFETY: this immutable list belongs to the shareable content snapshot.
    let windows = unsafe { content.windows() };
    windows
        .iter()
        .take(MAX_WINDOWS)
        .filter_map(|window| {
            // SAFETY: the object came from the window list. Window metadata can be queried without capturing it.
            let owner = unsafe { window.owningApplication() }?;
            // SAFETY: this running application is retained through the lookup.
            let owner_pid = unsafe { owner.processID() };
            // SAFETY: the window is retained through the lookup.
            if owner_pid != pid || unsafe { window.windowLayer() } != 0 {
                return None;
            }
            // SAFETY: reading a shareable window's frame takes no other arguments.
            let size = unsafe { window.frame() }.size;
            (size.width >= MIN_WIDTH && size.height >= MIN_HEIGHT)
                .then_some((size.width * size.height, window))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, window)| window)
}

fn capture(window: &SCWindow, active: Arc<AtomicBool>, profile: bool, done: Callback) {
    // SAFETY: the independent window came from the system list and belongs to the requested process. This API never includes the desktop or covering windows.
    let filter = unsafe {
        SCContentFilter::initWithDesktopIndependentWindow(SCContentFilter::alloc(), window)
    };
    // SAFETY: a new configuration is independent of other capture sessions.
    let config = unsafe { SCStreamConfiguration::new() };
    // SAFETY: the window is retained by the caller.
    let size = unsafe { window.frame() }.size;
    let scale = (MAX_WIDTH / size.width)
        .min(MAX_HEIGHT / size.height)
        .min(2.0);
    let dimension =
        |points: f64| NSNumber::numberWithDouble((points * scale).round()).unsignedIntegerValue();
    // SAFETY: dimensions are bounded above and the window passed both minimums.
    unsafe { config.setWidth(dimension(size.width)) };
    // SAFETY: same bounds as for width.
    unsafe { config.setHeight(dimension(size.height)) };
    // SAFETY: the new configuration is still private to this call.
    unsafe { config.setShowsCursor(false) };
    // SAFETY: this is a single window filter and the configuration is not yet in use.
    unsafe { config.setIgnoreShadowsSingleWindow(true) };
    let received = RcBlock::new(move |image: *mut CGImage, error: *mut NSError| {
        if !active.load(Ordering::Acquire) {
            return;
        }
        let Some(ptr) = NonNull::new(image).filter(|_| error.is_null()) else {
            done(Err(Failure::Image));
            return;
        };
        // SAFETY: ScreenCaptureKit lends its CGImage through the callback. A separate retain keeps it alive until the worker finishes.
        let frame = vision::Frame(unsafe { CFRetained::retain(ptr) });
        let done = Arc::clone(&done);
        let active = Arc::clone(&active);
        let queue = DispatchQueue::global_queue(GlobalQueueIdentifier::QualityOfService(
            DispatchQoS::Utility,
        ));
        queue.exec_async(move || {
            if active.load(Ordering::Acquire) {
                done(frame.read(profile));
            }
        });
    });
    // SAFETY: the framework retains its filter and configuration and copies the completion block. All captures of the block are thread-safe.
    unsafe {
        SCScreenshotManager::captureImageWithFilter_configuration_completionHandler(
            &filter,
            &config,
            Some(&received),
        )
    };
}

// why: include a game covered by a movie or on another Space. No display, launcher or title-based fallback is allowed when the game window cannot be identified.
pub fn read(
    wanted: Wanted,
    active: Arc<AtomicBool>,
    profile: bool,
    callback: impl Fn(Answer) + Send + Sync + 'static,
) {
    let done: Callback = Arc::new(callback);
    let Some(pid) = running_pid(wanted) else {
        done(Err(Failure::NoWindow));
        return;
    };
    if !CGPreflightScreenCaptureAccess() {
        done(Err(Failure::Permission));
        return;
    }
    let listed = RcBlock::new(
        move |content: *mut SCShareableContent, error: *mut NSError| {
            if !active.load(Ordering::Acquire) {
                return;
            }
            // SAFETY: the framework lends a non-null snapshot through this callback on success. No reference escapes it.
            let Some(content) = (unsafe { content.as_ref() }).filter(|_| error.is_null()) else {
                done(Err(Failure::Image));
                return;
            };
            if let Some(window) = game_window(content, pid) {
                capture(&window, Arc::clone(&active), profile, Arc::clone(&done));
            } else {
                done(Err(Failure::NoWindow));
            }
        },
    );
    // SAFETY: the framework copies the block. Its captures are thread-safe and the result is valid for the callback only.
    unsafe {
        SCShareableContent::getShareableContentExcludingDesktopWindows_onScreenWindowsOnly_completionHandler(true, false, &listed)
    };
}
