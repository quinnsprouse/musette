use super::panel::{Column, Screen, Spot};
use crate::tokens;
use spur_platform::pointer::Zone;

// why: the part of the screen a pointer must be in to touch the pill: the widest the bar grows from the spot's side of its strip, and a margin round it. Rune asks where the pointer is 120 times a second for as long as an overlay listens for it, so the overlay listens only while the pointer is in here.
pub fn zone(spot: Spot, screen: Screen) -> Zone {
    let reach = tokens::POINTER_REACH;
    let bar = tokens::PILL_INSET + tokens::BAR_WIDTH + reach;
    let (left, right) = match spot.column() {
        Column::Left => (0.0, bar.min(screen.width)),
        Column::Right => ((screen.width - bar).max(0.0), screen.width),
        Column::Centre => {
            let half = tokens::BAR_WIDTH / tokens::BOTH_SIDES + reach;
            let middle = screen.width / tokens::BOTH_SIDES;
            ((middle - half).max(0.0), (middle + half).min(screen.width))
        }
    };
    let top = screen.panel_y(spot.row());
    Zone {
        left: f64::from(left),
        top: f64::from(top - reach),
        right: f64::from(right),
        bottom: f64::from(top + tokens::OVERLAY_PANEL.1 + reach),
    }
}
