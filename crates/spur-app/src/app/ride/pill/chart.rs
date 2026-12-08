use super::bits::effort_colour;
use super::cells::{Cell, CellInk};
use super::moves::Moves;
use crate::tokens::{self, PillInk};
use crate::ui::GRAPHIC;
use rune::{Color, El, LoopSpec, Path, Shape, el, row};
use spur_core::workout::PROFILE_FULL_HEIGHT;

// why: a bisection this deep pins the scale well under a hundredth of a point.
const FIT_STEPS: u32 = 40;

fn ink_of(cell: &Cell, ink: PillInk) -> Color {
    match cell.ink {
        CellInk::Other | CellInk::Effort(_) => ink.profile,
        CellInk::Now => ink.profile_now,
    }
}

// why: a target in thousandths of the tallest as points, from the lowest that still reads as a block up to the chart's full height.
fn points(permille: u16) -> f32 {
    let full = f32::from(u16::try_from(PROFILE_FULL_HEIGHT).unwrap_or(u16::MAX));
    let share = (f32::from(permille) / full).clamp(0.0, 1.0);
    tokens::PROFILE_MIN + share * (tokens::PROFILE_HEIGHT - tokens::PROFILE_MIN)
}

fn count(cells: &[Cell]) -> f32 {
    f32::from(u16::try_from(cells.len()).unwrap_or(u16::MAX))
}

fn gap(cells: &[Cell]) -> f32 {
    if cells.len() > tokens::PROFILE_GAPPED_MAX {
        0.0
    } else {
        tokens::PROFILE_GAP
    }
}

// why: widths follow each block's length, held between a dot and a few blocks' worth; the scale is the one that fills the chart, or, when every block is at its widest, the chart stops short of its box.
fn widths(cells: &[Cell]) -> Vec<f32> {
    let n = count(cells);
    if cells.is_empty() {
        return Vec::new();
    }
    let room = (tokens::PROFILE_WIDTH - gap(cells) * (n - 1.0)).max(0.0);
    let least = tokens::PROFILE_BAR_MIN.min(room / n);
    let most = tokens::PROFILE_BAR_MAX.max(least);
    let width = |scale: f32, cell: &Cell| (f32::from(cell.seconds) * scale).clamp(least, most);
    let total = |scale: f32| cells.iter().map(|cell| width(scale, cell)).sum::<f32>();
    let shortest = cells
        .iter()
        .map(|cell| f32::from(cell.seconds.max(1)))
        .fold(f32::MAX, f32::min);
    let (mut low, mut high) = (0.0_f32, most / shortest);
    for _ in 0..FIT_STEPS {
        let middle = (low + high) / tokens::BOTH_SIDES;
        if total(middle) > room {
            high = middle;
        } else {
            low = middle;
        }
    }
    cells
        .iter()
        .map(|cell| (width(low, cell) * tokens::RETINA).floor() / tokens::RETINA)
        .collect()
}

// why: a ramp is its sloped outline with the top corners rounded like a steady bar's, drawn in the bar's own points so the rounding is not stretched.
fn ramp(cell: &Cell, width: f32, colour: Color) -> El {
    let floor = tokens::PROFILE_HEIGHT;
    let (left, right) = (floor - points(cell.start), floor - points(cell.end));
    let r = tokens::PROFILE_RADIUS.min(width / tokens::BOTH_SIDES);
    let slope = |x: f32| left + (right - left) * x / width;
    let outline = Path::new()
        .move_to([0.0, floor])
        .line_to([0.0, left + r])
        .quad_to([0.0, left], [r, slope(r)])
        .line_to([width - r, slope(width - r)])
        .quad_to([width, right], [width, right + r])
        .line_to([width, floor])
        .close();
    el().w(width)
        .h(floor)
        .shape(Shape::new().fill_path(&outline, colour))
}

// why: a steady block is a bar with rounded top corners the contrast test can measure.
fn shape(cell: &Cell, width: f32, colour: Color) -> El {
    if cell.start != cell.end {
        return ramp(cell, width, colour);
    }
    let r = tokens::PROFILE_RADIUS.min(width / tokens::BOTH_SIDES);
    el().w(width)
        .h(points(cell.start))
        .corners([r, r, 0.0, 0.0])
        .fill(colour)
        .role(GRAPHIC)
}

// why: at the finish a ridden block is its grey self with its effort's colour laid over it, and the colour arrives on the tally's beat.
fn block(cell: &Cell, width: f32, tally: LoopSpec, ink: PillInk) -> El {
    let drawn = shape(cell, width, ink_of(cell, ink));
    let CellInk::Effort(effort) = cell.ink else {
        return drawn;
    };
    let height = if cell.start == cell.end {
        points(cell.start)
    } else {
        tokens::PROFILE_HEIGHT
    };
    let colour = shape(cell, width, effort_colour(effort, ink))
        .absolute(0.0, 0.0)
        .looping(tally);
    el().w(width)
        .h(height)
        .child(drawn.absolute(0.0, 0.0))
        .child(colour)
}

// why: one bar per block in a box of fixed size, so a glance shows how much is left and how hard it is, and nothing drawn leaves the box.
pub fn chart(cells: &[Cell], ink: PillInk) -> El {
    let bars = cells
        .iter()
        .zip(widths(cells))
        .enumerate()
        .map(|(index, (cell, width))| block(cell, width, Moves::tally(index, cells.len()), ink));
    row()
        .key("bar-profile")
        .w(tokens::PROFILE_WIDTH)
        .h(tokens::PROFILE_HEIGHT)
        .items_end()
        .gap(gap(cells))
        .motion(tokens::TONE_COLOUR)
        .children(bars)
        .a11y_hidden()
}
