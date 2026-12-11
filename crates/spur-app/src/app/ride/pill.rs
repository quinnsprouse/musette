mod bar;
mod bits;
mod cells;
mod chart;
mod digits;
mod hint;
mod link;
pub mod moves;
mod notice;
pub mod numerals;
mod quiet;
mod readings;
pub mod rides;
pub mod sheet;
mod slots;
pub mod words;

pub use bar::tail_width;
pub use bits::effort_layers;
pub use cells::{Cell, CellInk};
pub use sheet::{Caption, Reading, Sheet, Tail, Trend, Words};

use super::face::Face;
use super::overlay::{Notice, Overlay};
use super::panel::{Column, Row};
use crate::tokens;
use moves::Moves;
use rune::{Cx, Drag, El, Tx, col, el, row};

// why: the content is laid out in a holder as wide as the panel and pinned to it, so it stays where the glass lives (its leading edge, middle or trailing edge) while the glass's edges spring around it; the holder rides the glass's left edge on the same spring in the opposite direction, so the two cancel. What leaves is held in place there and both are on screen together.
fn holder(content: El, moves: &Moves, glass_left: f32, height: f32) -> El {
    let holder = row()
        .key("pill-holder")
        .absolute(-glass_left, 0.0)
        .w(tokens::OVERLAY_PANEL.0)
        .h(height)
        .items_start()
        .width_leads()
        .child(content);
    match moves.spot.column() {
        Column::Left => holder.justify_start(),
        Column::Centre => holder.justify_center(),
        Column::Right => holder.justify_end(),
    }
}

// why: how the glass stands at this moment: where a held one is drawn, how far off the film it is, and how much a press squeezes it.
struct Stance {
    carried_x: f32,
    lift: tokens::Lift,
    press: f32,
    finish: bool,
}

impl Stance {
    fn of(s: &Overlay, face: &Face) -> Stance {
        let bar = face.bar.as_ref();
        let lift = match (s.carry(), bar) {
            (Some(_), _) => tokens::Lift::Carried,
            (None, Some(_)) => tokens::Lift::Open,
            (None, None) => tokens::Lift::Rest,
        };
        Stance {
            carried_x: s.carried_x(),
            lift,
            press: bar.map_or(tokens::PRESS_PILL, |_| tokens::PRESS_BAR),
            finish: bar.is_some_and(|sheet| sheet.finish),
        }
    }
}

// why: the glass is as wide as what it holds, read from the content's own layout; until that layout exists it keeps the width it had.
fn width<S>(key: &str, cx: &Cx<S>) -> Option<f32> {
    cx.layout_size(key)
        .or_else(|| cx.layout_size("pill"))
        .map(|[width, _]| width)
}

// why: what lies on the glass under its content. The wash is its own layer, fainter at rest, so white text reads and the pill recedes until pointed at; the edge catches the light when it is. Each one's width leads as the glass's does, or its edge trails the glass's while it grows.
fn layers(radius: f32, ink: tokens::PillInk) -> [El; 2] {
    let layer = || {
        el().absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(radius)
            .width_leads()
            .a11y_hidden()
    };
    [
        layer()
            .key(tokens::WASH_KEY)
            .linear_gradient(std::f32::consts::PI, tokens::pill_wash())
            .group_opacity(tokens::GLASS_REST, 1.0),
        layer()
            .border(tokens::BORDER_S, ink.lit_edge)
            .group_opacity(0.0, 1.0),
    ]
}

// why: the glass carries an opaque dark fill that only headless renders draw (on macOS the material replaces it), so white text reads in both. A press squeezes it, a drag carries it, and the finish swells it once.
fn glass(
    face: &Face,
    notice: Option<Notice>,
    stance: &Stance,
    moves: &Moves,
    cx: &Cx<Overlay>,
) -> El {
    let ink = tokens::pill_ink();
    let (content, key, height, radius) = match &face.bar {
        Some(sheet) => (
            bar::bar_row(face, sheet, ink, moves),
            "bar",
            tokens::BAR_HEIGHT,
            tokens::BAR_RADIUS,
        ),
        None => (
            quiet::pill_row(face, notice, ink, moves),
            "pill-face",
            tokens::PILL_HEIGHT,
            tokens::PILL_RADIUS,
        ),
    };
    let width = width(key, cx);
    let glass_left = width.map_or(0.0, |width| {
        (tokens::OVERLAY_PANEL.0 - width) * moves.anchor_x()
    });
    let glass = el().key("pill");
    let glass = match width {
        Some(width) => glass.w(width),
        None => glass,
    };
    let glass = glass
        .h(height)
        .radius(radius)
        .fill(ink.stand_in)
        .system_material(tokens::PILL_MATERIAL)
        .motion(moves.glass())
        .width_leads()
        .clip_rounded(radius)
        .hover_group()
        .hover_motion_within(tokens::HOVER_ENTER, tokens::hover_leave())
        .hit()
        .on_hover_change(|s: &mut Overlay, over: bool, tx: &mut Tx| s.rested(over, tx))
        .hover_delays(tokens::HINT_DWELL, std::time::Duration::ZERO)
        .on_drag(|s: &mut Overlay, drag: &mut Drag, tx: &mut Tx| s.carried(drag, tx))
        .press_scale(stance.press)
        .offset(stance.carried_x, 0.0)
        .offset_motion(tokens::SETTLE)
        .transition(moves.hide(height))
        .children(layers(radius, ink))
        .child(holder(content, moves, glass_left, height));
    let glass = match moves.done_bump(stance.finish) {
        Some(bump) => glass
            .origin(moves.anchor_x(), moves.anchor_y())
            .looping(bump),
        None => glass,
    };
    tokens::pill_shadow(stance.lift)
        .into_iter()
        .fold(glass, El::box_shadow)
}

pub fn view(s: &Overlay, cx: &mut Cx<Overlay>) -> El {
    let face = Face::with_plan(s.snapshot(), s.ride().plan());
    let moves = Moves {
        spot: s.spot(),
        morph: s.morph(),
        tuning: s.tuning(),
        clock: s.clock(),
        reduced: cx.system_reduced_motion(),
    };
    let panel = col()
        .w_full()
        .h_full()
        .px(tokens::PILL_INSET)
        .py(tokens::PILL_TOP)
        .time_scale(moves.tuning.slow.factor());
    let panel = match s.spot().column() {
        Column::Centre => panel.items_center(),
        Column::Left => panel.items_start(),
        Column::Right => panel.items_end(),
    };
    let panel = match s.spot().row() {
        Row::Top => panel.justify_start(),
        Row::Bottom => panel.justify_end(),
    };
    // why: nothing is drawn while the panel's own window is down, so the glass arrives on a window that is up.
    if face.hidden || !s.drawn() {
        return panel;
    }
    let glass = glass(&face, s.notice(), &Stance::of(s, &face), &moves, cx);
    let hint = s.hint().map(|hint| hint::line(&hint, &moves));
    // why: the line sits on the side of the glass the film is on: under a pill along the top of the screen, over one along the bottom.
    match s.spot().row() {
        Row::Top => panel.gap(tokens::HINT_GAP).child(glass).children(hint),
        Row::Bottom => panel.gap(tokens::HINT_GAP).children(hint).child(glass),
    }
}
