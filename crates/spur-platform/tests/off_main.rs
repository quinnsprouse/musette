use objc2::MainThreadMarker;
use spur_platform::{
    OffMainThread,
    apps::{AppWatch, Wanted, is_running},
    glass::{Glass, adopt, keep},
    panel::{PinError, pin_dark},
    screen::{ScreenWatch, menu_bar_height},
    sensors::{SensorError, Sensors},
    status_item::StatusItem,
    watch::{Watch, WatchError},
};

const MADE_UP: Wanted = Wanted {
    bundle_ids: &["com.example.musette-test.not-an-app"],
    programs: &["musette-test-not-a-program"],
};

// why: the harness usually runs a test on a thread of its own, and every main-thread piece must refuse there rather than touch AppKit.
#[test]
fn main_thread_pieces_refuse_other_threads() {
    if MainThreadMarker::new().is_some() {
        return assert!(menu_bar_height().is_ok());
    }
    assert_eq!(menu_bar_height(), Err(OffMainThread));
    assert!(ScreenWatch::new(|| {}).is_err());
    assert!(AppWatch::new(MADE_UP, |_| {}).is_err());
    assert_eq!(pin_dark(1), Err(PinError::OffMainThread));
    assert!(matches!(
        Watch::new(&std::env::temp_dir(), || false),
        Err(WatchError::OffMainThread)
    ));
    assert!(matches!(
        Sensors::start(|_| {}),
        Err(SensorError::OffMainThread)
    ));
    assert!(StatusItem::new(None, "M", |_| {}).is_err());
}

// why: the glass is dressed only from the main thread; anywhere else a poll's call does nothing.
#[test]
fn glass_is_left_alone_off_the_main_thread() {
    if MainThreadMarker::new().is_some() {
        return;
    }
    adopt(1);
    assert_eq!(keep(Glass(1)), 0);
}

#[test]
fn a_made_up_app_is_not_running() {
    assert!(!is_running(MADE_UP));
}

#[test]
fn a_bare_executable_is_detected_even_without_a_workspace_entry() {
    use std::sync::OnceLock;
    static NAME: OnceLock<String> = OnceLock::new();
    static PROGRAMS: OnceLock<[&str; 1]> = OnceLock::new();
    let name = NAME.get_or_init(|| {
        std::env::current_exe()
            .ok()
            .and_then(|path| path.file_name().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_default()
    });
    assert!(!name.is_empty());
    let programs = PROGRAMS.get_or_init(|| [name.as_str()]);
    assert!(is_running(Wanted {
        programs,
        ..MADE_UP
    }));
}
