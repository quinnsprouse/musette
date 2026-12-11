mod bar;
mod bar_fit;
mod bench;
pub mod builtin;
mod carry;
mod follow;
mod hint;
mod live;
mod log;
mod motion;
mod offer;
mod pill;
mod presence;
mod reach;
mod replay;
mod rest;
mod roll;

use spur::app::ride::{Face, Launch, Overlay, REPLAY_EPOCH_MS, Replay, launch, script};
use spur_core::ride::Config;
use std::time::Duration;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|arg| (*arg).to_owned()).collect()
}

#[test]
fn a_plain_launch_puts_the_panel_up_and_a_measurement_run_does_not() {
    assert!(matches!(launch(&args(&[]), false), Launch::Live));
    assert!(matches!(launch(&args(&[]), true), Launch::Spur));
}

#[test]
fn every_other_argument_starts_as_spur_does() {
    for spur in [
        &["--scene", "settings/zones"][..],
        &["--playground", "Overlay/Workout"],
        &["--list-scenes"],
        &["--replay"],
    ] {
        assert!(
            matches!(launch(&args(spur), false), Launch::Spur),
            "{spur:?}"
        );
    }
}

#[test]
fn a_replay_names_a_built_in_script() {
    let demo = args(&["--replay", "demo"]);
    let replay = launch(&demo, false);
    assert!(matches!(replay, Launch::Replay(script) if script.name == "demo"));
    assert!(matches!(launch(&demo, true), Launch::Spur));
    let nowhere = args(&["--replay", "nowhere"]);
    let unknown = launch(&nowhere, false);
    assert!(matches!(unknown, Launch::UnknownReplay("nowhere")));
}

fn playing(name: &str) -> Overlay {
    let script = script(name);
    assert!(script.is_some(), "a script named {name}");
    let mut overlay = Overlay::new(Config::default(), REPLAY_EPOCH_MS);
    if let Some(script) = script {
        overlay = overlay.with_replay(Replay::new(script, REPLAY_EPOCH_MS));
    }
    overlay
}

// why: the overlay's clock, run as `poll` runs it: tick, then sleep exactly as long as it asks. Between two wakes the pill must not change, or it would show a stale second.
#[test]
fn the_pill_never_changes_between_the_wakes_it_asks_for() {
    let mut overlay = playing("demo");
    let mut now = REPLAY_EPOCH_MS;
    let end = REPLAY_EPOCH_MS.saturating_add(440_000);
    let mut wakes: usize = 0;
    while now < end {
        overlay.tick(now);
        let wait = overlay.wake_in(now);
        assert!(
            wait.is_some(),
            "a replaying overlay always has a next moment"
        );
        let wait = wait.unwrap_or(Duration::ZERO);
        let wait_ms = u64::try_from(wait.as_millis()).unwrap_or(u64::MAX);
        assert!(wait_ms > 0, "no wake for the moment it is already at");
        let shown = Face::of(overlay.snapshot());
        // why: no scripted event falls inside the wait, because the wait counts the next one, so the ride alone says what the pill would show just before the wake.
        let just_before = now.saturating_add(wait_ms).saturating_sub(1);
        assert_eq!(
            Face::of(&overlay.ride().snapshot(just_before)),
            shown,
            "the pill changed before the wake asked for at {now}"
        );
        now = now.saturating_add(wait_ms);
        wakes = wakes.saturating_add(1);
    }
    assert!(wakes > 400, "about one wake a second, not fewer: {wakes}");
    assert!(
        wakes < 4_000,
        "no ticking faster than the ride asks: {wakes}"
    );
}

#[test]
fn with_nothing_scheduled_the_overlay_sleeps_until_an_event() {
    let mut overlay = Overlay::new(Config::default(), REPLAY_EPOCH_MS);
    overlay.tick(REPLAY_EPOCH_MS);
    assert_eq!(overlay.wake_in(REPLAY_EPOCH_MS), None);
}
