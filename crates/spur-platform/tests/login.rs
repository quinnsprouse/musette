use spur_platform::login::{Refused, Status, in_bundle, set, status, status_of};

// why: a test is no app bundle, so the real list of login items is never read or changed from one.
#[test]
fn outside_an_app_bundle_nothing_is_asked_of_macos() {
    assert!(!in_bundle());
    assert_eq!(status(), Status::Unavailable);
    assert_eq!(set(true), Err(Refused::NotInBundle));
    assert_eq!(set(false), Err(Refused::NotInBundle));
}

// why: the numbers are SMAppServiceStatus's: not registered, enabled, requires approval, not found.
#[test]
fn each_answer_of_macos_reads_as_one_status() {
    assert_eq!(status_of(0), Status::Off);
    assert_eq!(status_of(1), Status::On);
    assert_eq!(status_of(2), Status::NeedsApproval);
    assert_eq!(status_of(3), Status::Off, "never asked for reads as off");
    assert_eq!(status_of(99), Status::Off, "a later macOS's own answer");
}
