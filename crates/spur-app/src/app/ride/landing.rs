use super::carry::Carry;
use super::overlay::Overlay;
use super::panel::{Column, Row, Screen, Spot, placement};
use super::{Handle, Link};
use crate::app::State;
use crate::tokens;
use rune::{
    App, AppHandle, Cx, El, OverlayHandle, OverlayInput, OverlayOptions, OverlaySpec, col, el,
};
use std::time::Duration;

pub const LANDING_NAME: &str = "Musette landing";

// why: where a held pill would land, drawn as its own outline. Each row of spots has a strip of its own that never moves, under the pill's strip and deaf to the pointer, so the outline is in place the frame the pill nears it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    row: Row,
    mark: Option<(Spot, (f32, f32))>,
}

impl Landing {
    pub fn new(row: Row) -> Landing {
        Landing { row, mark: None }
    }

    pub fn marked(row: Row, spot: Spot, glass: (f32, f32)) -> Landing {
        Landing {
            row,
            mark: Some((spot, glass)),
        }
    }

    fn mark(&mut self, mark: Option<(Spot, (f32, f32))>) -> bool {
        let changed = self.mark != mark;
        self.mark = mark;
        changed
    }
}

fn outline(spot: Spot, glass: (f32, f32)) -> El {
    let (width, height) = glass;
    let radius = (height / tokens::BOTH_SIDES).min(tokens::BAR_RADIUS);
    let ink = tokens::pill_ink();
    el().key(match spot.column() {
        Column::Left => "landing-left",
        Column::Centre => "landing-centre",
        Column::Right => "landing-right",
    })
    .w(width)
    .h(height)
    .radius(radius)
    .fill(ink.landing)
    .border(tokens::LANDING_BORDER, ink.landing_edge)
    .a11y_hidden()
}

pub fn view(landing: &Landing, _: &mut Cx<Landing>) -> El {
    let strip = col()
        .w_full()
        .h_full()
        .px(tokens::PILL_INSET)
        .py(tokens::PILL_TOP);
    let strip = match landing.row {
        Row::Top => strip.justify_start(),
        Row::Bottom => strip.justify_end(),
    };
    let Some((spot, glass)) = landing.mark.filter(|(spot, _)| spot.row() == landing.row) else {
        return strip;
    };
    let strip = match spot.column() {
        Column::Left => strip.items_start(),
        Column::Centre => strip.items_center(),
        Column::Right => strip.items_end(),
    };
    strip.child(outline(spot, glass))
}

pub fn spec() -> OverlaySpec<Landing> {
    OverlaySpec::new(LANDING_NAME, tokens::OVERLAY_PANEL, view)
}

fn spot_of(row: Row) -> Spot {
    match row {
        Row::Top => Spot::TopCentre,
        Row::Bottom => Spot::BottomLeft,
    }
}

// why: what a drag reaches outside the overlay's own state: the panel it moves, the two strips that show where it would land, and the window whose state saves the spot it was dropped on. Stories, tests and the bench have none, and there a drag moves the pill inside its stage only.
#[derive(Clone)]
pub struct Mover {
    pub panel: Handle,
    pub window: AppHandle<State>,
    landings: [(Row, OverlayHandle<Landing>); 2],
}

impl Mover {
    // why: the landing strips go up hidden, before the pill's own panel, and show only while the pill is held.
    pub fn install<S: 'static>(
        app: &mut App<S>,
        screen: Screen,
        panel: Handle,
        window: AppHandle<State>,
    ) -> Mover {
        let mut strip = |row: Row| {
            let options = OverlayOptions {
                placement: Some(placement(spot_of(row), screen)),
                input: OverlayInput::None,
                ..OverlayOptions::default()
            };
            (row, app.overlay(spec().options(options), Landing::new(row)))
        };
        Mover {
            landings: [strip(Row::Top), strip(Row::Bottom)],
            panel,
            window,
        }
    }

    pub fn on_screen(&self, screen: Screen) {
        for (row, landing) in &self.landings {
            landing.set_placement(Some(placement(spot_of(*row), screen)));
        }
    }

    pub fn mark(&self, carry: Option<&Carry>) {
        let mark = carry.map(|carry| (carry.landing(), carry.glass()));
        for (_, landing) in &self.landings {
            landing.update_if(move |landing: &mut Landing, _| landing.mark(mark));
        }
    }

    pub fn shown(&self, shown: bool) {
        let fade = Duration::from_secs_f32(tokens::LANDING_FADE.duration);
        for (_, landing) in &self.landings {
            if shown {
                landing.fade_in(fade);
            } else {
                landing.fade_out(fade);
            }
        }
    }
}

// why: a launch that put the panel up makes the pill movable: the overlay gets the handles a drag needs.
pub fn attach<S: 'static>(app: &mut App<S>, link: &Link) {
    let screen = super::sources::screen();
    let mover = Mover::install(app, screen, link.overlay.clone(), link.window.clone());
    link.overlay
        .update_if(move |s: &mut Overlay, _| s.attach_mover(mover));
}
