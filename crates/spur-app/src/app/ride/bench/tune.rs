use crate::app::ride::motion::{Knob, Slow, Tuning, Turn};
use crate::app::ride::overlay::Overlay;
use crate::tokens;
use spur_core::ride::{BarRequest, Event};
use std::time::Duration;

// why: what the bench's Motion row can do: slow every motion, nudge one tuned value, go back to the tokens, or open and close the bar on a loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tune {
    Slow(Slow),
    Turn(Knob, Turn),
    Defaults,
    Loop,
}

// why: the loop's next turn, in real time; a slowed motion gets the same share of its period, so a whole open and close still fits.
fn loop_due(o: &Overlay, wall_ms: u64) -> u64 {
    let period = tokens::BAR_LOOP_S / o.tuning().slow.factor();
    let millis = Duration::try_from_secs_f32(period).map_or(u64::MAX, |period| {
        u64::try_from(period.as_millis()).unwrap_or(u64::MAX)
    });
    wall_ms.saturating_add(millis)
}

pub fn tune(o: &mut Overlay, tune: Tune, wall_ms: u64) {
    let tuning = o.tuning();
    let next = match tune {
        Tune::Slow(slow) => Tuning { slow, ..tuning },
        Tune::Turn(knob, turn) => tuning.turned(knob, turn),
        Tune::Defaults => Tuning {
            slow: tuning.slow,
            ..Tuning::default()
        },
        Tune::Loop => tuning,
    };
    o.set_tuning(next);
    if tune == Tune::Loop {
        let due = loop_due(o, wall_ms);
        if let Some(bench) = o.bench_mut() {
            bench.bar_loop = match bench.bar_loop {
                Some(_) => None,
                None => Some(due),
            };
        }
    }
}

// why: called from the overlay's poll; when the loop is due, the bar turns over through the ride's own event, as the menu would.
pub fn loop_at(o: &mut Overlay, wall_ms: u64) -> bool {
    let Some(due) = o.bench().and_then(|bench| bench.bar_loop) else {
        return false;
    };
    if wall_ms < due {
        return false;
    }
    let request = if o.snapshot().bar.is_open() {
        BarRequest::Close
    } else {
        BarRequest::Open
    };
    let at_ms = o.clock_at(wall_ms);
    o.apply(Event::Bar { request, at_ms });
    let next = loop_due(o, wall_ms);
    if let Some(bench) = o.bench_mut() {
        bench.bar_loop = Some(next);
    }
    true
}
