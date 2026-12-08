use super::pill::{drawn, face, open, rect};
use crate::support::State;
use rune::Runtime;
use spur::app::ride::{CellInk, Fixture, STORIES, Sheet, board_config, fixture_with};
use spur::tokens::{BAR_HEIGHT, OVERLAY_PANEL, PILL_HEIGHT};
use spur_core::ride::{BarRequest, Event};

fn story(name: &str) -> Option<&'static Fixture> {
    let found = STORIES.iter().find(|story| story.name == name);
    assert!(found.is_some(), "no story {name}");
    found
}

fn sheet_of(name: &str) -> Option<Sheet> {
    story(name).and_then(|at| face(at).bar)
}

fn height(name: &str, key: &str) -> Option<f32> {
    rect(&open(name), key).map(|[_, _, _, height]| height)
}

#[test]
fn the_pill_grows_into_the_bar_and_back_inside_the_same_panel() {
    assert_eq!(
        height("Overlay/Change/1 Recovering", "pill"),
        Some(PILL_HEIGHT)
    );
    assert_eq!(
        height("Overlay/Change/2 Bar opens", "pill"),
        Some(BAR_HEIGHT)
    );
    assert_eq!(
        height("Overlay/Change/4 Bar folds away", "pill"),
        Some(PILL_HEIGHT)
    );
    let (width, panel) = OVERLAY_PANEL;
    let pill = rect(&open("Overlay/Change/1 Recovering"), "pill");
    let bar = rect(&open("Overlay/Change/3 Next block starts"), "pill");
    assert!(bar.is_some_and(|[_, _, w, h]| w <= width && h <= panel));
    // why: at the default spot, top centre, the pill stays centred, so it grows evenly both ways; at top left its left edge holds and it grows right.
    let centre = |rect: Option<[f32; 4]>| rect.map(|[x, _, w, _]| x + w / 2.0);
    assert_eq!(centre(pill), centre(bar));
}

#[test]
fn the_rider_opens_and_shuts_the_bar_with_the_hotkey() {
    let overlay = story("Overlay/Change/1 Recovering")
        .map(|at| fixture_with(at.script, at.second, board_config()));
    assert!(overlay.is_some());
    let Some(mut overlay) = overlay else {
        return;
    };
    let now = overlay.taken_ms();
    assert!(!overlay.snapshot().bar.is_open());
    overlay.apply(Event::Bar {
        request: BarRequest::Open,
        at_ms: now,
    });
    overlay.settle(now);
    assert!(overlay.snapshot().bar.is_open());
    overlay.apply(Event::Bar {
        request: BarRequest::Close,
        at_ms: now,
    });
    overlay.settle(now);
    assert!(!overlay.snapshot().bar.is_open());
}

#[test]
fn the_open_bar_says_what_comes_next_and_inverts_its_last_seconds() {
    let name = "Overlay/Change/2 Bar opens";
    let sheet = sheet_of(name);
    let sheet = sheet.as_ref();
    assert!(sheet.is_some_and(|sheet| sheet.caption.next.is_some()));
    assert!(sheet.is_some_and(|sheet| sheet.caption.detail == "4:00 at 245 W"));
    assert!(story(name).is_some_and(|at| face(at).inverted));
    let rt = open(name);
    // why: the chip that turns white is as wide as the plain countdown of the next block, so turning it off moves nothing.
    let chip = |rt: &Runtime<State>| rect(rt, "bar-chip").map(|[_, _, width, _]| width);
    assert!(chip(&rt).is_some());
    assert_eq!(chip(&rt), chip(&open("Overlay/Change/3 Next block starts")));
    for key in [
        "bar-caption",
        "bar-power",
        "bar-heart",
        "bar-cadence",
        "bar-profile",
        "bar-tail",
    ] {
        assert!(rect(&rt, key).is_some(), "the bar draws {key}");
    }
}

#[test]
fn the_bar_tags_heart_rate_with_its_zone_and_places_the_set() {
    let sheet = sheet_of("Overlay/Change/3 Next block starts");
    let sheet = sheet.as_ref();
    assert!(sheet.is_some_and(|sheet| sheet.caption.detail == "4 of 5"));
    assert!(sheet.is_some_and(|sheet| sheet.heart.after == "Z3"));
    assert!(sheet.is_some_and(|sheet| sheet.power.after == "/ 245 W"));
    assert!(sheet.is_some_and(|sheet| {
        sheet
            .tail
            .cells
            .iter()
            .filter(|cell| cell.ink == CellInk::Now)
            .count()
            == 1
    }));
}

#[test]
fn a_ramp_reads_from_and_to_in_the_bar() {
    let sheet = sheet_of("Overlay/Blocks/Ramp in the bar");
    assert!(sheet.is_some_and(|sheet| sheet.caption.detail == "150 to 260 W"));
}

#[test]
fn the_finish_bar_hands_over_once_colours_the_blocks_ridden_and_says_average_once() {
    let finish = sheet_of("Overlay/Finish/2 Tally");
    assert!(finish.as_ref().is_some_and(|sheet| sheet.finish));
    assert!(finish.as_ref().is_some_and(|sheet| {
        sheet
            .tail
            .cells
            .iter()
            .all(|cell| matches!(cell.ink, CellInk::Effort(_)))
    }));
    assert!(finish.as_ref().is_some_and(|sheet| {
        sheet.power.after == "avg W"
            && sheet.heart.after.is_empty()
            && sheet.cadence.after.is_empty()
    }));
    let rt = open("Overlay/Finish/2 Tally");
    assert!(rect(&rt, "done-tick").is_some());
    assert!(rect(&rt, "Done").is_some());
    assert!(drawn(&open("Overlay/Finish/4 Done"), "Done"));
    assert!(rect(&open("Overlay/Finish/4 Done"), "bar").is_none());
}

#[test]
fn free_ride_counts_up_and_leaves_distance_out() {
    let sheet = sheet_of("Overlay/Free ride/Bar");
    let sheet = sheet.as_ref();
    assert!(sheet.is_some_and(|sheet| sheet.tail.cells.is_empty()));
    assert!(sheet.is_some_and(|sheet| {
        sheet
            .tail
            .line
            .iter()
            .all(|words| !words.text.contains("km"))
    }));
}
