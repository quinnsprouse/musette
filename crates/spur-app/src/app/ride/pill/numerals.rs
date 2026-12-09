use crate::tokens::{self, Sprung};
use rune::{Anim, AnimExt, Beat, Curve, Easing, Sequence, Spring};
use spur_core::numeric_text::Turn;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

// why: how far a spring let go at rest has come by `t`, from 0 to 1 and a little past for one with bounce. Past the time it is run for it has arrived.
fn come(of: Sprung, t: f32) -> f32 {
    if t >= of.lasts {
        return 1.0;
    }
    Spring::from_stiffness_damping(of.stiffness, of.damping, of.mass)
        .sample(0.0, 0.0, 1.0, t)
        .0
}

fn soft(t: f32) -> f32 {
    come(tokens::NUMERIC_SOFT, t).clamp(0.0, 1.0)
}

// why: a glyph's size when it is `present` of the way here.
fn size(present: f32) -> f32 {
    tokens::NUMERIC_SCALE + (1.0 - tokens::NUMERIC_SCALE) * present
}

// why: how soft it is drawn then, as a share of the blur it is given. The blur is set on the glyph at full size and shrinks with it, so on screen it is the two multiplied.
fn haze(present: f32) -> f32 {
    (1.0 - present) * size(present)
}

// why: the blur, in points on screen, of a glyph whose ink is `tall` when it is all the way absent: where it starts from and where it ends.
pub fn haze_absent(tall: f32) -> f32 {
    tokens::NUMERIC_BLUR * tall * haze(0.0)
}

// why: the moments a curve is drawn at: every step from its start, and its end exactly.
fn moments(lasts: f32) -> Vec<f32> {
    let mut at = Vec::new();
    let mut t = 0.0;
    while t < lasts {
        at.push(t);
        t += tokens::NUMERIC_STEP;
    }
    at.push(lasts);
    at
}

// why: a curve as an easing: straight pieces from its start to `lasts`, by the share of that time gone.
fn pieces(lasts: f32, value: impl Fn(f32) -> f32) -> &'static [[f32; 2]] {
    moments(lasts)
        .into_iter()
        .map(|t| [t / lasts, value(t)])
        .collect::<Vec<_>>()
        .leak()
}

struct Shared {
    soft: &'static [[f32; 2]],
    sharpen: &'static [[f32; 2]],
    soften: &'static [[f32; 2]],
}

// why: the curves every glyph shares, drawn once: the soft spring itself, and the blur on the way in and on the way out as shares of what it is when absent.
fn shared() -> &'static Shared {
    static SHARED: OnceLock<Shared> = OnceLock::new();
    SHARED.get_or_init(|| {
        let lasts = tokens::NUMERIC_SOFT.lasts;
        let most = haze(0.0);
        Shared {
            soft: pieces(lasts, soft),
            sharpen: pieces(lasts, |t| 1.0 - haze(soft(t)) / most),
            soften: pieces(lasts, |t| haze(1.0 - soft(t)) / most),
        }
    })
}

#[derive(Clone, Copy)]
struct Slide {
    arrive: &'static [Beat],
    leave: &'static [[f32; 2]],
    lasts: f32,
}

// why: the last moment a slide of `travel` points is still further than a fraction of a pixel from its place; it is never over before the fade is.
fn slide_lasts(travel: f32) -> f32 {
    let far =
        |t: &f32| (travel * (1.0 - come(tokens::NUMERIC_SLIDE, *t))).abs() > tokens::NUMERIC_REST;
    let last = moments(tokens::NUMERIC_SLIDE.lasts).into_iter().rfind(far);
    let rested = last.map_or(0.0, |t| t + tokens::NUMERIC_STEP);
    rested.clamp(tokens::NUMERIC_SOFT.lasts, tokens::NUMERIC_SLIDE.lasts)
}

fn draw_slide(travel: f32) -> Slide {
    let lasts = slide_lasts(travel);
    let slid = |t: f32| {
        if t >= lasts {
            1.0
        } else {
            come(tokens::NUMERIC_SLIDE, t)
        }
    };
    let arrive = moments(lasts)
        .into_iter()
        .map(|t| {
            Beat::new(f64::from(t))
                .opacity(soft(t))
                .scale(size(soft(t)))
                .translate(0.0, travel * (1.0 - slid(t)))
                .easing(Easing::LINEAR)
        })
        .collect::<Vec<_>>()
        .leak();
    Slide {
        arrive,
        leave: pieces(lasts, slid),
        lasts,
    }
}

// why: a slide's curves hold its travel in points, so each travel is drawn once and kept for good. There are only as many as there are heights of glyph: a handful for the bar's type and a handful for the pill's.
fn slide(travel: f32) -> Slide {
    thread_local! {
        static SLIDES: RefCell<HashMap<u32, Slide>> = RefCell::new(HashMap::new());
    }
    SLIDES.with_borrow_mut(|slides| {
        *slides
            .entry(travel.to_bits())
            .or_insert_with(|| draw_slide(travel))
    })
}

// why: glyphs that change together go one after another from the left: the gap between two is a set share of the run at most, and however many there are the last one starts as the first is a fifth of the way through its own.
pub fn wait(turn: Turn) -> f32 {
    let gaps = f32::from(turn.of.saturating_sub(1));
    if gaps <= 0.0 {
        return 0.0;
    }
    let spare = tokens::NUMERIC_RUN / tokens::NUMERIC_BUSY - tokens::NUMERIC_RUN;
    let gap = tokens::NUMERIC_GAP.min(spare / gaps);
    tokens::NUMERIC_RUN * f32::from(turn.rank) * gap
}

// why: a new glyph's fade, growth and slide from `from` points away, as one sequence: it waits `after` seconds for its turn, plays once when the glyph is first drawn and holds its last pose.
pub fn arrive(from: f32, after: f32) -> Sequence {
    Sequence::new(slide(from).arrive).delay(f64::from(after))
}

// why: the blur a new glyph sheds as it arrives, as the curve of an entrance from `haze_absent`.
pub fn sharpen() -> Anim {
    Curve::tween(
        tokens::NUMERIC_SOFT.lasts,
        Easing::Piecewise(shared().sharpen),
    )
    .into()
}

// why: the curves a glyph leaves on, each waiting `after` seconds for its turn: its fade and its shrinking, its blur, and its slide of `to` points.
pub struct Leave {
    pub soft: Anim,
    pub soften: Anim,
    pub slide: Anim,
}

pub fn leave(to: f32, after: f32) -> Leave {
    let lasts = tokens::NUMERIC_SOFT.lasts;
    let slide = slide(to);
    Leave {
        soft: Curve::tween(lasts, Easing::Piecewise(shared().soft)).delay(after),
        soften: Curve::tween(lasts, Easing::Piecewise(shared().soften)).delay(after),
        slide: Curve::tween(slide.lasts, Easing::Piecewise(slide.leave)).delay(after),
    }
}

// why: under Reduce Motion a changed glyph only fades.
pub fn fade() -> Anim {
    Curve::tween(tokens::NUMERIC_FADE, Easing::EASE_IN_OUT).into()
}
