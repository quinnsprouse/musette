mod moments;
mod motion;
mod ride;
mod timeline;
mod window;

use spur::app::ride::bench::{self, Act, BenchClock, Speed};
use spur::app::ride::{BENCH_FLAG, Launch, Overlay, REPLAY_EPOCH_MS, launch, workouts_folder};
use std::path::Path;
use std::time::Duration;

// why: the window's clock in milliseconds; the bench anchors to whatever it first reads.
pub const WALL: u64 = 5_000;

pub fn bench() -> Overlay {
    bench::overlay(REPLAY_EPOCH_MS)
}

// why: an act as the bench's door runs it: the act, the stop at the timeline's end, then a tick at the bench's time.
pub fn act(o: &mut Overlay, act: Act, wall: u64) {
    assert!(bench::apply(o, act, wall));
    later(o, wall);
}

pub fn later(o: &mut Overlay, wall: u64) {
    bench::hold_at_end(o, wall);
    o.tick(o.clock_at(wall));
}

pub fn second(o: &Overlay, wall: u64) -> u64 {
    o.bench().map_or(u64::MAX, |bench| bench.second(wall))
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|arg| (*arg).to_owned()).collect()
}

#[test]
fn the_bench_starts_no_live_source_and_reads_no_workouts_folder() {
    let flag = args(&[BENCH_FLAG]);
    let bench = launch(&flag, false);
    assert!(matches!(bench, Launch::Bench));
    assert!(
        !bench.starts_sources(),
        "no log, Zwift watch, Bluetooth or journal"
    );
    assert_eq!(workouts_folder(bench, Some(Path::new("home"))), None);
    assert!(
        matches!(
            launch(&args(&[BENCH_FLAG, "--snap", "out.png"]), false),
            Launch::Bench
        ),
        "what follows is Rune's"
    );
    assert!(matches!(launch(&args(&[BENCH_FLAG]), true), Launch::Spur));
    assert!(matches!(
        launch(&args(&["--playground", BENCH_FLAG]), false),
        Launch::Spur
    ));
}

#[test]
fn the_bench_is_for_debug_builds_and_is_its_own_window() {
    const { assert!(bench::AVAILABLE, "tests build in debug") };
    let spec = spur::bench_spec();
    assert_eq!(spec.title, "Musette test bench");
    assert_eq!(spec.size, spur::tokens::BENCH_WINDOW);
    assert_eq!(spec.min_size, Some(spur::tokens::BENCH_MIN_WINDOW));
}

#[test]
fn a_frozen_clock_stands_still_and_never_asks_to_wake() {
    let clock = BenchClock::frozen(5_000, WALL);
    assert_eq!(clock.rate(), 0);
    assert_eq!(clock.now(WALL), 5_000);
    assert_eq!(clock.now(WALL.saturating_add(60_000)), 5_000);
    assert_eq!(clock.wall_wait(Duration::from_secs(1)), None);
}

#[test]
fn each_speed_runs_ride_time_that_many_times_faster() {
    for speed in Speed::ALL {
        let mut clock = BenchClock::frozen(5_000, WALL);
        clock.set_speed(speed, WALL);
        clock.play(true, WALL);
        assert_eq!(clock.rate(), speed.factor());
        let later = clock.now(WALL.saturating_add(1_000));
        assert_eq!(
            later,
            5_000_u64.saturating_add(speed.factor().saturating_mul(1_000))
        );
    }
}

#[test]
fn changing_the_rate_never_moves_ride_time() {
    let mut clock = BenchClock::frozen(0, WALL);
    clock.play(true, WALL);
    let one = WALL.saturating_add(2_000);
    assert_eq!(clock.now(one), 2_000);
    clock.set_speed(Speed::Sixteen, one);
    assert_eq!(clock.now(one), 2_000, "no jump at the change");
    let two = one.saturating_add(500);
    assert_eq!(clock.now(two), 10_000);
    clock.play(false, two);
    assert_eq!(clock.now(two.saturating_add(9_000)), 10_000, "paused holds");
}

#[test]
fn wakes_are_scaled_to_real_time_and_never_early() {
    let mut clock = BenchClock::frozen(0, WALL);
    clock.play(true, WALL);
    let second = Duration::from_secs(1);
    assert_eq!(clock.wall_wait(second), Some(second));
    clock.set_speed(Speed::Four, WALL);
    assert_eq!(clock.wall_wait(second), Some(Duration::from_millis(250)));
    clock.set_speed(Speed::Sixteen, WALL);
    // why: 1000 / 16 is 62.5; rounding up keeps the wake at or after the change.
    assert_eq!(clock.wall_wait(second), Some(Duration::from_millis(63)));
}

#[test]
fn the_window_clock_reads_as_whole_milliseconds() {
    assert_eq!(bench::wall_ms(0.0), 0);
    assert_eq!(bench::wall_ms(1.5), 1_500);
    assert_eq!(bench::wall_ms(-1.0), 0, "never before the start");
}

#[test]
fn a_plain_overlay_ignores_bench_acts() {
    let mut o = Overlay::new(spur_core::ride::Config::default(), WALL);
    assert!(!bench::apply(&mut o, Act::Play, WALL));
    assert_eq!(o.clock_at(WALL), WALL, "the wall clock");
}
