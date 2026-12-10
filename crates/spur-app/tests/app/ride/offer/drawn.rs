use crate::ride::pill::{drawn, open, rect};
use crate::support::{State, act, settle};
use rune::Runtime;
use spur::app::ride::{OFFERED, STORY_VERSION, UPDATING};
use spur_core::Version;

const NO_WORKOUT: &str = "Overlay/Update/No workout";
const DONE: &str = "Overlay/Update/Done";
const ASIDE: &str = "Overlay/Motion/Update steps aside for a workout";
const FRAME: f64 = 0.02;

fn ready(version: Version) -> String {
    format!("{} {version} is ready", spur::TITLE)
}

fn middle(rt: &Runtime<State>, key: &str) -> (f32, f32) {
    let found = rect(rt, key);
    assert!(found.is_some(), "the story draws nothing keyed {key}");
    let [x, y, width, height] = found.unwrap_or_default();
    (x + width / 2.0, y + height / 2.0)
}

fn click(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = middle(rt, key);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

// why: a motion story's steps fall on the stage's clock, so the frames are run for as long as the story takes and then left to come to rest.
fn played(story: &str, seconds: f64) -> Runtime<State> {
    let mut rt = open(story);
    let mut run = 0.0;
    while run < seconds {
        rt.frame(FRAME);
        run += FRAME;
    }
    settle(&mut rt);
    rt
}

#[test]
fn the_updating_story_draws_one_line_and_nothing_to_press() {
    let rt = open(UPDATING.name);
    assert!(drawn(&rt, &format!("Updating to {STORY_VERSION}…")));
    assert!(!drawn(&rt, &ready(STORY_VERSION)));
    let (Some([left, _, width, _]), Some([x, _, w, _])) =
        (rect(&rt, "pill"), rect(&rt, "pill-notice"))
    else {
        panic!("the story draws no pill or no notice");
    };
    assert!(x >= left && x + w <= left + width, "the line is clipped");
    for key in ["pill-update", "pill-later"] {
        assert!(rect(&rt, key).is_none(), "{key} is still drawn");
    }
}

#[test]
fn every_update_story_draws_the_version_and_both_actions_inside_the_pill() {
    for story in OFFERED {
        let rt = open(story.name);
        assert!(drawn(&rt, &ready(STORY_VERSION)), "{}", story.name);
        let (Some([left, top, width, height]), Some(notice)) =
            (rect(&rt, "pill"), rect(&rt, "pill-notice"))
        else {
            panic!("{} draws no pill or no notice", story.name);
        };
        let inside = |[x, y, w, h]: [f32; 4]| {
            x >= left && y >= top && x + w <= left + width && y + h <= top + height
        };
        assert!(inside(notice), "{}: the notice is clipped", story.name);
        for key in ["pill-update", "pill-later"] {
            assert!(
                rect(&rt, key).is_some_and(inside),
                "{}: {key} is missing or clipped",
                story.name
            );
        }
        let (update, later) = (rect(&rt, "pill-update"), rect(&rt, "pill-later"));
        let apart = update
            .zip(later)
            .is_some_and(|([ux, _, uw, _], [lx, ..])| ux + uw < lx);
        assert!(apart, "{}: the two actions overlap", story.name);
    }
}

#[test]
fn the_two_actions_are_buttons_named_as_they_are_drawn() {
    let rt = open(NO_WORKOUT);
    for (key, name) in [("pill-update", "Update"), ("pill-later", "Later")] {
        let element = rt.playground_element(key);
        assert!(element.is_some(), "{key}");
        let (role, label) = element.map_or(("", None), |element| (element.role, element.label));
        assert_eq!(role, "button", "{key}");
        assert_eq!(label.as_deref(), Some(name), "{key}");
    }
}

#[test]
fn later_puts_the_notice_away_and_opens_nothing() {
    let mut rt = open(NO_WORKOUT);
    let wide = rect(&rt, "pill").map(|[_, _, width, _]| width);
    click(&mut rt, "pill-later");
    assert!(rect(&rt, "pill-notice").is_none(), "the notice has gone");
    assert!(
        rect(&rt, "bar").is_none(),
        "the press never reached the pill"
    );
    let narrow = rect(&rt, "pill").map(|[_, _, width, _]| width);
    assert!(
        narrow.zip(wide).is_some_and(|(narrow, wide)| narrow < wide),
        "the glass shrinks back: {narrow:?} from {wide:?}"
    );
}

#[test]
fn update_puts_the_notice_away_and_opens_nothing() {
    let mut rt = open(NO_WORKOUT);
    click(&mut rt, "pill-update");
    assert!(rect(&rt, "pill-notice").is_none(), "the notice has gone");
    assert!(
        rect(&rt, "bar").is_none(),
        "the press never reached the pill"
    );
}

#[test]
fn assistive_technology_can_press_either_action() {
    for key in ["pill-update", "pill-later"] {
        let mut rt = open(NO_WORKOUT);
        act(&mut rt, key);
        assert!(rect(&rt, "pill-notice").is_none(), "{key}");
        assert!(rect(&rt, "bar").is_none(), "{key}");
    }
}

#[test]
fn a_click_anywhere_else_on_the_pill_still_opens_the_bar() {
    for key in ["done-tick", "pill-notice-words"] {
        let mut rt = open(DONE);
        click(&mut rt, key);
        assert!(rect(&rt, "bar").is_some(), "{key}: the pill's own click");
        assert!(
            rect(&rt, "pill-notice").is_none(),
            "{key}: the bar has no room for the notice"
        );
        click(&mut rt, "bar");
        assert!(rect(&rt, "bar").is_none(), "{key}: a second click shuts it");
        assert!(
            rect(&rt, "pill-notice").is_some(),
            "{key}: shut again, it still offers"
        );
    }
}

#[test]
fn the_notice_is_drawn_until_the_workout_starts_and_not_after() {
    let before = played(ASIDE, 0.5);
    assert!(rect(&before, "pill-notice").is_some(), "offered at once");
    let riding = played(ASIDE, 3.0);
    assert!(rect(&riding, "pill-notice").is_none(), "the workout began");
    assert!(rect(&riding, "pill").is_some());
}
