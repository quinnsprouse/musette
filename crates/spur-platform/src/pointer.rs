use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSEvent, NSEventMask, NSScreen};
use std::cell::Cell;
use std::ptr::NonNull;
use std::rc::Rc;

// why: a part of the first screen, in points from its top-left corner, as Rune places an overlay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Zone {
    pub fn holds(self, x: f64, y: f64) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }
}

struct Shared {
    zone: Cell<Option<Zone>>,
    // why: None until the first look, so the first answer is always told.
    inside: Cell<Option<bool>>,
    changed: Box<dyn Fn(bool)>,
}

impl Shared {
    fn look(&self, mtm: MainThreadMarker) -> bool {
        let inside = self
            .zone
            .get()
            .zip(pointer(mtm))
            .is_some_and(|(zone, (x, y))| zone.holds(x, y));
        if self.inside.replace(Some(inside)) != Some(inside) {
            (self.changed)(inside);
        }
        inside
    }
}

// why: AppKit measures the pointer from the bottom-left corner of the first screen; a zone is measured from its top-left.
fn pointer(mtm: MainThreadMarker) -> Option<(f64, f64)> {
    let frame = NSScreen::screens(mtm).firstObject()?.frame();
    let at = NSEvent::mouseLocation();
    Some((
        at.x - frame.origin.x,
        frame.origin.y + frame.size.height - at.y,
    ))
}

// why: tells when the pointer enters or leaves a zone of the screen, and wakes nothing while the pointer is still. AppKit sends a moved pointer to a monitor only while it moves, so a rider watching a film costs this nothing.
pub struct PointerWatch {
    shared: Rc<Shared>,
    monitors: [Retained<AnyObject>; 2],
}

impl PointerWatch {
    // why: None off the main thread, or when AppKit gives no monitor; the caller then keeps listening the whole time.
    pub fn new(changed: impl Fn(bool) + 'static) -> Option<Self> {
        MainThreadMarker::new()?;
        let shared = Rc::new(Shared {
            zone: Cell::new(None),
            inside: Cell::new(None),
            changed: Box::new(changed),
        });
        // why: a pointer moves under any button, and a button let go may leave it resting in the zone with no move to follow, so every drag and every release is a moment to look.
        let mask = NSEventMask::MouseMoved
            | NSEventMask::LeftMouseDragged
            | NSEventMask::RightMouseDragged
            | NSEventMask::OtherMouseDragged
            | NSEventMask::LeftMouseUp
            | NSEventMask::RightMouseUp
            | NSEventMask::OtherMouseUp;
        // why: a global monitor hears the pointer over other apps, a local one over this app's own windows.
        let seen = shared.clone();
        let global = RcBlock::new(move |_: NonNull<NSEvent>| {
            if let Some(mtm) = MainThreadMarker::new() {
                seen.look(mtm);
            }
        });
        let seen = shared.clone();
        let local = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
            if let Some(mtm) = MainThreadMarker::new() {
                seen.look(mtm);
            }
            event.as_ptr()
        });
        let global = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &global)?;
        // SAFETY: the block returns the event AppKit handed it, which is a valid pointer.
        let local = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &local) };
        let Some(local) = local else {
            // SAFETY: the token is the one AppKit just returned for this monitor.
            unsafe { NSEvent::removeMonitor(&global) };
            return None;
        };
        Some(Self {
            shared,
            monitors: [global, local],
        })
    }

    // why: a new zone is looked at straight away, so a pill that moved under a still pointer is heard; the answer is also given back, for a caller that cannot wait for `changed`. None off the main thread.
    pub fn set_zone(&self, zone: Option<Zone>) -> Option<bool> {
        self.shared.zone.set(zone);
        MainThreadMarker::new().map(|mtm| self.shared.look(mtm))
    }
}

impl Drop for PointerWatch {
    fn drop(&mut self) {
        for monitor in &self.monitors {
            // SAFETY: each token came from AppKit's own add-monitor call and is removed once.
            unsafe { NSEvent::removeMonitor(monitor) };
        }
    }
}
