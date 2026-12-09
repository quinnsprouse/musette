use rune::OverlayPlacement;
use spur::app::ride::{Overlay, REPLAY_EPOCH_MS, SPOTS, Screen, placement, zone};
use spur::tokens::{BAR_HEIGHT, BAR_WIDTH, POINTER_REACH};
use spur_core::ride::Config;

const DESK: Screen = Screen {
    width: 2_560.0,
    height: 1_440.0,
    menu_bar: 30.0,
};
const PILL: (f32, f32) = (276.0, 40.0);
const BAR: (f32, f32) = (BAR_WIDTH, BAR_HEIGHT);

fn corners(at: (f32, f32), glass: (f32, f32)) -> [(f64, f64); 2] {
    [
        (f64::from(at.0), f64::from(at.1)),
        (f64::from(at.0 + glass.0), f64::from(at.1 + glass.1)),
    ]
}

// why: the pill answers a click only while the pointer is in its zone, so the zone must hold the glass at every size it takes at every spot, or part of it could not be pressed.
#[test]
fn the_zone_holds_the_pill_and_the_open_bar_at_every_spot() {
    for spot in SPOTS {
        let zone = zone(spot, DESK);
        for glass in [PILL, BAR] {
            let rest = DESK.free(glass).rest(spot);
            for (x, y) in corners(rest, glass) {
                assert!(zone.holds(x, y), "{spot:?} {glass:?} at {x},{y}");
            }
        }
    }
}

#[test]
fn the_zone_reaches_past_the_strip_so_the_pill_is_listening_before_the_pointer_arrives() {
    for spot in SPOTS {
        let zone = zone(spot, DESK);
        let strip = match placement(spot, DESK) {
            OverlayPlacement::Rect { y, height, .. } => Some((y, y + height)),
            OverlayPlacement::Edge { .. }
            | OverlayPlacement::FullScreen
            | OverlayPlacement::AtPointer { .. } => None,
        };
        let reach = f64::from(POINTER_REACH);
        let (top, bottom) = strip.unwrap_or_default();
        assert!(zone.top <= f64::from(top) - reach + 0.001, "{spot:?}");
        assert!(zone.bottom >= f64::from(bottom) + reach - 0.001, "{spot:?}");
    }
}

// why: the saving is the screen the zone leaves out: a pointer over the film or at the far side of the strip costs nothing.
#[test]
fn the_zone_leaves_out_the_film_and_the_far_side_of_a_wide_screen() {
    let middle = (f64::from(DESK.width) / 2.0, f64::from(DESK.height) / 2.0);
    for spot in SPOTS {
        assert!(!zone(spot, DESK).holds(middle.0, middle.1), "{spot:?}");
    }
    let left = zone(spur::app::ride::Spot::TopLeft, DESK);
    assert!(!left.holds(f64::from(DESK.width) - 10.0, 60.0));
    let right = zone(spur::app::ride::Spot::TopRight, DESK);
    assert!(!right.holds(10.0, 60.0));
}

#[test]
fn a_pill_listens_when_the_pointer_is_near_or_it_is_held() {
    let mut overlay = Overlay::new(Config::default(), REPLAY_EPOCH_MS);
    assert!(
        overlay.listening(),
        "it listens until told the pointer left"
    );
    overlay.set_near(false);
    assert!(!overlay.listening());
    overlay.set_near(true);
    overlay.hold(PILL);
    overlay.set_near(false);
    assert!(
        overlay.listening(),
        "a held pill is carried out of its zone and must still hear the release"
    );
}
