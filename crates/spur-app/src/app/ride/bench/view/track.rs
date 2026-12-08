use super::super::Act;
use super::super::run::run;
use super::super::state::Bench;
use crate::app::ride::overlay::Overlay;
use crate::tokens::{self, Palette};
use rune::{Color, Cx, Drag, El, Path, Shape, Tx, el};
use spur_core::workout::{PROFILE_FULL_HEIGHT, ProfileBar};

const TRACK: &str = "bench-track";

fn points(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

// why: a target in thousandths of the workout's highest as a bar's height, from a sliver up to the bars' full height.
fn height(permille: u32) -> f32 {
    let share = (points(permille) / points(PROFILE_FULL_HEIGHT)).clamp(0.0, 1.0);
    tokens::BENCH_BAR_MIN + share * (tokens::BENCH_BARS_HEIGHT - tokens::BENCH_BAR_MIN)
}

// why: a steady block is a plain bar; a ramp is its slope, drawn in the bar's own points.
fn bar(profile: &ProfileBar, left: f32, width: f32, colour: Color) -> El {
    let floor = tokens::BENCH_BARS_HEIGHT;
    let placed = el().absolute(left, 0.0).w(width).h(floor);
    if profile.start_height == profile.end_height {
        let tall = height(profile.start_height);
        return placed.child(
            el().absolute(0.0, floor - tall)
                .w(width)
                .h(tall)
                .fill(colour),
        );
    }
    let outline = Path::new()
        .move_to([0.0, floor])
        .line_to([0.0, floor - height(profile.start_height)])
        .line_to([width, floor - height(profile.end_height)])
        .line_to([width, floor])
        .close();
    placed.shape(Shape::new().fill_path(&outline, colour))
}

// why: every block at its place on the track, `scale` points a second, in one colour.
fn bars(bench: &Bench, scale: f32, width: f32, colour: Color) -> El {
    let timeline = bench.timeline();
    let mut start = timeline.offset_s;
    let mut drawn = Vec::with_capacity(timeline.bars.len());
    for profile in &timeline.bars {
        let left = points(start) * scale;
        drawn.push(bar(profile, left, points(profile.seconds) * scale, colour));
        start = start.saturating_add(profile.seconds);
    }
    el().absolute(0.0, 0.0)
        .w(width)
        .h(tokens::BENCH_BARS_HEIGHT)
        .children(drawn)
}

fn dot(x: f32, p: Palette) -> El {
    el().absolute(
        x - tokens::BENCH_DOT / tokens::BOTH_SIDES,
        tokens::BENCH_DOT_TOP,
    )
    .size(tokens::BENCH_DOT, tokens::BENCH_DOT)
    .radius(tokens::BENCH_DOT / tokens::BOTH_SIDES)
    .fill(p.muted)
}

fn playhead(x: f32, p: Palette) -> [El; 2] {
    let line = el()
        .absolute(x - tokens::BENCH_PLAYHEAD / tokens::BOTH_SIDES, 0.0)
        .w(tokens::BENCH_PLAYHEAD)
        .h(tokens::BENCH_BARS_TOP + tokens::BENCH_BARS_HEIGHT)
        .fill(p.text);
    let handle = el()
        .absolute(x - tokens::BENCH_HANDLE / tokens::BOTH_SIDES, 0.0)
        .size(tokens::BENCH_HANDLE, tokens::BENCH_HANDLE)
        .radius(tokens::BENCH_HANDLE / tokens::BOTH_SIDES)
        .fill(p.text);
    [line, handle]
}

// why: a press jumps to the second under it and a drag scrubs; both land at once.
fn seek(o: &mut Overlay, drag: &Drag, tx: &mut Tx) {
    let Some(second) = o
        .bench()
        .map(|bench| bench.timeline().second_at(drag.x, drag.w))
    else {
        return;
    };
    if !drag.cancelled() {
        run(o, Act::Seek(second), tx);
    }
}

// why: the workout's blocks drawn to their lengths and targets, the part ridden a step brighter than the part ahead, the playhead, and a dot under each moment.
pub fn track(bench: &Bench, second: u64, cx: &Cx<Overlay>, p: Palette) -> El {
    let width = cx
        .layout_size(TRACK)
        .map_or(tokens::BENCH_TRACK_GUESS, |[width, _]| width);
    let length = points(bench.timeline().length_s.max(1));
    let scale = width / length;
    let at = points(u32::try_from(second).unwrap_or(u32::MAX)) * scale;
    let ridden = el()
        .absolute(0.0, 0.0)
        .w(at.clamp(0.0, width))
        .h(tokens::BENCH_BARS_HEIGHT)
        .clip_rounded(0.0)
        .child(bars(bench, scale, width, p.faint));
    let layer = el()
        .absolute(0.0, tokens::BENCH_BARS_TOP)
        .w(width)
        .h(tokens::BENCH_BARS_HEIGHT)
        .child(bars(bench, scale, width, p.line))
        .child(ridden);
    let baseline = el()
        .absolute(0.0, tokens::BENCH_BARS_TOP + tokens::BENCH_BARS_HEIGHT)
        .w(width)
        .h(tokens::BENCH_BASELINE)
        .fill(p.line);
    let dots = bench
        .moments()
        .iter()
        .map(|moment| dot(points(moment.turn) * scale, p));
    el().key(TRACK)
        .label("Timeline")
        .grow(1.0)
        .min_w(0.0)
        .h(tokens::BENCH_TRACK_HEIGHT)
        .child(layer)
        .child(baseline)
        .children(dots)
        .children(playhead(at, p))
        .on_drag(|o: &mut Overlay, drag: &mut Drag, tx: &mut Tx| seek(o, drag, tx))
}
