use crate::OffMainThread;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameDarkAqua, NSApplication,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinError {
    OffMainThread,
    NoWindow,
    NoAppearance,
}

impl From<OffMainThread> for PinError {
    fn from(_: OffMainThread) -> Self {
        Self::OffMainThread
    }
}

// why: Rune sets no appearance on its overlay panel, so with the Mac in light mode its glass turns pale under the pill's white text. Rune hands out the panel's window number in `on_created` and `OverlayHandle::window_number`.
pub fn pin_dark(window_number: u32) -> Result<(), PinError> {
    let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
    let number = isize::try_from(window_number).map_err(|_overflow| PinError::NoWindow)?;
    let window = NSApplication::sharedApplication(mtm)
        .windowWithWindowNumber(number)
        .ok_or(PinError::NoWindow)?;
    // SAFETY: AppKit defines this name as a constant string.
    let name = unsafe { NSAppearanceNameDarkAqua };
    let dark = NSAppearance::appearanceNamed(name).ok_or(PinError::NoAppearance)?;
    window.setAppearance(Some(&dark));
    Ok(())
}
