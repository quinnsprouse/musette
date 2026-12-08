use super::act::{Act, apply, hold_at_end};
use super::tune::loop_at;
use crate::app::ride::overlay::Overlay;
use rune::{Key, KeyEvent, Tx};
use std::time::Duration;

// why: what the arrow keys move, alone and with Shift.
pub const STEP_S: i32 = 1;
pub const SHIFT_STEP_S: i32 = 10;

// why: the bench's wall clock is the window's own, in milliseconds: real time in a window, the virtual clock headless, so a recording plays the same every time.
pub fn wall_ms(clock_s: f64) -> u64 {
    Duration::try_from_secs_f64(clock_s).map_or(0, |clock| {
        u64::try_from(clock.as_millis()).unwrap_or(u64::MAX)
    })
}

// why: the next wake: the ride's own next change or the next whole second while playing, scaled to real time, or the bar loop's turn.
fn ask_wake(o: &Overlay, now_ms: u64, wall: u64, tx: &mut Tx) {
    let Some(bench) = o.bench() else {
        return;
    };
    let second = Duration::from_millis(bench.next_second_ms(wall).saturating_sub(now_ms));
    let ride = o.wake_in(now_ms).map_or(second, |wait| wait.min(second));
    if let Some(wait) = bench.wall_wait(Some(ride), wall) {
        tx.wake_after(wait);
    }
}

// why: the ride moved on to the bench's time; true when the overlay or the deck's clock changed.
fn settle(o: &mut Overlay, wall: u64, tx: &mut Tx) -> bool {
    hold_at_end(o, wall);
    let now = o.clock_at(wall);
    let changed = o.tick(now);
    let moved = o.bench_mut().is_some_and(|bench| {
        let second = bench.second(wall);
        let moved = second != bench.drawn;
        bench.drawn = second;
        moved
    });
    ask_wake(o, now, wall, tx);
    changed || moved
}

// why: a jump puts the overlay straight into the state it lands on; only time passing, the rider's requests and the pokes play their motion.
fn jumps(act: Act) -> bool {
    match act {
        Act::Seek(_) | Act::Moment(_) | Act::Workout(_) | Act::Spot(_) => true,
        Act::Step(by) => by < 0,
        Act::Play
        | Act::Speed(_)
        | Act::Bar
        | Act::Hide
        | Act::Mute(_)
        | Act::ZwiftMenu
        | Act::Skip
        | Act::OffTarget
        | Act::ZwiftQuits
        | Act::Motion(_)
        | Act::ShowTuning => false,
    }
}

// why: the one door for the deck, the keys and the timeline.
pub fn run(o: &mut Overlay, act: Act, tx: &mut Tx) {
    let wall = wall_ms(tx.clock());
    if apply(o, act, wall) && jumps(act) {
        tx.instant();
    }
    settle(o, wall, tx);
}

// why: window runtimes move only for a cause, and the clock is not one, so every change the clock brings asks for its motion, as the floating panel plays it.
pub fn poll(o: &mut Overlay, clock_s: f64, tx: &mut Tx) -> bool {
    let wall = wall_ms(clock_s);
    if let Some(bench) = o.bench_mut() {
        bench.anchor(wall);
    }
    let looped = loop_at(o, wall);
    let changed = settle(o, wall, tx) || looped;
    if changed {
        tx.animated();
    }
    changed
}

pub fn key_act(event: &KeyEvent) -> Option<Act> {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt {
        return None;
    }
    let by = if mods.shift { SHIFT_STEP_S } else { STEP_S };
    let typed = |c: &str| matches!(&event.key, Key::Text(text) if text.eq_ignore_ascii_case(c));
    if typed(" ") {
        Some(Act::Play)
    } else if typed("b") {
        Some(Act::Bar)
    } else if typed("h") {
        Some(Act::Hide)
    } else if event.key == Key::Left {
        Some(Act::Step(by.saturating_neg()))
    } else if event.key == Key::Right {
        Some(Act::Step(by))
    } else {
        None
    }
}

// why: Space, the arrows, B and H while the window has the keyboard, whatever control has focus.
pub fn key(o: &mut Overlay, event: &KeyEvent, tx: &mut Tx) -> bool {
    let act = key_act(event);
    act.inspect(|act| run(o, *act, tx)).is_some()
}
