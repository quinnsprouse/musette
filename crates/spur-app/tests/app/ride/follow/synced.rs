use super::{SOURCE, START_LINE, ago, cannot_find, listed, log, reading};
use crate::support::Folder;
use rune::Tx;
use spur::app::ride::{
    Face, Lead, MAX_FRAME_AGE_MS, Mark, Overlay, Time, WindowRequest, WindowState, now_ms,
};
use spur_core::ride::{BarRequest, Event, Sensor, Shown};
use spur_core::zwift_hud::{Instruction, Interval};
use std::sync::{
    Arc,
    mpsc::{Receiver, sync_channel},
};

const NAME: &str = "Ericsson +2";
const SELECT: &str = "INFO LEVEL: [Workouts] WorkoutDatabase::SetActiveWorkout(Ericsson +2)";
const PAUSE: Interval = Interval {
    instruction: Instruction::WarmUp,
    paused: true,
    left_s: 68,
    target_watts: 86,
    power: None,
    profile: None,
    workout_left_s: Some(5_289),
};
const RIDING: Interval = Interval {
    paused: false,
    power: Some(66),
    ..PAUSE
};

fn next(recv: &Receiver<WindowRequest>) -> Option<WindowRequest> {
    let request = recv.try_recv().ok();
    assert!(request.is_some(), "expected a single window request");
    request
}

fn start(folder: &Folder, tx: &mut Tx) -> (Overlay, Receiver<WindowRequest>) {
    folder.write("Log.txt", &log(ago(125), &[(0, SELECT), (9, START_LINE)]));
    let mut overlay = reading(folder);
    overlay.offer_workouts(SOURCE, listed(&[]), tx);
    overlay.read_log(tx);
    assert_eq!(overlay.snapshot().phase, cannot_find(NAME));
    assert_eq!(Face::of(overlay.snapshot()).note.as_deref(), Some(NAME));
    let (send, recv) = sync_channel(4);
    overlay.attach_window(
        Arc::new(move |r| assert!(send.try_send(r).is_ok())),
        false,
        tx,
    );
    assert!(recv.try_recv().is_err());
    overlay.enable_window(true, tx);
    (overlay, recv)
}

#[test]
fn finding_a_synced_plan_keeps_the_riders_bar_choice_and_replaces_the_window_reading() {
    use spur_core::ride::{Bar, BarOpen, BarShut};
    for (request, expected) in [
        (BarRequest::Open, Bar::Open(BarOpen::Asked)),
        (BarRequest::Close, Bar::Shut(BarShut::Asked)),
    ] {
        let folder = Folder::new("sync-found");
        let mut tx = Tx::default();
        let (mut overlay, recv) = start(&folder, &mut tx);
        let Some(frame) = next(&recv) else { return };
        overlay.receive_window(&frame, Ok(Some(RIDING)), &mut tx);
        overlay.take(
            Event::Bar {
                request,
                at_ms: now_ms(),
            },
            &mut tx,
        );
        assert_eq!(overlay.snapshot().bar, expected);
        overlay.offer_workouts(SOURCE, listed(&[(NAME, &super::timed(NAME))]), &mut tx);
        let snapshot = overlay.snapshot();
        assert_eq!(snapshot.interval, None);
        assert_eq!(snapshot.bar, expected);
        assert!(
            snapshot
                .workout()
                .is_some_and(|v| v.block_left_shown_s.abs_diff(184) <= 3)
        );
        let bar = Face::with_plan(snapshot, overlay.ride().plan()).bar;
        assert_eq!(
            bar.map(|b| b.tail.cells.len()),
            expected.is_open().then_some(2)
        );
    }
}

#[test]
fn synced_pause_shows_real_time_and_target_with_no_plan_or_fake_power() {
    let folder = Folder::new("sync-pause");
    let mut tx = Tx::default();
    let (mut overlay, recv) = start(&folder, &mut tx);
    let Some(request) = next(&recv) else { return };
    overlay.receive_window(&request, Ok(Some(PAUSE)), &mut tx);
    let face = Face::of(overlay.snapshot());
    assert_eq!(face.mark, Mark::Paused);
    assert_eq!(face.lead, Lead::Clock(Time::of(68)));
    assert_eq!(face.note.as_deref(), Some("Target 86 W"));
    assert_eq!(face.numbers, None);
    overlay.take(
        Event::Bar {
            request: BarRequest::Open,
            at_ms: now_ms(),
        },
        &mut tx,
    );
    let bar = Face::of(overlay.snapshot()).bar;
    assert!(bar.is_some_and(|sheet| sheet.caption.detail == NAME
        && sheet.tail.cells.is_empty()
        && !sheet.tail.line.is_empty()));
}

