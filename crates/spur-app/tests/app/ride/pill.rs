use crate::support::{State, settle};
use rune::{Env, Runtime};
use spur::app::Storage;
use spur::app::ride::words::UNIT_SPACE;
use spur::app::ride::{
    Face, Fixture, Lead, Number, STORIES, Time, Tone, board_config, fixture_with,
};
use spur::tokens::{OVERLAY_PANEL, PLAYGROUND_WINDOW};
use spur_core::clock_text::MISSING;
use spur_core::ride::Shown;

pub fn open(story: &str) -> Runtime<State> {
    let mut rt =
        spur::app(Storage::memory()).headless_runtime(PLAYGROUND_WINDOW, Env::new(false, 1.0));
    rt.frame(0.0);
    settle(&mut rt);
    rt.open_playground(story, None);
    settle(&mut rt);
    rt
}

pub fn face(story: &Fixture) -> Face {
    let overlay = fixture_with(story.script, story.second, board_config());
    Face::with_plan(overlay.snapshot(), overlay.ride().plan())
}

// why: a time in hours draws thin spaces before its units but is named as written, "1h 42m", so either counts.
pub fn drawn(rt: &Runtime<State>, text: &str) -> bool {
    rt.elements().iter().any(|element| {
        element.text.as_deref() == Some(text) || element.label.as_deref() == Some(text)
    })
}

// why: the bar sets a reading and its target in one line of text, so the number is found at its start.
fn leads(rt: &Runtime<State>, text: &str) -> bool {
    rt.elements().iter().any(|element| {
        element
            .text
            .as_deref()
            .is_some_and(|drawn| drawn.starts_with(text))
    })
}

pub fn rect(rt: &Runtime<State>, key: &str) -> Option<[f32; 4]> {
    rt.playground_element(key).map(|element| element.rect)
}

fn width(rt: &Runtime<State>, key: &str) -> Option<f32> {
    rect(rt, key).map(|[_, _, width, _]| width)
}

#[test]
fn a_reading_is_fresh_held_dimmed_or_a_dash() {
    let fresh = Number::of(Shown::Fresh(212));
    assert_eq!((fresh.text.as_str(), fresh.tone), ("212", Tone::Fresh));
    let held = Number::of(Shown::Held(146));
    assert_eq!((held.text.as_str(), held.tone), ("146", Tone::Held));
    let missing = Number::of(Shown::Missing);
    assert_eq!((missing.text.as_str(), missing.tone), (MISSING, Tone::Held));
}

#[test]
fn past_ninety_nine_minutes_a_time_reads_in_hours_and_minutes() {
    assert_eq!(Time::of(5_999).text(), "99:59");
    assert_eq!(Time::of(6_000).text(), "1h 40m");
    assert_eq!(Time::of(6_259).text(), "1h 44m");
}

// why: in hours the units sit smaller on the digits' baseline with a thin space before them, so "1h 59m" never reads as subscripts jammed against the digits.
#[test]
fn hours_set_their_units_apart_but_read_as_written() {
    for name in [
        "Overlay/Blocks/Over 99:59",
        "Overlay/Blocks/Over 99:59 in the bar",
    ] {
        let rt = open(name);
        let spaced = rt.elements().into_iter().any(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.contains(UNIT_SPACE))
                && element
                    .label
                    .as_deref()
                    .is_some_and(|label| label.ends_with('m'))
        });
        assert!(spaced, "{name}");
    }
}

fn assert_story(story: &Fixture) {
    let face = face(story);
    let rt = open(story.name);
    assert!(rect(&rt, "pill").is_some(), "{} draws the pill", story.name);
    assert_lead(&rt, &face, story.name);
    let numbers = face.bar.as_ref().map_or_else(
        || face.numbers.clone(),
        |sheet| Some((sheet.power.number.clone(), sheet.heart.number.clone())),
    );
    assert!(
        numbers.is_none_or(|(power, heart)| leads(&rt, &power.text) && leads(&rt, &heart.text)),
        "{} shows both readings",
        story.name
    );
    assert!(
        face.note.as_deref().is_none_or(|note| drawn(&rt, note)),
        "{} says why it shows numbers only",
        story.name
    );
    assert_eq!(
        rect(&rt, "pill-estimated").is_some(),
        face.estimated && face.bar.is_none(),
        "{} marks an estimated position only when it is one",
        story.name
    );
    let counting = face
        .bar
        .as_ref()
        .is_some_and(|sheet| matches!(sheet.lead, Lead::Clock(_)));
    assert_eq!(
        rect(&rt, "bar-estimated").is_some(),
        face.estimated && counting,
        "{} marks an estimated countdown in the bar only when it is one",
        story.name
    );
    assert_eq!(
        rect(&rt, "bar").is_some(),
        face.bar.is_some(),
        "{} draws the bar only when it is open",
        story.name
    );
}

fn assert_lead(rt: &Runtime<State>, face: &Face, name: &str) {
    let lead = face.bar.as_ref().map_or(&face.lead, |sheet| &sheet.lead);
    let shown = match lead {
        Lead::Clock(time) => drawn(rt, &time.text()),
        Lead::Words(text) => drawn(rt, text),
        Lead::None => rect(rt, "pill-lead").is_none(),
    };
    assert!(shown, "{name} leads with {lead:?}");
}

