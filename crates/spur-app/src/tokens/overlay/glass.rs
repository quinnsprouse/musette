use super::super::palette::rgb;
use rune::Color;

// why: the system glass the pill wears, by AppKit's own number for it: clear, with the light bent and split into colours along its edge, so the film stays sharp behind the pill where the standard glass blurs it away.
pub const PILL_GLASS: isize = 20;

// why: the dark wash over the glass, as how far down the pill and how strong: it holds through the height the text sits at, the open bar's second line included, and lets go toward the bottom edge, where the glass is left as the system draws it.
const WASH: [(f32, f32); 6] = [
    (0.0, 0.66),
    (0.45, 0.61),
    (0.7, 0.52),
    (0.84, 0.33),
    (0.94, 0.11),
    (1.0, 0.0),
];
pub const WASH_KEY: &str = "pill-wash";

pub fn pill_wash() -> [(f32, Color); 6] {
    WASH.map(|(at, strength)| (at, rgb(0x000000).alpha(strength)))
}

// why: clear glass leaves the film sharp right behind the text, so each light glyph carries a soft dark shade of its own: how far it drops, how far it spreads and how strong it is. Text on a white chip has none.
pub const SHADE_DROP: f32 = 1.0;
pub const SHADE_BLUR: f32 = 6.0;
const SHADE_STRENGTH: f32 = 0.55;

pub fn pill_shade() -> Color {
    rgb(0x000000).alpha(SHADE_STRENGTH)
}
