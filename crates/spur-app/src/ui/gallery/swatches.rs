use super::{super::controls::label, super::shell::raised, metrics};
use crate::tokens::{self, Palette};
use rune::{El, col, el, row};

pub(super) fn colors(p: Palette) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gaps(tokens::SPACE_XS, tokens::SPACE_M)
        .children(p.swatches().into_iter().map(|(name, color)| {
            row()
                .w(metrics::COLUMN)
                .items_center()
                .gap(tokens::SPACE_M)
                .children([
                    el().size(metrics::SWATCH, metrics::SWATCH)
                        .radius(tokens::RADIUS_CELL)
                        .fill(color)
                        .box_shadow(p.hairline(p.card_border)),
                    label(name, tokens::TEXT_S, tokens::WEIGHT_REGULAR, p.secondary),
                ])
        }))
}

// why: a scale's table names each step in full (`SPACE_XS`); a sample shows only the step.
fn step(name: &str) -> &str {
    name.split_once('_').map_or(name, |(_, step)| step)
}

pub(super) fn type_steps(p: Palette) -> El {
    col()
        .gap(tokens::SPACE_XS)
        .children(tokens::TYPE_SCALE.iter().rev().map(|&(name, step)| {
            row().items_center().gap(tokens::SPACE_M).children([
                label(name, tokens::TEXT_S, tokens::WEIGHT_REGULAR, p.muted).w(metrics::STEP_NAME),
                label("Quiet, readable type", step, tokens::WEIGHT_MEDIUM, p.text),
            ])
        }))
}

pub(super) fn spacing(p: Palette) -> El {
    row()
        .gap(tokens::SPACE_XL)
        .items_end()
        .children(tokens::SPACE_SCALE.iter().map(|&(name, size)| {
            col().gap(tokens::SPACE_XS).center().children([
                el().size(size, size).fill(p.accent),
                label(step(name), tokens::TEXT_XS, tokens::WEIGHT_REGULAR, p.muted),
            ])
        }))
}

pub(super) fn surfaces(p: Palette) -> El {
    let elevation = raised(row(), p)
        .size(metrics::COLUMN, metrics::ELEVATION_SAMPLE)
        .center()
        .child(label(
            "elevation_panel",
            tokens::TEXT_XS,
            tokens::WEIGHT_REGULAR,
            p.muted,
        ));
    row()
        .gap(tokens::SPACE_XL)
        .items_center()
        .children(tokens::RADIUS_SCALE.iter().map(|&(name, radius)| {
            row()
                .size(metrics::RADIUS_SAMPLE, metrics::RADIUS_SAMPLE)
                .center()
                .radius(radius)
                .fill(p.control)
                .child(label(
                    step(name),
                    tokens::TEXT_XS,
                    tokens::WEIGHT_REGULAR,
                    p.muted,
                ))
        }))
        .child(elevation)
}
