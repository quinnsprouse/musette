use objc2::MainThreadMarker;
use spur_platform::{
    OffMainThread,
    apps::{AppWatch, is_running},
    panel::{PinError, pin_dark},
    screen::{ScreenWatch, menu_bar_height},
    sensors::{SensorError, Sensors},
    status_item::StatusItem,
    watch::{Watch, WatchError},
};

// why: the harness usually runs a test on a thread of its own, and every main-thread piece must refuse there rather than touch AppKit.
#[test]
fn main_thread_pieces_refuse_other_threads() {
    if MainThreadMarker::new().is_some() {
        return assert!(menu_bar_height().is_ok());
    }
    assert_eq!(menu_bar_height(), Err(OffMainThread));
    assert!(ScreenWatch::new(|| {}).is_err());
    assert!(AppWatch::new("com.example.musette-test.not-an-app", |_| {}).is_err());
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

#[test]
fn a_made_up_app_is_not_running() {
    assert!(!is_running("com.example.musette-test.not-an-app"));
}
