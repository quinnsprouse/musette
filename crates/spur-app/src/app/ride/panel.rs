use super::overlay::{Overlay, poll};
use super::pill;
use crate::{log, tokens};
use rune::{
    ConfiguredOverlay, OverlayCreated, OverlayInput, OverlayLevel, OverlayOptions,
    OverlayPlacement, OverlaySpec,
};

pub const PANEL_NAME: &str = "Musette";

// why: where the pill rests: the top centre or any corner of the screen. Settings and the menu choose it, a drag drops the pill on the nearest one, and the default is the top centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    TopLeft,
    TopCentre,
    TopRight,
    BottomLeft,
    BottomRight,
}

pub const DEFAULT_SPOT: Spot = Spot::TopCentre;

pub const SPOTS: [Spot; 5] = [
    Spot::TopLeft,
    Spot::TopCentre,
    Spot::TopRight,
    Spot::BottomLeft,
    Spot::BottomRight,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Left,
    Centre,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Top,
    Bottom,
}

impl Spot {
    pub fn column(self) -> Column {
        match self {
            Spot::TopLeft | Spot::BottomLeft => Column::Left,
            Spot::TopCentre => Column::Centre,
            Spot::TopRight | Spot::BottomRight => Column::Right,
        }
    }

    pub fn row(self) -> Row {
        match self {
            Spot::TopLeft | Spot::TopCentre | Spot::TopRight => Row::Top,
            Spot::BottomLeft | Spot::BottomRight => Row::Bottom,
        }
    }
}

// why: the first screen in points, as Rune places against it, and the height of its menu bar, which is nothing on a full-screen Space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub width: f32,
    pub height: f32,
    pub menu_bar: f32,
}

// why: what tests, stories and the bench stand the pill in: a screen exactly as large as the stories' panel.
pub const STAGE: Screen = Screen {
    width: tokens::OVERLAY_PANEL.0,
    height: tokens::OVERLAY_PANEL.1,
    menu_bar: 0.0,
};

impl Screen {
    // why: the panel is a strip as wide as the screen, against its top edge under the menu bar or against its bottom edge, so the pill moves sideways inside it and only a change of row moves the window.
    pub fn panel_y(self, row: Row) -> f32 {
        match row {
            Row::Top => self.menu_bar,
            Row::Bottom => self.height - tokens::OVERLAY_PANEL.1,
        }
    }

    // why: where the glass may rest, as its top-left corner on the screen: the pill's inset from each side, its gap under the menu bar and the same gap above the bottom edge.
    pub fn free(self, glass: (f32, f32)) -> Free {
        let (width, height) = glass;
        let left = tokens::PILL_INSET;
        let top = self.menu_bar + tokens::PILL_TOP;
        Free {
            left,
            top,
            right: (self.width - tokens::PILL_INSET - width).max(left),
            bottom: (self.height - tokens::PILL_TOP - height).max(top),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Free {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Free {
    pub fn reach(self) -> (f32, f32) {
        (self.right - self.left, self.bottom - self.top)
    }

    pub fn rest(self, spot: Spot) -> (f32, f32) {
        let x = match spot.column() {
            Column::Left => self.left,
            Column::Centre => f32::midpoint(self.left, self.right),
            Column::Right => self.right,
        };
        let y = match spot.row() {
            Row::Top => self.top,
            Row::Bottom => self.bottom,
        };
        (x, y)
    }
}

pub fn strip(screen: Screen, y: f32) -> OverlayPlacement {
    OverlayPlacement::Rect {
        x: 0.0,
        y,
        width: screen.width,
        height: tokens::OVERLAY_PANEL.1,
    }
}

// why: Rune places an overlay against the whole screen, above the menu bar, so the strip starts under it; an explicit placement overrides `set_align`, so only placements are ever set.
pub fn placement(spot: Spot, screen: Screen) -> OverlayPlacement {
    strip(screen, screen.panel_y(spot.row()))
}

pub fn spec() -> OverlaySpec<Overlay> {
    sized(tokens::OVERLAY_PANEL)
}

// why: the pill holds its content against the glass, not the panel, so a story may stand it in a narrower panel that fits the Playground's stage.
pub fn sized(size: (f32, f32)) -> OverlaySpec<Overlay> {
    OverlaySpec::new(PANEL_NAME, size, pill::view)
}

fn pin(created: OverlayCreated) {
    if let Some(number) = created.window_number {
        spur_platform::glass::adopt(number);
    }
    let pinned = created.window_number.map(spur_platform::panel::pin_dark);
    if let Some(Err(error)) = pinned {
        log::event(
            "overlay",
            format_args!("could not pin the panel dark: {error:?}"),
        );
    }
}

// why: one strip whose clicks pass through to the film everywhere but the pill (`El::hit` in the view), a level above the strips that show where a held pill would land.
pub fn configured(spot: Spot, screen: Screen) -> ConfiguredOverlay<Overlay> {
    let options = OverlayOptions {
        placement: Some(placement(spot, screen)),
        input: OverlayInput::Regions,
        level: OverlayLevel::AboveStatus,
        ..OverlayOptions::default()
    };
    spec().options(options).poll(poll).on_created(pin)
}
