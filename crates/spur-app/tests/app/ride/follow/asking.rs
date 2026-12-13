use super::{NAME_LINE, NAMED, SOURCE, START_LINE, ago, append, listed, log, reading, timed};
use crate::support::Folder;
use rune::Tx;
use spur::app::ride::{MAX_ASKED, Overlay};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

// why: stands in for the workouts' reader, which a live launch hands the overlay; it counts how often a read was asked for.
fn counted(overlay: &mut Overlay) -> Arc<AtomicUsize> {
    let asks = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&asks);
    overlay.ask_for_workouts_with(Arc::new(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    }));
    asks
}

fn named(name: &str) -> String {
    format!("WorkoutDatabase::SetActiveWorkout({name})")
}

#[test]
fn the_exact_title_is_requested_and_a_manual_retry_preserves_the_clock() {
    use spur::app::ride::{Choice, choice};
    use spur_platform::status_item::MenuEntry;
    use std::sync::mpsc::sync_channel;
    let folder = Folder::new("library-retry");
    let start = ago(120);
    folder.write("Log.txt", &log(start, &[(0, NAME_LINE), (1, START_LINE)]));
    let mut overlay = reading(&folder);
    let (send, recv) = sync_channel(3);
    overlay.ask_for_workouts_with(Arc::new(move |name| assert!(send.try_send(name).is_ok())));
    let mut tx = Tx::default();
    overlay.offer_workouts(SOURCE, listed(&[]), &mut tx);
    assert_eq!(recv.try_recv().ok().flatten().as_deref(), Some(NAMED));
    overlay.offer_workouts(SOURCE, listed(&[]), &mut tx);
    let action = |overlay: &Overlay| {
        overlay.menu(0).iter().any(|entry| {
            matches!(entry, MenuEntry::Item(item) if choice(&item.id) == Some(Choice::ReloadWorkout) && item.enabled)
        })
    };
    assert!(action(&overlay));
    overlay.reload_workout();
    assert_eq!(recv.try_recv().ok().flatten().as_deref(), Some(NAMED));
    overlay.offer_workouts(SOURCE, listed(&[(NAMED, &timed(NAMED))]), &mut tx);
    assert!(!action(&overlay));
    assert!(
        overlay
            .snapshot()
            .workout()
            .is_some_and(|v| v.block_left_shown_s.abs_diff(181) <= 3)
    );
}

#[test]
fn a_late_partner_lookup_replays_a_skip_then_a_pause_from_the_opening_batch() {
    assert_replay(false);
}

#[test]
fn the_start_can_arrive_in_another_batch_while_the_name_is_still_being_resolved() {
    assert_replay(true);
}

fn assert_replay(split: bool) {
    let folder = Folder::new("library-pause-skip");
    let lines = [
        (0, NAME_LINE),
        (1, START_LINE),
        (6, "Trying to skip workout section"),
        (16, "PAUSE WORKOUT REQUEST"),
    ];
    let start = ago(60);
    let (first, rest) = lines.split_at(if split { 1 } else { lines.len() });
    folder.write("Log.txt", &log(start, first));
    let mut overlay = reading(&folder);
    let asks = counted(&mut overlay);
    let mut tx = Tx::default();
    overlay.offer_workouts(SOURCE, listed(&[]), &mut tx);
    if split {
        for &(offset, line) in rest {
            append(&folder, start.saturating_add(offset), line);
        }
        overlay.read_log(&mut tx);
    }
    assert_eq!(asks.load(Ordering::Relaxed), 1);
    overlay.offer_workouts(SOURCE, listed(&[(NAMED, &timed(NAMED))]), &mut tx);
    assert!(matches!(
        overlay.snapshot().phase,
        spur_core::ride::Phase::Paused(_)
    ));
    assert!(
        overlay
            .snapshot()
            .workout()
            .is_some_and(|v| v.block == 1 && v.block_left_shown_s.abs_diff(589) <= 3)
    );
}

