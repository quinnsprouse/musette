use super::pill::{open, rect};
use crate::support::settle;
use rune::OverlayPlacement;
use spur::app::ride::{SPOTS, STAGE, Screen, Spot, bounded, nearest, placement};
use spur::tokens::{EDGE_GIVE, OVERLAY_PANEL, PILL_INSET, PILL_TOP};

const DESK: Screen = Screen {
    width: 1_440.0,
    height: 900.0,
    menu_bar: 30.0,
};
const PILL: (f32, f32) = (276.0, 40.0);

#[test]
fn every_spot_rests_the_pill_inside_the_screen_under_the_menu_bar() {
    let free = DESK.free(PILL);
    assert_eq!(free.rest(Spot::TopLeft), (PILL_INSET, 30.0 + PILL_TOP));
    assert_eq!(free.rest(Spot::TopCentre), (582.0, 30.0 + PILL_TOP));
    assert_eq!(
        free.rest(Spot::BottomRight),
        (1_440.0 - PILL_INSET - 276.0, 900.0 - PILL_TOP - 40.0)
    );
    for spot in SPOTS {
        let (x, y) = free.rest(spot);
        assert!(x >= 0.0 && x + PILL.0 <= DESK.width, "{spot:?}");
        assert!(y >= DESK.menu_bar && y + PILL.1 <= DESK.height, "{spot:?}");
    }
}

#[test]
fn the_strip_is_as_wide_as_the_screen_and_moves_only_for_a_change_of_row() {
    let strip = |spot| match placement(spot, DESK) {
        OverlayPlacement::Rect {
            x,
            y,
            width,
            height,
        } => Some((x, y, width, height)),
        OverlayPlacement::Edge { .. }
        | OverlayPlacement::FullScreen
        | OverlayPlacement::AtPointer { .. } => None,
    };
    let top = Some((0.0, 30.0, 1_440.0, OVERLAY_PANEL.1));
    let bottom = Some((0.0, 900.0 - OVERLAY_PANEL.1, 1_440.0, OVERLAY_PANEL.1));
    assert_eq!(strip(Spot::TopLeft), top);
    assert_eq!(strip(Spot::TopCentre), top);
    assert_eq!(strip(Spot::TopRight), top);
    assert_eq!(strip(Spot::BottomLeft), bottom);
    assert_eq!(strip(Spot::BottomRight), bottom);
}

#[test]
fn a_drop_lands_on_the_nearest_spot() {
    let free = DESK.free(PILL);
    for spot in SPOTS {
        assert_eq!(nearest(free.rest(spot), free), spot);
    }
    assert_eq!(nearest((500.0, 60.0), free), Spot::TopCentre);
    assert_eq!(nearest((200.0, 300.0), free), Spot::TopLeft);
    assert_eq!(nearest((200.0, 600.0), free), Spot::BottomLeft);
    assert_eq!(nearest((1_300.0, 880.0), free), Spot::BottomRight);
}

#[test]
fn past_an_edge_the_pill_gives_a_little_and_no_more() {
    assert_eq!(bounded(400.0, 12.0, 900.0), 400.0);
    let just = bounded(2.0, 12.0, 900.0);
    let far = bounded(-5_000.0, 12.0, 900.0);
    assert!(just < 12.0 && far < just);
    assert!(far >= 12.0 - EDGE_GIVE);
    assert!(bounded(9_000.0, 12.0, 900.0) <= 900.0 + EDGE_GIVE);
    assert_eq!(bounded(40.0, 12.0, 12.0), 12.0);
}

fn left(rt: &rune::Runtime<crate::support::State>) -> f32 {
    rect(rt, "pill").map_or(f32::NAN, |[x, _, _, _]| x)
}

#[test]
fn a_drag_carries_the_pill_and_a_drop_snaps_it_to_the_nearest_corner() {
    let mut rt = open("Overlay/Quiet/Threshold");
    let Some([x, y, width, height]) = rect(&rt, "pill") else {
        panic!("the story draws no pill");
    };
    let rest = STAGE.free((width, height));
    let (grab_x, grab_y) = (x + width / 2.0, y + height / 2.0);
    rt.pointer_down(grab_x, grab_y);
    rt.pointer_move(grab_x + 120.0, grab_y);
    rt.frame(0.02);
    assert!(
        (left(&rt) - (x + 120.0)).abs() < 1.0,
        "it follows the pointer"
    );
    rt.pointer_move(grab_x + 400.0, grab_y);
    rt.pointer_up(grab_x + 400.0, grab_y);
    settle(&mut rt);
    let landed = x + (rest.rest(Spot::TopRight).0 - rest.rest(Spot::TopCentre).0);
    assert!((left(&rt) - landed).abs() < 1.0, "{} {landed}", left(&rt));
}

#[test]
fn a_press_that_does_not_move_leaves_the_pill_where_it_was() {
    let mut rt = open("Overlay/Quiet/Threshold");
    let before = rect(&rt, "pill");
    let Some([x, y, width, height]) = before else {
        panic!("the story draws no pill");
    };
    rt.pointer_down(x + width / 2.0, y + height / 2.0);
    rt.pointer_up(x + width / 2.0, y + height / 2.0);
    settle(&mut rt);
    assert_eq!(rect(&rt, "pill"), before);
}