#[test]
fn real_zero_watts_wins_and_the_window_never_changes_the_recording() {
    let folder = Folder::new("sync-pedalling");
    let mut tx = Tx::default();
    let (mut overlay, recv) = start(&folder, &mut tx);
    let Some(request) = next(&recv) else { return };
    overlay.receive_window(&request, Ok(Some(RIDING)), &mut tx);
    assert!(overlay.snapshot().window_power);
    assert_eq!(overlay.snapshot().power, Shown::Fresh(66));
    assert_eq!(overlay.ride().snapshot(now_ms()).power, Shown::Missing);
    overlay.take(
        Event::Reading {
            sensor: Sensor::Power,
            value: 0,
            at_ms: now_ms(),
        },
        &mut tx,
    );
    assert!(!overlay.snapshot().window_power);
    assert_eq!(overlay.snapshot().power, Shown::Fresh(0));
    assert_eq!(overlay.snapshot().interval, Some(RIDING));
}

#[test]
fn stale_frames_expire_and_a_late_callback_cannot_restore_them() {
    let folder = Folder::new("sync-late");
    let mut tx = Tx::default();
    let (mut overlay, recv) = start(&folder, &mut tx);
    let Some(request) = next(&recv) else { return };
    overlay.receive_window(&request, Ok(Some(RIDING)), &mut tx);
    overlay.tick(request.at_ms.saturating_add(MAX_FRAME_AGE_MS));
    assert_eq!(overlay.snapshot().interval, None);
    assert_eq!(overlay.snapshot().power, Shown::Missing);
    let Some(late) = next(&recv) else { return };
    overlay.enable_window(false, &mut tx);
    assert!(!late.active());
    overlay.receive_window(&late, Ok(Some(RIDING)), &mut tx);
    assert_eq!(overlay.window_state(), WindowState::Off);
    assert_eq!(overlay.snapshot().interval, None);
}

#[test]
fn a_logged_ride_can_scan_even_when_the_workspace_launch_was_missed() {
    use spur::app::ride::{Choice, SensorsState, choice};
    use spur_platform::status_item::{MenuEntry, check_menu};
    let folder = Folder::new("sync-missed-launch");
    folder.write("Log.txt", &log(ago(1_560), &[(0, SELECT), (9, START_LINE)]));
    let mut tx = Tx::default();
    let mut overlay = Overlay::new(Default::default(), now_ms())
        .with_log(super::LogSource::open(folder.path(), true, 0, 0), false);
    overlay.set_sensors(SensorsState::Released, &mut tx);
    overlay.offer_workouts(SOURCE, listed(&[]), &mut tx);
    assert_eq!(overlay.snapshot().phase, cannot_find(NAME));
    let menu = overlay.menu(0);
    assert!(check_menu(&menu).is_ok());
    assert!(menu.iter().any(|entry| {
        matches!(entry, MenuEntry::Item(item) if choice(&item.id) == Some(Choice::Scan) && item.enabled)
    }));
}

#[test]
fn a_denial_stops_retries_until_requested_and_leaves_bluetooth_alone() {
    use spur::app::ride::{Choice, choice};
    use spur_platform::{status_item::MenuEntry, window_text::Failure};
    let folder = Folder::new("sync-denied");
    let mut tx = Tx::default();
    let (mut overlay, recv) = start(&folder, &mut tx);
    let Some(request) = next(&recv) else { return };
    overlay.receive_window(&request, Err(Failure::Permission), &mut tx);
    assert_eq!(overlay.window_state(), WindowState::Permission);
    assert!(overlay.menu(0).iter().any(|entry| {
        matches!(entry, MenuEntry::Item(item) if choice(&item.id) == Some(Choice::ReadWindow) && item.enabled)
    }));
    overlay.tick(request.at_ms.saturating_add(120_000));
    assert!(recv.try_recv().is_err());
    overlay.take(
        Event::Reading {
            sensor: Sensor::Power,
            value: 179,
            at_ms: now_ms(),
        },
        &mut tx,
    );
    overlay.enable_window(true, &mut tx);
    let Some(retry) = next(&recv) else { return };
    overlay.receive_window(&retry, Ok(Some(RIDING)), &mut tx);
    assert_eq!(overlay.snapshot().interval, Some(RIDING));
    assert_eq!(overlay.snapshot().power, Shown::Fresh(179));
    assert!(!overlay.snapshot().window_power);
}

