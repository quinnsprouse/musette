use super::{WALL, act};
use spur::app::ride::bench::{self, Act, Tune};
use spur::app::ride::{Face, Knob, Overlay, Slow, Tuning, Turn};
use spur::tokens;
use std::time::Duration;

fn period_ms() -> u64 {
    u64::try_from(Duration::from_secs_f32(tokens::BAR_LOOP_S).as_millis()).unwrap_or(u64::MAX)
}

// why: the clock held still, so only the loop turns the bar.
fn paused() -> Overlay {
    let mut o = super::bench();
    act(&mut o, Act::Play, WALL);
    assert_eq!(o.bench().map(|b| b.clock().playing()), Some(false));
    o
}

fn tune(o: &mut Overlay, change: Tune, wall: u64) {
    act(o, Act::Motion(change), wall);
}

fn looping(o: &Overlay) -> Option<bool> {
    o.bench().map(|bench| bench.looping())
}

#[test]
fn slow_motion_and_the_steppers_change_the_tuning_and_never_the_ride() {
    let mut o = paused();
    assert_eq!(o.tuning(), Tuning::default());
    tune(&mut o, Tune::Slow(Slow::Quarter), WALL);
    assert_eq!(o.tuning().slow, Slow::Quarter);
    tune(&mut o, Tune::Turn(Knob::OpenDuration, Turn::Up), WALL);
    assert!(o.tuning().open.duration > tokens::GLASS_OPEN.duration);
    let face = Face::of(o.snapshot());
    tune(&mut o, Tune::Turn(Knob::BarTravel, Turn::Down), WALL);
    assert_eq!(
        Face::of(o.snapshot()),
        face,
        "tuning never touches the ride"
    );
}

#[test]
fn the_tuning_stays_shut_until_asked_for() {
    let mut o = paused();
    assert_eq!(o.bench().map(|b| b.tuning_open()), Some(false));
    act(&mut o, Act::ShowTuning, WALL);
    assert_eq!(o.bench().map(|b| b.tuning_open()), Some(true));
}

#[test]
fn back_to_the_defaults_keeps_the_slow_motion() {
    let mut o = paused();
    tune(&mut o, Tune::Slow(Slow::Tenth), WALL);
    tune(&mut o, Tune::Turn(Knob::Fade, Turn::Up), WALL);
    tune(&mut o, Tune::Defaults, WALL);
    assert_eq!(
        o.tuning(),
        Tuning {
            slow: Slow::Tenth,
            ..Tuning::default()
        }
    );
}

#[test]
fn the_loop_opens_and_closes_the_bar_on_its_period_until_stopped() {
    let mut o = paused();
    let open = |o: &Overlay| o.snapshot().bar.is_open();
    let was = open(&o);
    tune(&mut o, Tune::Loop, WALL);
    assert_eq!(looping(&o), Some(true));
    assert!(!bench::loop_at(&mut o, WALL), "nothing before its period");
    let period = period_ms();
    let due = WALL.saturating_add(period);
    assert!(bench::loop_at(&mut o, due));
    o.tick(o.clock_at(due));
    assert_ne!(open(&o), was, "the bar turned over");
    let again = due.saturating_add(period);
    assert!(bench::loop_at(&mut o, again));
    o.tick(o.clock_at(again));
    assert_eq!(open(&o), was, "and back");
    tune(&mut o, Tune::Loop, again);
    assert_eq!(looping(&o), Some(false));
    assert!(!bench::loop_at(&mut o, again.saturating_add(period)));
}

#[test]
fn a_slowed_loop_waits_as_much_longer_as_the_motion_is_slowed() {
    let mut o = paused();
    tune(&mut o, Tune::Slow(Slow::Half), WALL);
    tune(&mut o, Tune::Loop, WALL);
    let period = period_ms();
    assert!(!bench::loop_at(&mut o, WALL.saturating_add(period)));
    assert!(bench::loop_at(
        &mut o,
        WALL.saturating_add(period.saturating_mul(2))
    ));
}
