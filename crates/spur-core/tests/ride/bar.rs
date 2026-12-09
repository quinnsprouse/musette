use crate::support::{at, chosen_with, config, log, pedal, press, secs, started, when};
use spur_core::ride::{
    Bar, BarOpen, BarRequest, BarShut, Config, Event, LogLine, Nudge, NudgeDirection, Ride,
    RiderAction, Trim,
};
use spur_core::workout::Block;

// why: blocks of 60, 44, 45, 59 and 60 seconds, starting at 0, 60, 104, 149 and 208 seconds.
fn edges() -> Vec<Block> {
    [60, 44, 45, 59, 60]
        .into_iter()
        .map(|seconds| Block::steady(seconds, 700))
        .collect()
}

fn look(ride: &Ride, elapsed: u64) -> Option<(usize, Bar, bool)> {
    let snapshot = ride.snapshot(when(elapsed));
    snapshot
        .workout()
        .map(|view| (view.block, snapshot.bar, view.inverted))
}

fn bar(ride: &Ride, elapsed: u64) -> Option<Bar> {
    look(ride, elapsed).map(|(_, bar, _)| bar)
}

const OPEN: Bar = Bar::Open(BarOpen::BlockChange);
const QUIET: Bar = Bar::Shut(BarShut::Quiet);
const SHORT: Bar = Bar::Shut(BarShut::ShortBlock);

// why: each row is a workout time in ms and what the overlay shows then: block, bar and inverted countdown.
const EDGES: [(u64, usize, Bar, bool); 20] = [
    (0, 0, OPEN, false),
    (7_999, 0, OPEN, false),
    (8_000, 0, QUIET, false),
    (49_999, 0, QUIET, false),
    (50_000, 0, OPEN, true),
    (60_000, 1, SHORT, false),
    (100_999, 1, SHORT, false),
    (101_000, 1, SHORT, true),
    (103_999, 1, SHORT, true),
    (104_000, 2, OPEN, false),
    (111_999, 2, OPEN, false),
    (112_000, 2, QUIET, false),
    (138_999, 2, QUIET, false),
    (139_000, 2, OPEN, true),
    (149_000, 3, OPEN, false),
    (197_999, 3, QUIET, false),
    (198_000, 3, OPEN, true),
    (208_000, 4, OPEN, false),
    (257_999, 4, QUIET, false),
    (258_000, 4, OPEN, true),
];

#[test]
fn the_bar_opens_around_changes_only_on_blocks_of_45_seconds_or_more() {
    let ride = started(edges());
    for (elapsed, block, bar, inverted) in EDGES {
        assert_eq!(
            look(&ride, elapsed),
            Some((block, bar, inverted)),
            "at {elapsed} ms"
        );
    }
}

#[test]
fn with_auto_open_off_the_bar_stays_shut_but_the_countdown_still_inverts() {
    let config = Config {
        auto_open_bar: false,
        ..config()
    };
    let mut ride = chosen_with(config, edges());
    log(&mut ride, LogLine::WorkoutStarted, 0, at(secs(2)));
    assert_eq!(
        look(&ride, 50_000),
        Some((0, Bar::Shut(BarShut::AutoOff), true))
    );
    assert_eq!(
        look(&ride, 104_000),
        Some((2, Bar::Shut(BarShut::AutoOff), false))
    );
}

#[test]
fn a_bar_the_rider_closes_stays_shut_until_the_block_changes() {
    let mut ride = started(vec![Block::steady(60, 700), Block::steady(60, 900)]);
    assert_eq!(bar(&ride, 52_000), Some(OPEN));
    ride.apply(Event::Bar {
        request: BarRequest::Close,
        at_ms: when(52_000),
    });
    assert_eq!(bar(&ride, 55_000), Some(Bar::Shut(BarShut::Asked)));
    assert_eq!(bar(&ride, 60_000), Some(OPEN));
    assert_eq!(bar(&ride, 68_000), Some(QUIET));
}

#[test]
fn a_bar_the_rider_opens_stays_open_through_every_block_until_they_close_it() {
    let mut ride = started(vec![Block::steady(60, 700), Block::steady(60, 900)]);
    ride.apply(Event::Bar {
        request: BarRequest::Open,
        at_ms: when(20_000),
    });
    let kept = Some(Bar::Open(BarOpen::Asked));
    assert_eq!(bar(&ride, 30_000), kept);
    assert_eq!(bar(&ride, 60_000), kept);
    assert_eq!(bar(&ride, 80_000), kept, "past the first eight seconds");
    ride.apply(Event::Bar {
        request: BarRequest::Close,
        at_ms: when(80_000),
    });
    assert_eq!(bar(&ride, 81_000), Some(Bar::Shut(BarShut::Asked)));
    assert_eq!(bar(&ride, 112_000), Some(Bar::Shut(BarShut::Asked)));
}

#[test]
fn a_stop_in_the_last_seconds_never_opens_the_bar() {
    let mut ride = started(vec![Block::steady(60, 700), Block::steady(60, 900)]);
    pedal(&mut ride, 3, 50, 175);
    pedal(&mut ride, 51, 70, 0);
    let paused = Some((0, Bar::Shut(BarShut::Paused), false));
    assert_eq!(look(&ride, 70_000), paused);
}

#[test]
fn a_nudge_follows_five_seconds_off_target_and_clears_once_back() {
    let mut ride = started(vec![Block::steady(120, 700)]);
    pedal(&mut ride, 3, 7, 150);
    assert_eq!(ride.snapshot(at(7_500)).nudge, None);
    pedal(&mut ride, 8, 8, 150);
    let up = Nudge {
        direction: NudgeDirection::Up,
        target_watts: 175,
    };
    assert_eq!(ride.snapshot(at(secs(8))).nudge, Some(up));
    pedal(&mut ride, 9, 9, 170);
    assert_eq!(ride.snapshot(at(secs(9))).nudge, None);
    pedal(&mut ride, 10, 15, 200);
    let down = Nudge {
        direction: NudgeDirection::Down,
        target_watts: 175,
    };
    assert_eq!(ride.snapshot(at(secs(15))).nudge, Some(down));
    press(&mut ride, RiderAction::Trim(Trim::Ahead), at(15_500));
    assert_eq!(
        ride.snapshot(at(15_500)).nudge,
        None,
        "quiet while estimated"
    );
    let mut quiet = started(vec![Block::steady(120, 700)]);
    quiet.set_config(Config {
        nudge: false,
        ..config()
    });
    pedal(&mut quiet, 3, 20, 150);
    assert_eq!(quiet.snapshot(at(secs(20))).nudge, None);
    assert_eq!(
        quiet.snapshot(at(secs(30))).nudge,
        None,
        "quiet when power is missing"
    );
}
