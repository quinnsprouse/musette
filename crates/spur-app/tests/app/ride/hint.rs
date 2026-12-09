use super::pill::{open, rect};
use crate::support::{State, settle};
use rune::{Runtime, Tx};
use spur::app::ride::{
    CLICK_TO_CLOSE, CLICK_TO_OPEN, Overlay, REPLAY_EPOCH_MS, STORIES, fixture_with,
};
use spur::tokens::HINT_DWELL;
use spur_core::ride::Config;

const FRAME: f64 = 0.02;

// why: the story list names the hint stories by the same words, so the line is found by its key on the stage, not by its text anywhere in the window.
fn says(rt: &Runtime<State>, words: &str) -> bool {
    rect(rt, words).is_some()
}

fn middle(rt: &Runtime<State>) -> (f32, f32) {
    let [x, y, width, height] = rect(rt, "pill").unwrap_or_default();
    assert!(width > 0.0, "the story draws no pill");
    (x + width / 2.0, y + height / 2.0)
}

// why: the pointer held still on the pill for longer than the dwell, then the line's entrance left to finish.
fn rest(rt: &mut Runtime<State>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    let mut waited = 0.0;
    while waited < HINT_DWELL.as_secs_f64() * 2.0 {
        rt.frame(FRAME);
        waited += FRAME;
    }
    settle(rt);
}

fn riding() -> Overlay {
    let story = STORIES
        .iter()
        .find(|story| story.name == "Overlay/Quiet/Threshold");
    assert!(story.is_some(), "the quiet threshold story");
    story.map_or_else(
        || Overlay::new(Config::default(), REPLAY_EPOCH_MS),
        |story| fixture_with(story.script, story.second, Config::default()),
    )
}

#[test]
fn resting_on_the_pill_says_what_a_click_does_and_the_keys_that_do_the_same() {
    let mut overlay = riding();
    assert_eq!(overlay.hint(), None, "nothing until the pointer rests");
    overlay.rested(true, &mut Tx::default());
    let line = overlay.hint();
    assert_eq!(line.as_ref().map(|line| line.words), Some(CLICK_TO_OPEN));
    assert_eq!(
        line.map(|line| line.keys),
        Some(vec!["\u{2303}".into(), "\u{2325}".into(), "B".into()])
    );
}

#[test]
fn the_line_is_drawn_once_the_pointer_has_rested_and_not_before() {
    let mut rt = open("Overlay/Quiet/Threshold");
    let at = middle(&rt);
    rt.pointer_move(at.0, at.1);
    rt.frame(FRAME);
    assert!(
        !says(&rt, CLICK_TO_OPEN),
        "a pointer passing over says nothing"
    );
    rest(&mut rt, at);
    assert!(says(&rt, CLICK_TO_OPEN));
    assert!(rect(&rt, "pill-hint").is_some());
}

#[test]
fn a_click_takes_the_line_down_and_it_stays_down_until_the_pointer_has_left() {
    let mut rt = open("Overlay/Quiet/Threshold");
    let at = middle(&rt);
    rest(&mut rt, at);
    rt.pointer_down(at.0, at.1);
    rt.pointer_up(at.0, at.1);
    settle(&mut rt);
    assert!(rect(&rt, "bar").is_some(), "the click opened the bar");
    rest(&mut rt, at);
    assert!(
        !says(&rt, CLICK_TO_OPEN) && !says(&rt, CLICK_TO_CLOSE),
        "it never answers a click by saying how to click"
    );
    rt.pointer_move(at.0, at.1 + 400.0);
    settle(&mut rt);
    rest(&mut rt, at);
    assert!(
        says(&rt, CLICK_TO_CLOSE),
        "back on the open bar it says close"
    );
}

#[test]
fn no_line_where_a_click_does_nothing() {
    for story in [
        "Overlay/Zwift/Waiting for Zwift",
        "Overlay/Zwift/Zwift connected",
    ] {
        let mut rt = open(story);
        let at = middle(&rt);
        rest(&mut rt, at);
        assert!(!says(&rt, CLICK_TO_OPEN), "{story}");
        assert!(rect(&rt, "pill-hint").is_none(), "{story}");
    }
}

#[test]
fn no_line_on_a_held_pill_and_none_once_the_pointer_leaves_its_reach() {
    let mut overlay = riding();
    overlay.rest_on();
    assert!(overlay.hint().is_some());
    overlay.hold((276.0, 40.0));
    assert_eq!(overlay.hint(), None, "a carried pill says nothing");
    let mut overlay = riding();
    overlay.rest_on();
    overlay.set_near(false);
    overlay.set_near(true);
    assert_eq!(overlay.hint(), None, "leaving its reach forgets the rest");
}

#[test]
fn the_hint_stories_draw_the_line_they_are_named_for() {
    for (story, words) in [
        ("Overlay/Hint/Click to open", CLICK_TO_OPEN),
        ("Overlay/Hint/Click to close", CLICK_TO_CLOSE),
        ("Overlay/Hint/Over a pill along the bottom", CLICK_TO_OPEN),
    ] {
        let rt = open(story);
        assert!(says(&rt, words), "{story}");
        let (Some([_, pill_top, _, _]), Some([_, hint_top, _, _])) = (
            rect(&rt, "pill").or(rect(&rt, "bar")),
            rect(&rt, "pill-hint"),
        ) else {
            panic!("{story} draws no pill or no line");
        };
        let below = hint_top > pill_top;
        assert_eq!(
            below,
            !story.ends_with("bottom"),
            "{story}: the line sits on the side with room"
        );
    }
}
