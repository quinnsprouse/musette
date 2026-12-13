mod feeds;
mod journal;
mod menu;
mod rows;
mod translate;

use spur::app::ride::{Launch, SPOTS, Settings, launch, opening, script, workouts_folder};
use spur::app::{Storage, ZWIFT_WORKOUTS};
use spur_core::ride::Config;
use spur_core::zone::Ftp;
use std::path::Path;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|arg| (*arg).to_owned()).collect()
}

// why: the native and performance checks launch with these and wait for a window; none of them may start the overlay, Bluetooth, the menu-bar item, the shortcuts or the journal.
#[test]
fn every_check_launch_still_starts_exactly_as_spur_does() {
    for spur in [
        &["--scene", "settings/zones"][..],
        &["--playground"],
        &["--playground", "Overlay/Workout"],
        &["--list-stories"],
        &["--list-sizes"],
        &["--list-scenes"],
        &["--replay", "demo", "--scene", "x"],
    ] {
        assert!(
            matches!(launch(&args(spur), false), Launch::Spur),
            "{spur:?}"
        );
        assert!(
            matches!(launch(&args(spur), true), Launch::Spur),
            "measuring {spur:?}"
        );
    }
    assert!(matches!(launch(&args(&[]), true), Launch::Spur));
    assert!(matches!(launch(&args(&[]), false), Launch::Live));
}

// why: only a live launch lists the rider's own Zwift folder; every other launch, a scripted ride included, keeps its fixtures.
#[test]
fn only_a_live_launch_reads_the_zwift_workouts_folder() {
    let home = Path::new("home");
    assert_eq!(
        workouts_folder(launch(&args(&[]), false), Some(home)),
        Some(home.join(ZWIFT_WORKOUTS))
    );
    assert_eq!(workouts_folder(launch(&args(&[]), false), None), None);
    let replay = script("demo").map(Launch::Replay);
    assert!(replay.is_some());
    for other in replay.into_iter().chain([
        launch(&args(&[]), true),
        launch(&args(&["--scene", "settings/zones"]), false),
        launch(&args(&["--replay", "nowhere"]), false),
    ]) {
        assert_eq!(workouts_folder(other, Some(home)), None);
    }
    assert_eq!(Storage::memory().workouts(), None, "tests name no folder");
}

#[test]
fn the_overlay_starts_with_the_saved_settings() {
    let config = Config {
        ftp: Ftp::new(312).unwrap_or_default(),
        nudge: false,
        ..Config::default()
    };
    for spot in SPOTS {
        let overlay = opening(
            Settings {
                config,
                spot,
                read_window: false,
            },
            1_000,
        );
        assert_eq!(overlay.spot(), spot);
        assert_eq!(*overlay.ride().config(), config);
    }
}
