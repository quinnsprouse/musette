use super::clock::Speed;
use super::poke::poke;
use super::tune::{Tune, tune};
use super::workouts::WORKOUTS;
use crate::app::ride::menu::{Control, available};
use crate::app::ride::overlay::Overlay;
use crate::app::ride::panel::Spot;
use spur_core::ride::{BarRequest, Event, OverlayRequest, Presence, Sensor};

// why: a trainer target this far above the plan's is plainly not the plan's, well past the ride's tolerance for rounding.
pub const OFF_TARGET_WATTS: u32 = 100;

// why: everything the bench can do: its deck, its keys and its timeline all send one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Play,
    Speed(Speed),
    // why: a point on the timeline, as a whole second of the script.
    Seek(u32),
    // why: the arrow keys, in seconds, back when negative.
    Step(i32),
    Moment(usize),
    Workout(usize),
    Bar,
    Hide,
    Spot(Spot),
    Mute(Sensor),
    ZwiftMenu,
    Skip,
    OffTarget,
    ZwiftQuits,
    Motion(Tune),
    ShowTuning,
}

fn ms(second: u32) -> u64 {
    u64::from(second).saturating_mul(1_000)
}

// why: the ride rebuilt from its script at `second`; a pill the rider hid or showed stays so, as it would on the panel.
fn go(o: &mut Overlay, second: u32, wall_ms: u64) {
    let request = match o.ride().presence() {
        Presence::Following => None,
        Presence::Shown => Some(OverlayRequest::Show),
        Presence::Hidden => Some(OverlayRequest::Hide),
    };
    let Some(bench) = o.bench_mut() else {
        return;
    };
    let mut ride = bench.rebuild(second, wall_ms);
    if let Some(request) = request {
        let at_ms = bench.now(wall_ms);
        ride.apply(Event::Overlay { request, at_ms });
    }
    o.set_ride(ride);
}

// why: a few seconds before the change that makes the moment, at 1×, playing, so the overlay is seen turning into it.
fn play_into(o: &mut Overlay, second: u32, wall_ms: u64) {
    go(o, second, wall_ms);
    if let Some(bench) = o.bench_mut() {
        bench.clock.set_speed(Speed::One, wall_ms);
        bench.clock.play(true, wall_ms);
    }
}

fn moment(o: &mut Overlay, index: usize, wall_ms: u64) {
    let from = o
        .bench()
        .and_then(|bench| bench.moments().get(index))
        .map(|moment| moment.from());
    if let Some(from) = from {
        play_into(o, from, wall_ms);
    }
}

fn workout(o: &mut Overlay, index: usize, wall_ms: u64) {
    let (Some(workout), Some(bench)) = (WORKOUTS.get(index), o.bench_mut()) else {
        return;
    };
    bench.choose(workout.script);
    let first = bench.moments().first().map_or(0, |moment| moment.from());
    play_into(o, first, wall_ms);
}

fn second(o: &Overlay, wall_ms: u64) -> u32 {
    let second = o.bench().map_or(0, |bench| bench.second(wall_ms));
    u32::try_from(second).unwrap_or(u32::MAX)
}

// why: ahead moves the clock and lets the script's events arrive as they would; back rebuilds the ride at the earlier second.
fn step(o: &mut Overlay, by: i32, wall_ms: u64) {
    let at = second(o, wall_ms);
    let to = at.saturating_add_signed(by);
    let Some(bench) = o.bench_mut() else {
        return;
    };
    let to = to.min(bench.timeline().length_s);
    if to > at {
        let ride = bench.start_ms.saturating_add(ms(to));
        bench.clock.set(ride, wall_ms);
    } else {
        go(o, to, wall_ms);
    }
}