#[test]
fn every_overlay_story_draws_its_pill_and_the_words_its_snapshot_gives() {
    for story in STORIES {
        assert_story(story);
    }
}

#[test]
fn synced_rides_show_the_name_before_a_frame_and_hide_missing_power_on_pause() {
    let name = open("Overlay/Synced/Name only");
    assert!(drawn(&name, "Ericsson +2"));
    assert!(rect(&name, "pill-lead").is_none());
    let pause = open("Overlay/Synced/Paused");
    assert!(drawn(&pause, "1:08"));
    assert!(drawn(&pause, "Target 86 W"));
    assert!(rect(&pause, "pill-power").is_none());
}

#[test]
fn synced_rides_draw_the_observed_countdown_and_keep_live_and_target_watts_separate() {
    let active = open("Overlay/Synced/Live watts");
    assert!(drawn(&active, "0:18"));
    assert!(drawn(&active, "178"));
    assert!(drawn(&active, "Target 171 W"));
    let back = open("Overlay/Synced/Bluetooth returns");
    assert!(drawn(&back, "0"));
    assert!(!drawn(&back, "178"));
    assert_eq!(width(&active, "pill"), width(&back, "pill"));
    let bar = open("Overlay/Synced/Bar");
    assert!(drawn(&bar, "Ericsson +2"));
    assert!(drawn(&bar, "0:18"));
    assert!(leads(&bar, "178"));
    assert!(drawn(&bar, "64:19 left"));
}

#[test]
fn synced_bar_draws_the_verified_range_and_highlights_the_active_block() {
    let bar = open("Overlay/Synced/Workout profile");
    assert!(drawn(&bar, "Block 16 of 32"));
    assert!(drawn(&bar, "Ericsson +2"));
    assert!(drawn(&bar, "2:09"));
    assert!(leads(&bar, "90 / 76 W"));
    assert!(leads(&bar, "82"));
    assert!(drawn(&bar, "Blocks 8–22 · 49:10 left"));
    assert!(rect(&bar, "bar-profile").is_some());
    assert!(rect(&open("Overlay/Synced/Bar"), "bar-profile").is_none());
}

#[test]
fn the_waiting_pill_is_one_line_with_no_numbers() {
    let rt = open("Overlay/Zwift/Waiting for Zwift");
    assert!(drawn(&rt, "Waiting for Zwift"));
    assert!(rect(&rt, "pill-power").is_none());
    assert!(rect(&rt, "pill-heart").is_none());
}

// why: sensors are already talking in this story, and the pill still says only that Zwift was found until the beat is over.
#[test]
fn the_connected_pill_is_one_line_with_no_numbers() {
    let rt = open("Overlay/Zwift/Zwift connected");
    assert!(drawn(&rt, spur::app::ride::CONNECTED));
    assert!(rect(&rt, "pill-power").is_none());
    assert!(rect(&rt, "pill-heart").is_none());
    assert!(rect(&rt, "bar").is_none());
}

#[test]
fn the_nudge_names_the_target_it_points_to() {
    let rt = open("Overlay/Change/5 Nudge up");
    assert!(rect(&rt, "pill-nudge").is_some());
    assert!(drawn(&rt, "to 245 W"));
    assert!(rect(&open("Overlay/Change/4 Bar folds away"), "pill-nudge").is_none());
}

// why: a number turning into a dash must not move anything beside it.
#[test]
fn a_dash_takes_the_same_room_as_the_number_it_replaces() {
    let fresh = open("Overlay/Missing/Heart rate gone");
    let missing = open("Overlay/Missing/No power");
    let power = width(&fresh, "pill-power");
    assert!(power.is_some());
    assert_eq!(power, width(&missing, "pill-power"));
    assert_eq!(width(&fresh, "pill"), width(&missing, "pill"));
    let heart_held = open("Overlay/Missing/Heart rate held");
    let heart_missing = open("Overlay/Missing/Heart rate gone");
    assert_eq!(
        width(&heart_held, "pill-heart"),
        width(&heart_missing, "pill-heart")
    );
}

// why: the countdown's chip is as wide as the widest time of its shape, so a ticking clock or the chip turning white never nudges the readings sideways.
#[test]
fn the_countdown_keeps_one_width_whatever_it_reads() {
    let widths: Vec<Option<f32>> = [
        "Overlay/Quiet/Threshold",
        "Overlay/Blocks/Short block, last three seconds",
        "Overlay/Change/4 Bar folds away",
        "Overlay/Change/1 Recovering",
    ]
    .into_iter()
    .map(|name| width(&open(name), "pill-lead"))
    .collect();
    assert!(widths.first().is_some_and(Option::is_some));
    assert!(
        widths.windows(2).all(|pair| pair.first() == pair.last()),
        "{widths:?}"
    );
}

#[test]
fn the_panel_leaves_room_for_the_open_bar() {
    let (width, height) = OVERLAY_PANEL;
    assert!(width >= 1_140.0 && height >= 90.0);
    let rt = open("Overlay/Quiet/Threshold");
    assert!(rect(&rt, "pill").is_some_and(|[_, _, w, h]| w < width && h < height));
}
