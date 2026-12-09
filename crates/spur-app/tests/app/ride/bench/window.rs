use rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime};
use spur::app::ride::Overlay;
use spur::app::ride::bench::LEAD_S;
use spur::tokens;

// why: the deck must show every row without scrolling at this size, Tune shut.
const FITS: (f32, f32) = (1280.0, 760.0);
const FRAME_S: f64 = 1.0 / 60.0;
// why: long enough for any of the glass's motions to land.
const SETTLE_FRAMES: usize = 120;

fn window(size: (f32, f32)) -> Runtime<Overlay> {
    let mut rt = spur::bench_app().headless_runtime(size, Env::new(true, 1.0));
    rt.frame(0.0);
    frames(&mut rt, 2);
    rt
}

fn frames(rt: &mut Runtime<Overlay>, count: usize) {
    for _ in 0..count {
        rt.frame(FRAME_S);
    }
}

fn found(rt: &Runtime<Overlay>, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
}

fn bottom(rt: &Runtime<Overlay>, key: &str) -> f32 {
    found(rt, key).map_or(f32::MAX, |element| {
        let [_, y, _, h] = element.rect;
        y + h
    })
}

fn width(rt: &Runtime<Overlay>) -> f32 {
    found(rt, "pill").map_or(0.0, |element| element.rect[2])
}

fn press(rt: &mut Runtime<Overlay>, text: &str) {
    rt.key(KeyEvent {
        key: Key::Text(text.to_owned()),
        mods: Mods::default(),
    });
}

#[test]
fn every_row_fits_the_window_without_scrolling() {
    let rt = window(FITS);
    for key in [
        "bench-stage",
        "bench-track",
        "bench-play",
        "bench-moment-0",
        "bench-workout-12",
        "bench-bar",
        "bench-hide",
        "bench-spot-2",
        "bench-zwift-menu",
        "bench-skip",
        "bench-zwift-quits",
        "bench-sensor-2",
        "bench-off-target",
        "bench-slow-3",
        "bench-tune",
    ] {
        assert!(found(&rt, key).is_some(), "no {key}");
    }
    let stage = found(&rt, "bench-stage").map(|element| element.rect[3]);
    assert_eq!(stage, Some(tokens::BENCH_STAGE_HEIGHT));
    let keys = bottom(&rt, "bench-keys");
    assert!(keys <= FITS.1, "the keys line ends at {keys}");
}

#[test]
fn the_tuning_opens_below_the_motion_row() {
    let mut rt = window(tokens::BENCH_WINDOW);
    assert!(
        found(&rt, "bench-motion-defaults").is_none(),
        "shut at first"
    );
    let point = rt.find("bench-tune");
    assert!(point.is_some());
    let (x, y) = point.unwrap_or_default();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    frames(&mut rt, 2);
    for key in [
        "bench-motion-defaults",
        "bench-motion-copy",
        "bench-motion-loop",
    ] {
        assert!(found(&rt, key).is_some(), "no {key}");
    }
}

// why: the wash is the glass's first child, found by its key.
fn tint(rt: &Runtime<Overlay>) -> Option<f32> {
    let elements = rt.elements();
    let pill = elements
        .iter()
        .position(|element| element.key.as_deref() == Some("pill"));
    elements
        .iter()
        .find(|element| {
            pill.is_some()
                && element.parent == pill
                && element.key.as_deref() == Some(tokens::WASH_KEY)
        })
        .map(|element| element.opacity)
}

#[test]
fn hovering_the_pill_brightens_its_tint() {
    let mut rt = window(tokens::BENCH_WINDOW);
    assert_eq!(tint(&rt), Some(tokens::GLASS_REST), "at rest");
    let point = rt.find("pill");
    assert!(point.is_some(), "the pill is on the stage");
    let (x, y) = point.unwrap_or_default();
    rt.pointer_move(x, y);
    frames(&mut rt, SETTLE_FRAMES);
    assert_eq!(tint(&rt), Some(1.0), "hovered");
}

// why: the widths the glass passes through over `count` frames, and how many of them sat part-way between where it started and where it ended.
fn part_way(rt: &mut Runtime<Overlay>, count: usize) -> (f32, f32, usize) {
    let from = width(rt);
    let mut seen = Vec::new();
    for _ in 0..count {
        rt.frame(FRAME_S);
        seen.push(width(rt));
    }
    let to = width(rt);
    let between = seen
        .iter()
        .filter(|width| **width > from + 1.0 && **width < to - 1.0)
        .count();
    (from, to, between)
}

#[test]
fn the_rider_opens_the_bar_through_the_glass_not_in_a_cut() {
    let mut rt = window(tokens::BENCH_WINDOW);
    press(&mut rt, " ");
    frames(&mut rt, SETTLE_FRAMES);
    press(&mut rt, "b");
    let (pill, bar, between) = part_way(&mut rt, SETTLE_FRAMES);
    assert!(bar > pill, "the bar is wider: {pill} then {bar}");
    assert!(between >= 3, "only {between} frames part-way");
}

// why: the clock is no cause a window runtime moves for, so this is the bar the script opens at 18:50 as the bench's poll asks for its motion.
#[test]
fn the_clock_opens_the_bar_through_the_glass_not_in_a_cut() {
    let mut rt = window(tokens::BENCH_WINDOW);
    let point = rt.find("bench-moment-1");
    assert!(point.is_some(), "the bar-opens chip");
    let (x, y) = point.unwrap_or_default();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    let lead = usize::try_from(LEAD_S).unwrap_or(0);
    let (pill, bar, between) = part_way(&mut rt, lead.saturating_add(2).saturating_mul(60));
    assert!(bar > pill, "the bar is wider: {pill} then {bar}");
    assert!(between >= 3, "only {between} frames part-way");
}

#[test]
fn space_pauses_the_clock_in_the_window() {
    let mut rt = window(tokens::BENCH_WINDOW);
    let playing = |rt: &Runtime<Overlay>| rt.state.bench().is_some_and(|b| b.clock().playing());
    assert!(playing(&rt));
    press(&mut rt, " ");
    frames(&mut rt, 1);
    assert!(!playing(&rt));
}