#[test]
fn hiding_or_closing_zwift_cancels_the_capture_and_clears_the_display() {
    use spur_core::ride::OverlayRequest;
    let folder = Folder::new("sync-hide");
    let mut tx = Tx::default();
    let (mut overlay, recv) = start(&folder, &mut tx);
    let Some(initial) = next(&recv) else { return };
    let change = |request| Event::Overlay {
        request,
        at_ms: now_ms(),
    };
    overlay.take(change(OverlayRequest::Hide), &mut tx);
    assert!(!initial.active());
    overlay.receive_window(&initial, Ok(Some(RIDING)), &mut tx);
    assert_eq!(overlay.snapshot().interval, None);
    assert!(recv.try_recv().is_err());
    overlay.take(change(OverlayRequest::Show), &mut tx);
    let Some(resumed) = next(&recv) else { return };
    overlay.receive_window(&resumed, Ok(Some(RIDING)), &mut tx);
    assert_eq!(overlay.snapshot().power, Shown::Fresh(66));
    overlay.take(Event::ZwiftDisconnected { at_ms: now_ms() }, &mut tx);
    assert_eq!(overlay.snapshot().interval, None);
    assert_eq!(overlay.snapshot().power, Shown::Missing);
    assert!(recv.try_recv().is_err());
}

#[test]
fn finding_a_full_plan_drops_the_observed_timing_and_still_allows_missing_watts() {
    let folder = Folder::new("sync-late-plan");
    let mut tx = Tx::default();
    let (mut overlay, recv) = start(&folder, &mut tx);
    let Some(old) = next(&recv) else { return };
    let known = super::timed(NAME);
    overlay.offer_workouts(SOURCE, listed(&[(NAME, &known)]), &mut tx);
    assert!(!old.active());
    assert!(overlay.snapshot().workout().is_some());
    overlay.receive_window(&old, Ok(Some(PAUSE)), &mut tx);
    let Some(current) = next(&recv) else { return };
    overlay.receive_window(&current, Ok(Some(RIDING)), &mut tx);
    assert_eq!(overlay.snapshot().interval, None);
    assert_eq!(overlay.snapshot().power, Shown::Fresh(66));
    assert!(
        overlay
            .snapshot()
            .workout()
            .is_some_and(|view| view.blocks() == 2 && view.block == 0)
    );
}

#[test]
fn no_screen_access_shows_a_recent_trainer_command_beside_distinct_live_watts() {
    let folder = Folder::new("sync-direct");
    let command = "INFO LEVEL: [ZwiftProtocol] Set ERG (76w)";
    folder.write(
        "Log.txt",
        &log(ago(120), &[(0, SELECT), (9, START_LINE), (118, command)]),
    );
    let mut tx = Tx::default();
    let mut overlay = reading(&folder);
    overlay.offer_workouts(SOURCE, listed(&[]), &mut tx);
    let (send, receive) = sync_channel(1);
    overlay.attach_window(
        Arc::new(move |request| assert!(send.try_send(request).is_ok())),
        false,
        &mut tx,
    );
    overlay.take(
        Event::Reading {
            sensor: Sensor::Power,
            value: 90,
            at_ms: now_ms(),
        },
        &mut tx,
    );
    let snapshot = overlay.snapshot();
    assert_eq!(snapshot.power, Shown::Fresh(90));
    assert_eq!(snapshot.interval, None);
    assert_eq!(Face::of(snapshot).note.as_deref(), Some("ERG 76 W"));
    overlay.take(
        Event::Bar {
            request: BarRequest::Open,
            at_ms: now_ms(),
        },
        &mut tx,
    );
    let bar = Face::of(overlay.snapshot()).bar;
    assert!(bar.is_some_and(|sheet| sheet.tail.cells.is_empty()
        && sheet.power.number.text == "90"
        && sheet.tail.line.iter().any(|span| span.text == "ERG 76 W")));
    overlay.tick(now_ms().saturating_add(16_000));
    assert_eq!(Face::of(overlay.snapshot()).note.as_deref(), Some(NAME));
    assert!(receive.try_recv().is_err());
}
