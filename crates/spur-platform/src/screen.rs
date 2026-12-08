use crate::{OffMainThread, observe::Observers};
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplicationDidChangeScreenParametersNotification, NSScreen, NSWorkspace,
    NSWorkspaceActiveSpaceDidChangeNotification,
};
use objc2_foundation::{NSNotificationCenter, NSNumber};
use std::rc::Rc;

// why: the menu bar sits on the first screen in AppKit's list, which is where Rune places an overlay; `mainScreen` is the one with the key window instead.
pub fn menu_bar_height() -> Result<f32, OffMainThread> {
    let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
    let Some(screen) = NSScreen::screens(mtm).firstObject() else {
        return Ok(0.0);
    };
    let frame = screen.frame();
    let visible = screen.visibleFrame();
    let top = frame.origin.y + frame.size.height;
    let visible_top = visible.origin.y + visible.size.height;
    let inset = (top - visible_top).max(0.0);
    // why: AppKit converts its CGFloat to the f32 Rune places with, which a cast would do without a lint's leave.
    Ok(NSNumber::numberWithDouble(inset).floatValue())
}

// why: the same first screen, whole, in points: the space Rune places an overlay's rect in. None when no screen is attached.
pub fn size() -> Result<Option<(f32, f32)>, OffMainThread> {
    let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
    let Some(screen) = NSScreen::screens(mtm).firstObject() else {
        return Ok(None);
    };
    let frame = screen.frame();
    let width = NSNumber::numberWithDouble(frame.size.width).floatValue();
    let height = NSNumber::numberWithDouble(frame.size.height).floatValue();
    Ok(Some((width, height)))
}

pub struct ScreenWatch {
    _observers: Observers,
}

impl ScreenWatch {
    // why: a full-screen Space has no menu bar and a desktop Space does, so the app reads the height again after either change.
    pub fn new(changed: impl Fn() + 'static) -> Result<Self, OffMainThread> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        let changed: Rc<dyn Fn()> = Rc::new(changed);
        let mut observers = Observers::new();
        let space = changed.clone();
        observers.add(
            NSWorkspace::sharedWorkspace().notificationCenter(),
            // SAFETY: AppKit defines this name as a constant string.
            unsafe { NSWorkspaceActiveSpaceDidChangeNotification },
            Rc::new(move |_| space()),
            mtm,
        );
        observers.add(
            NSNotificationCenter::defaultCenter(),
            // SAFETY: AppKit defines this name as a constant string.
            unsafe { NSApplicationDidChangeScreenParametersNotification },
            Rc::new(move |_| changed()),
            mtm,
        );
        Ok(Self {
            _observers: observers,
        })
    }
}