// why: Play at the end starts the workout over.
fn play(o: &mut Overlay, wall_ms: u64) {
    let Some(bench) = o.bench() else {
        return;
    };
    let playing = bench.clock().playing();
    let at_end = bench.now(wall_ms) >= bench.end_ms();
    if at_end && !playing {
        go(o, 0, wall_ms);
    }
    if let Some(bench) = o.bench_mut() {
        bench.clock.play(!playing, wall_ms);
    }
}

// why: the rider's own requests, as the hotkey and the menu send them, stamped on the bench's clock; one the menu would not offer now does nothing.
fn overlay_event(o: &Overlay, act: Act, at_ms: u64) -> Option<Event> {
    let snapshot = o.snapshot();
    match act {
        Act::Bar if available(Control::Bar, &o.menu_input(0)) => Some(Event::Bar {
            request: if snapshot.bar.is_open() {
                BarRequest::Close
            } else {
                BarRequest::Open
            },
            at_ms,
        }),
        Act::Hide => Some(Event::Overlay {
            request: if snapshot.hidden {
                OverlayRequest::Show
            } else {
                OverlayRequest::Hide
            },
            at_ms,
        }),
        Act::Bar
        | Act::Play
        | Act::Speed(_)
        | Act::Seek(_)
        | Act::Step(_)
        | Act::Moment(_)
        | Act::Workout(_)
        | Act::Spot(_)
        | Act::Mute(_)
        | Act::ZwiftMenu
        | Act::Skip
        | Act::OffTarget
        | Act::ZwiftQuits
        | Act::Motion(_)
        | Act::ShowTuning => poke(o, act, at_ms),
    }
}

fn own(o: &mut Overlay, act: Act, wall_ms: u64) {
    let Some(bench) = o.bench_mut() else {
        return;
    };
    match act {
        Act::Speed(speed) => bench.clock.set_speed(speed, wall_ms),
        Act::Mute(sensor) => {
            let muted = bench.muted.get_mut(sensor);
            *muted = !*muted;
        }
        Act::ShowTuning => bench.tuning_open = !bench.tuning_open,
        Act::Play
        | Act::Spot(_)
        | Act::Seek(_)
        | Act::Step(_)
        | Act::Moment(_)
        | Act::Workout(_)
        | Act::Bar
        | Act::Hide
        | Act::ZwiftMenu
        | Act::Skip
        | Act::OffTarget
        | Act::ZwiftQuits
        | Act::Motion(_) => {}
    }
}

// why: what an act does to the overlay at `wall_ms`, without waking anything; the caller ticks and asks for the next wake. False when there is no bench.
pub fn apply(o: &mut Overlay, act: Act, wall_ms: u64) -> bool {
    let Some(bench) = o.bench_mut() else {
        return false;
    };
    bench.anchor(wall_ms);
    match act {
        Act::Play => play(o, wall_ms),
        Act::Seek(second) => go(o, second, wall_ms),
        Act::Step(by) => step(o, by, wall_ms),
        Act::Moment(index) => moment(o, index, wall_ms),
        Act::Workout(index) => workout(o, index, wall_ms),
        Act::Motion(change) => tune(o, change, wall_ms),
        Act::Spot(spot) => o.set_spot(spot),
        Act::Speed(_) | Act::Mute(_) | Act::ShowTuning => own(o, act, wall_ms),
        Act::Bar | Act::Hide | Act::ZwiftMenu | Act::Skip | Act::OffTarget | Act::ZwiftQuits => {}
    }
    let now = o.clock_at(wall_ms);
    if let Some(event) = overlay_event(o, act, now) {
        o.apply(event);
    }
    true
}

// why: the clock stops at the timeline's end, and the ride stands there.
pub fn hold_at_end(o: &mut Overlay, wall_ms: u64) {
    if let Some(bench) = o.bench_mut()
        && bench.clock.playing()
        && bench.now(wall_ms) >= bench.end_ms()
    {
        let end = bench.end_ms();
        bench.clock.set(end, wall_ms);
        bench.clock.play(false, wall_ms);
    }
}
