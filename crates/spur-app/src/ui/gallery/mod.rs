mod controls;
mod forms;
mod frame;
mod metrics;
mod swatches;
mod tables;

use super::{
    controls::label,
    press::{Press, press},
    table::{SortMark, Sorting},
};
use crate::tokens::{self, Palette};
use rune::{El, ScrollSpec, col};

// why: a sample control drawn available, with nothing to do when pressed.
fn idle<S: 'static>() -> Press {
    press(|_: &mut S| {})
}

fn sorted<S: 'static>(mark: SortMark) -> Option<Sorting> {
    Some(Sorting {
        mark,
        press: idle::<S>(),
    })
}

fn section(title: &str, content: El, p: Palette) -> El {
    col().gap(tokens::SPACE_M).children([
        label(title, tokens::TEXT_S, tokens::WEIGHT_MEDIUM, p.tertiary),
        content,
    ])
}

pub fn token_gallery<S: 'static>(p: Palette) -> El {
    let content = col()
        .w_full()
        .padding(tokens::SPACE_5XL)
        .gap(tokens::SPACE_3XL)
        .children([
            section("Color roles", swatches::colors(p), p),
            section("Type steps", swatches::type_steps(p), p),
            section("Space", swatches::spacing(p), p),
            section("Radius and elevation", swatches::surfaces(p), p),
            section("Controls", controls::controls::<S>(p), p),
            section("Notice", controls::notices::<S>(p), p),
            section("Forms", forms::forms::<S>(p), p),
            section("Tables and cards", tables::tables::<S>(p), p),
            section("Window frame", frame::frame::<S>(p), p),
        ]);
    col()
        .key("token-gallery")
        .a11y_hidden()
        .w_full()
        .h_full()
        .fill(p.background)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(content)
}
