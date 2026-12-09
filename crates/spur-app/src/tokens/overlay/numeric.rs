// why: a number that changes rolls the way the system's own numbers do: each changed glyph fades, grows from small and sharpens on one spring while it slides in on a second, bouncier one, and the glyph it replaces goes out the other side the same way. Every value here is the system's, read from its number transition, so the motion is the one a Mac's own timers and counters have.

// why: a spring by its weight, stiffness and friction, and how long it is run for before what is left of it cannot be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprung {
    pub mass: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub lasts: f32,
}

// why: the fade, the scale and the blur share this one: all but flat, done in half a second.
pub const NUMERIC_SOFT: Sprung = Sprung {
    mass: 1.0,
    stiffness: 344.0,
    damping: 37.0,
    lasts: 0.5,
};
// why: the slide has weight: it passes its place by about an eighth of the way and comes back.
pub const NUMERIC_SLIDE: Sprung = Sprung {
    mass: 2.0,
    stiffness: 470.0,
    damping: 34.0,
    lasts: 0.8,
};
// why: a glyph arrives at this share of its size, about the middle of its own ink.
pub const NUMERIC_SCALE: f32 = 51.0 / 128.0;
// why: and blurred by this share of its ink's height, less as it grows, so small type is not lost in its own blur.
pub const NUMERIC_BLUR: f32 = 0.25;
// why: it slides this share of its own ink's height.
pub const NUMERIC_TRAVEL: f32 = 19.0 / 32.0;

// why: several glyphs that change together go one after another from the left. A run is this long in seconds, each glyph is busy for this share of it, and the gap between two is at most this share: 0.12 s between two glyphs, and with three or more the last one starts 0.16 s after the first.
pub const NUMERIC_RUN: f32 = 0.8;
pub const NUMERIC_BUSY: f32 = 204.0 / 255.0;
pub const NUMERIC_GAP: f32 = 38.0 / 255.0;

// why: the springs are drawn as straight pieces this long, a sixtieth of a second, finer than the eye follows.
pub const NUMERIC_STEP: f32 = 1.0 / 60.0;
// why: a slide is over once what is left of it is under this many points, a quarter of a pixel on a Retina display; the last of a spring is drawn frames nobody can see.
pub const NUMERIC_REST: f32 = 0.125;
// why: under Reduce Motion a changed glyph only fades, this long.
pub const NUMERIC_FADE: f32 = 0.18;