// why: a workout made in Zwift a minute ago is in no list read before it, so naming it asks for a new read. One that is never found must not ask again each time the log or a read mentions it.
#[test]
fn a_workout_nothing_has_is_asked_for_once_and_followed_when_the_read_finds_it() {
    let folder = Folder::new("ride-ask-once");
    let from_s = ago(60);
    folder.write("Log.txt", &log(from_s, &[]));
    let mut overlay = reading(&folder);
    let asks = counted(&mut overlay);
    let mut tx = Tx::default();
    let (other, plan) = (timed("Other"), timed("Made up"));
    let without = listed(&[("Another workout", &other)]);
    overlay.offer_workouts(SOURCE, Arc::clone(&without), &mut tx);
    assert_eq!(asks.load(Ordering::Relaxed), 0, "nothing is named yet");

    append(&folder, from_s.saturating_add(10), NAME_LINE);
    overlay.read_log(&mut tx);
    assert_eq!(asks.load(Ordering::Relaxed), 1);

    overlay.offer_workouts(SOURCE, without, &mut tx);
    append(&folder, from_s.saturating_add(20), NAME_LINE);
    append(&folder, from_s.saturating_add(29), START_LINE);
    overlay.read_log(&mut tx);
    assert_eq!(
        asks.load(Ordering::Relaxed),
        1,
        "the same workout, read again and named again"
    );

    overlay.offer_workouts(SOURCE, listed(&[(NAMED, &plan)]), &mut tx);
    assert_eq!(overlay.ride().plan(), &plan);
    assert_eq!(asks.load(Ordering::Relaxed), 1);
}

#[test]
fn a_workout_on_offer_asks_for_nothing() {
    let folder = Folder::new("ride-ask-found");
    folder.write("Log.txt", &log(ago(40), &[(0, NAME_LINE), (9, START_LINE)]));
    let mut overlay = reading(&folder);
    let asks = counted(&mut overlay);
    let mut tx = Tx::default();
    let plan = timed("Made up");
    overlay.offer_workouts(SOURCE, listed(&[(NAMED, &plan)]), &mut tx);
    overlay.read_log(&mut tx);
    assert_eq!(overlay.ride().plan(), &plan);
    assert_eq!(asks.load(Ordering::Relaxed), 0);
}

#[test]
fn a_delayed_download_gets_one_bounded_retry_without_another_log_line() {
    let folder = Folder::new("ride-ask-delayed");
    folder.write("Log.txt", &log(ago(40), &[(0, NAME_LINE), (9, START_LINE)]));
    let mut overlay = reading(&folder);
    let asks = counted(&mut overlay);
    let mut tx = Tx::default();
    overlay.offer_workouts(SOURCE, listed(&[]), &mut tx);
    let now = overlay.taken_ms();
    assert_eq!(asks.load(Ordering::Relaxed), 1);
    overlay.tick(now.saturating_add(11_000));
    assert_eq!(asks.load(Ordering::Relaxed), 2);
    overlay.tick(now.saturating_add(80_000));
    assert_eq!(asks.load(Ordering::Relaxed), 2);
    let plan = timed(NAMED);
    overlay.offer_workouts(SOURCE, listed(&[(NAMED, &plan)]), &mut tx);
    assert_eq!(overlay.ride().plan(), &plan);
}

// why: the first read is already on its way at launch, so a workout named before its answer has not been missed by anything yet.
#[test]
fn nothing_is_asked_for_before_the_first_workouts_arrive() {
    let folder = Folder::new("ride-ask-early");
    folder.write("Log.txt", &log(ago(40), &[(0, NAME_LINE), (9, START_LINE)]));
    let mut overlay = reading(&folder);
    let asks = counted(&mut overlay);
    let mut tx = Tx::default();
    overlay.read_log(&mut tx);
    assert_eq!(overlay.logged().name.as_deref(), Some(NAMED));
    assert_eq!(asks.load(Ordering::Relaxed), 0);

    let other = timed("Other");
    overlay.offer_workouts(SOURCE, listed(&[("Another workout", &other)]), &mut tx);
    assert_eq!(asks.load(Ordering::Relaxed), 1, "the first answer lacks it");
}

