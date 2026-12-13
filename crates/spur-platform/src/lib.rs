pub mod apps;
pub mod files;
pub mod follow;
pub mod glass;
pub mod journal;
pub mod login;
mod observe;
pub mod on_main;
pub mod panel;
pub mod pointer;
pub mod screen;
pub mod sensors;
pub mod status_item;
pub mod update;
pub mod watch;
pub mod window_text;

use objc2_app_kit::{NSAppearance, NSWorkspace};

// why: AppKit's windows, screens and the main queue answer only on the main thread, and the app's callbacks run there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OffMainThread;

pub fn increase_contrast() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldIncreaseContrast()
}

pub fn dark_appearance() -> bool {
    // why: every dark system appearance (DarkAqua, VibrantDark and their high-contrast forms) has Dark in its name.
    NSAppearance::currentDrawingAppearance()
        .name()
        .to_string()
        .contains("Dark")
}
