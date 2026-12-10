// why: a scale is declared once, each step's constant and the table that lists it together, so the Design/Tokens page can't miss a step.
macro_rules! scale {
    ($table:ident: $ty:ty { $($step:ident = $value:expr),+ $(,)? }) => {
        $(pub const $step: $ty = $value;)+
        pub const $table: &[(&str, $ty)] = &[$((stringify!($step), $step)),+];
    };
}

mod bench;
mod components;
mod kit;
mod overlay;
mod palette;
mod scale;
mod settings;
mod surfaces;
mod typography;

pub use bench::*;
pub use components::*;
pub use kit::kit;
pub use overlay::*;
pub use palette::{Contrast, Palette, Scheme};
pub use scale::*;
pub use settings::*;
pub use typography::*;
