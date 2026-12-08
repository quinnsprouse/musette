use super::face::Face;
use crate::tokens;
use rune::Spring;

mod knob;
pub use knob::{Knob, Turn};

// why: the three things the glass can be; what the motion does depends on which one it was and which it becomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Hidden,
    Pill,
    Bar,
}

impl Shape {
    pub fn of(face: &Face) -> Shape {
        if face.hidden {
            Shape::Hidden
        } else if face.bar.is_some() {
            Shape::Bar
        } else {
            Shape::Pill
        }
    }
}

// why: what kind of change the last change of face was, the lessons' variant key: the view picks the glass's spring and the entering content's motion by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Morph {
    Open,
    Close,
    Within,
    Hide,
    Show,
}

impl Morph {
    pub fn between(from: Shape, to: Shape) -> Morph {
        match (from, to) {
            (Shape::Pill, Shape::Bar) => Morph::Open,
            (Shape::Bar, Shape::Pill) => Morph::Close,
            (Shape::Hidden, Shape::Pill | Shape::Bar) => Morph::Show,
            (Shape::Pill | Shape::Bar, Shape::Hidden) => Morph::Hide,
            (Shape::Pill, Shape::Pill)
            | (Shape::Bar, Shape::Bar)
            | (Shape::Hidden, Shape::Hidden) => Morph::Within,
        }
    }

    pub fn of(from: &Face, to: &Face) -> Morph {
        Morph::between(Shape::of(from), Shape::of(to))
    }
}

spur_core::listed! {
    // why: the bench's slow motion: every motion of the overlay runs at this share of its speed, the ride's clock never.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Slow {
        Full,
        Half,
        Quarter,
        Tenth,
    }
}

impl Slow {
    pub fn factor(self) -> f32 {
        match self {
            Slow::Full => 1.0,
            Slow::Half => tokens::SLOW_HALF,
            Slow::Quarter => tokens::SLOW_QUARTER,
            Slow::Tenth => tokens::SLOW_TENTH,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Slow::Full => "1×",
            Slow::Half => "½×",
            Slow::Quarter => "¼×",
            Slow::Tenth => "⅒×",
        }
    }
}

// why: how a countdown's digit rolls: how far it travels, in points, and on what spring. A travel of 0 is a plain crossfade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roll {
    pub travel: f32,
    pub spring: Spring,
}

// why: the handful of motion values worth tuning by eye, held by the overlay so the bench can change them while it runs; every launch starts from the tokens, and a live ride never changes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub open: Spring,
    pub close: Spring,
    pub within: Spring,
    pub fade: f32,
    pub bar_digits: Roll,
    pub pill_digits: Roll,
    pub slow: Slow,
}

impl Default for Tuning {
    fn default() -> Tuning {
        Tuning {
            open: tokens::GLASS_OPEN,
            close: tokens::GLASS_CLOSE,
            within: tokens::GLASS_WITHIN,
            fade: tokens::CONTENT_FADE,
            bar_digits: Roll {
                travel: tokens::BAR_DIGIT_TRAVEL,
                spring: tokens::BAR_DIGIT,
            },
            pill_digits: Roll {
                travel: tokens::PILL_DIGIT_TRAVEL,
                spring: tokens::PILL_DIGIT,
            },
            slow: Slow::Full,
        }
    }
}

impl Tuning {
    // why: the glass's spring for a change: hiding and showing run on the glass's own transition, so their layout spring is the in-place one.
    pub fn glass(&self, morph: Morph) -> Spring {
        match morph {
            Morph::Open => self.open,
            Morph::Close => self.close,
            Morph::Within | Morph::Hide | Morph::Show => self.within,
        }
    }

    // why: the tuned values as lines to paste over the same tokens in tokens/overlay/morph.rs.
    pub fn text(&self) -> String {
        let spring = |name: &str, s: Spring| {
            format!(
                "pub const {name}: Spring = Spring::new({:.2}, {:.2});",
                s.duration, s.bounce
            )
        };
        let number = |name: &str, value: f32| format!("pub const {name}: f32 = {value:.2};");
        [
            spring("GLASS_OPEN", self.open),
            spring("GLASS_CLOSE", self.close),
            spring("GLASS_WITHIN", self.within),
            number("CONTENT_FADE", self.fade),
            number("BAR_DIGIT_TRAVEL", self.bar_digits.travel),
            spring("BAR_DIGIT", self.bar_digits.spring),
            number("PILL_DIGIT_TRAVEL", self.pill_digits.travel),
            spring("PILL_DIGIT", self.pill_digits.spring),
        ]
        .join("\n")
    }
}