// why: Zwift's log gives the number on the start line with no name beside it when the overlay opens after the name's line has gone by.
#[test]
fn a_workout_started_by_a_number_nothing_has_is_asked_for_once() {
    let folder = Folder::new("ride-ask-number");
    let from_s = ago(40);
    folder.write("Log.txt", &log(from_s, &[(9, START_LINE)]));
    let mut overlay = reading(&folder);
    let asks = counted(&mut overlay);
    let mut tx = Tx::default();
    let other = timed("Other");
    let without = listed(&[("Another workout", &other)]);
    overlay.offer_workouts(SOURCE, Arc::clone(&without), &mut tx);
    assert_eq!(asks.load(Ordering::Relaxed), 1);
    overlay.offer_workouts(SOURCE, without, &mut tx);
    overlay.read_log(&mut tx);
    assert_eq!(asks.load(Ordering::Relaxed), 1);
}

// why: each launch of Zwift's game reads the workouts again, so one made since the last read is there before the rider starts it; and a new session may ask once more for a workout an earlier one never found.
#[test]
fn zwift_launching_asks_for_a_read_and_forgets_what_was_asked_for() {
    let folder = Folder::new("ride-ask-launch");
    folder.write("Log.txt", &log(ago(40), &[(0, NAME_LINE)]));
    let mut overlay = reading(&folder);
    let asks = counted(&mut overlay);
    let mut tx = Tx::default();
    let other = timed("Other");
    let without = listed(&[("Another workout", &other)]);
    overlay.offer_workouts(SOURCE, Arc::clone(&without), &mut tx);
    assert_eq!(asks.load(Ordering::Relaxed), 1);

    overlay.zwift_launched();
    assert_eq!(asks.load(Ordering::Relaxed), 2, "the launch itself");
    overlay.offer_workouts(SOURCE, Arc::clone(&without), &mut tx);
    assert_eq!(
        asks.load(Ordering::Relaxed),
        3,
        "and the workout, once more"
    );
    overlay.offer_workouts(SOURCE, without, &mut tx);
    assert_eq!(asks.load(Ordering::Relaxed), 3);
}

#[test]
fn only_so_many_workouts_are_remembered_as_asked_for() {
    let folder = Folder::new("ride-ask-bound");
    let from_s = ago(600);
    folder.write("Log.txt", &log(from_s, &[]));
    let mut overlay = reading(&folder);
    let asks = counted(&mut overlay);
    let mut tx = Tx::default();
    let other = timed("Other");
    overlay.offer_workouts(SOURCE, listed(&[("Another workout", &other)]), &mut tx);
    let mut at_s = from_s;
    for index in 0..=MAX_ASKED {
        at_s = at_s.saturating_add(1);
        append(&folder, at_s, &named(&format!("Missing {index}")));
        overlay.read_log(&mut tx);
    }
    let each = MAX_ASKED.saturating_add(1);
    assert_eq!(asks.load(Ordering::Relaxed), each, "one read for each");

    append(
        &folder,
        at_s.saturating_add(1),
        &named(&format!("Missing {MAX_ASKED}")),
    );
    overlay.read_log(&mut tx);
    assert_eq!(
        asks.load(Ordering::Relaxed),
        each,
        "the newest is remembered"
    );
    append(&folder, at_s.saturating_add(2), &named("Missing 0"));
    overlay.read_log(&mut tx);
    assert_eq!(
        asks.load(Ordering::Relaxed),
        each.saturating_add(1),
        "the oldest was forgotten to make room"
    );
}
