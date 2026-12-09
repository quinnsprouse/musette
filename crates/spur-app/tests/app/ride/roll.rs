use super::pill::open;
use super::playing;
use rune::motion_gate::Run;
use spur::app::ride::{Face, Lead, Morph, Overlay, REPLAY_EPOCH_MS, Time, numerals};
use spur::tokens;
use spur_core::numeric_text::Turn;
use std::collections::BTreeMap;

fn clock(overlay: &Overlay) -> String {
    match Face::of(overlay.snapshot()).lead {
        Lead::Clock(Time::Minutes(text)) => text,
        Lead::Clock(Time::Hours { .. }) | Lead::Words(_) | Lead::None => String::new(),
    }
}

fn arrived(overlay: &Overlay) -> usize {
    let cells = overlay.clock().cells();
    let now = cells.iter().filter_map(|cell| cell.now);
    now.filter(|glyph| glyph.came.is_some()).count()
}

// why: the view rolls what the overlay's record says changed, so the record must always be of the time on the pill, roll on a tick, and hold nothing over a change of the glass itself.
#[test]
fn the_record_follows_the_countdown_through_a_whole_ride() {
    let mut overlay = playing("demo");
    let (mut rolled, mut put) = (0_u32, 0_u32);
    for second in 0..1500_u64 {
        let before = clock(&overlay);
        let changed = overlay.tick(REPLAY_EPOCH_MS.saturating_add(second.saturating_mul(1000)));
        let after = clock(&overlay);
        assert_eq!(overlay.clock().text(), after, "at {second} s");
        if !changed || before == after {
            continue;
        }
        let ticked =
            matches!(overlay.morph(), Morph::Within) && !before.is_empty() && !after.is_empty();
        if ticked {
            rolled = rolled.saturating_add(1);
            assert!(arrived(&overlay) > 0, "{before} to {after} rolls");
            let left = overlay
                .clock()
                .cells()
                .iter()
                .filter_map(|cell| cell.was)
                .count();
            assert!(
                left > 0,
                "{before} to {after} leaves a glyph on its way out"
            );
        } else {
            put = put.saturating_add(1);
            assert_eq!(arrived(&overlay), 0, "{before} to {after} is simply there");
        }
    }
    assert!(rolled > 100, "the demo ride ticks: {rolled}");
    assert!(
        put > 0,
        "and its countdown is shown afresh at least once: {put}"
    );
}

fn waits(of: u16) -> Vec<f32> {
    (0..of)
        .map(|rank| numerals::wait(Turn { rank, of }))
        .collect()
}

fn close(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 5e-4)
}

// why: the turns the system gives glyphs that change together: one goes at once, two are 0.119 s apart, and three or more spread evenly over 0.16 s.
#[test]
fn glyphs_that_change_together_take_the_systems_turns() {
    assert!(close(&waits(1), &[0.0]));
    assert!(close(&waits(2), &[0.0, 0.1192]), "{:?}", waits(2));
    assert!(close(&waits(3), &[0.0, 0.08, 0.16]), "{:?}", waits(3));
    assert!(
        close(&waits(5), &[0.0, 0.04, 0.08, 0.12, 0.16]),
        "{:?}",
        waits(5)
    );
}

// why: a roll is drawn for as long as it can be seen and no longer: never shorter than the fade, never longer than the slide's spring is run for, and a small glyph's is over sooner than a large one's.
#[test]
fn a_roll_lasts_as_long_as_it_can_be_seen() {
    let lasts = |travel: f32| numerals::arrive(travel, 0.0).duration();
    let (small, large) = (lasts(8.0), lasts(-20.0));
    let least = f64::from(tokens::NUMERIC_SOFT.lasts);
    let most = f64::from(tokens::NUMERIC_SLIDE.lasts);
    assert!(
        least <= small && small <= large && large <= most,
        "{small} {large}"
    );
    assert!(small < large, "{small} {large}");
    assert!(
        (lasts(8.0) - small).abs() < f64::EPSILON,
        "the same travel is the same roll"
    );
}

// why: a glyph starts as soft as a quarter of its height, shrunk with it to two fifths.
#[test]
fn the_blur_is_a_share_of_the_glyphs_height() {
    let soft = numerals::haze_absent(40.0);
    let expected = tokens::NUMERIC_BLUR * 40.0 * tokens::NUMERIC_SCALE;
    assert!((soft - expected).abs() < 1e-4, "{soft}");
    assert!(soft < 4.0, "inside what an entrance may blur: {soft}");
}

const HZ: f64 = 120.0;
const SECOND: usize = 120;

// why: which frames of a story at 120 Hz draw a countdown glyph somewhere, or as faint, other than the frame before did.
fn moving(story: &str, frames: usize) -> Vec<bool> {
    let mut run = Run::new(open(story), HZ);
    let mut last: BTreeMap<String, (f32, [f32; 4])> = BTreeMap::new();
    let mut moving = Vec::new();
    for _ in 0..frames {
        run.step_n(1);
        let frame = run.rec.frames.saturating_sub(1);
        let mut moved = false;
        let glyphs = run
            .rec
            .tracks
            .iter()
            .filter(|track| track.path.contains("glyph-"));
        for track in glyphs {
            let Some((_, snap)) = track.frames.iter().find(|(at, _)| *at == frame) else {
                continue;
            };
            let now = (snap.op, snap.vis);
            if let Some(then) = last.insert(track.path.clone(), now) {
                moved |= then != now;
            }
        }
        moving.push(moved);
    }
    moving
}

// why: how many frames a roll that starts at `from` moves for, looking no further than the next second's change.
fn rolls_for(moving: &[bool], from: usize) -> usize {
    let within: Vec<bool> = moving
        .iter()
        .skip(from)
        .take(SECOND.saturating_sub(1))
        .copied()
        .collect();
    let last = within.iter().rposition(|moved| *moved);
    last.map_or(0, |at| at.saturating_add(1))
}

// why: the steady ride may draw 72 frames a second (performance.json), and a 120 Hz display draws every frame a roll moves in, so the pill's every-second roll of one digit must be still within 72 frames. It is counted here with no screen, where a locked or busy Mac cannot hide it. The roll of every glyph, once a minute, may take the 0.8 s the slide's spring is run for.
#[test]
fn a_roll_in_the_pill_is_still_within_its_frames() {
    let moving = moving(
        "Overlay/Motion/Digits in the pill",
        SECOND.saturating_mul(3),
    );
    let first = moving.iter().position(|moved| *moved).unwrap_or(0);
    let one = rolls_for(&moving, first);
    let all = rolls_for(&moving, first.saturating_add(SECOND));
    assert!((30..=72).contains(&one), "one digit rolls for {one} frames");
    assert!(one < all && all <= 96, "every glyph rolls for {all} frames");
}
