use super::Overlay;
use crate::app::ride::face::{Face, Lead, Time};
use crate::app::ride::motion::Morph;
use spur_core::numeric_text::Rolling;

// why: the countdown as the glyphs that roll; a time in hours and a word in its place are replaced whole and have none.
fn clock(face: &Face) -> &str {
    match &face.lead {
        Lead::Clock(Time::Minutes(text)) => text,
        Lead::Clock(Time::Hours { .. }) | Lead::Words(_) | Lead::None => "",
    }
}

impl Overlay {
    // why: the face changed. A countdown that ticked on rolls the glyphs that differ. One that is new, or shown somewhere new because the glass itself changed, is simply there: the glass's own motion carries it.
    pub(super) fn roll(&mut self, was: &Face, now: &Face) {
        let text = clock(now);
        let ticked =
            matches!(self.morph, Morph::Within) && !clock(was).is_empty() && !text.is_empty();
        if ticked && self.clock.text() == clock(was) {
            self.clock.turn(text);
        } else {
            self.clock.put(text);
        }
    }

    pub fn clock(&self) -> &Rolling {
        &self.clock
    }
}
