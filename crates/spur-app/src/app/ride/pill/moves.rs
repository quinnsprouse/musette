use super::super::face::Mark;
use super::super::motion::{Morph, Tuning};
use super::super::panel::{Column, Row, Spot};
use crate::tokens;
use rune::{Cycle, Edge, LoopSpec, Sequence, Spring, SpringPair, Transition, Vec2};
use spur_core::numeric_text::{Cell, Rolling};
use spur_core::ride::NudgeDirection;

// why: everything the view needs to pick its motion: where the glass lives, what kind of change this is, and the values to run it with. Every transition here is built from tokens; the view only chooses.
#[derive(Clone, Copy, Debug)]
pub struct Moves<'a> {
    pub spot: Spot,
    pub morph: Morph,
    pub tuning: Tuning,
    // why: which glyphs of the countdown just arrived and which just left, kept by the overlay from one change to the next.
    pub clock: &'a Rolling,
    // why: the rider asked the system for less motion.
    pub reduced: bool,
}

fn pair(enter: Spring, exit: Spring) -> SpringPair {
    SpringPair::new(enter, exit)
}

// why: a spring as long as `duration`, flat, for a fade the bench tunes in seconds.
fn flat(duration: f32) -> Spring {
    Spring::new(duration.clamp(tokens::FADE_LEAST, tokens::FADE_MOST), 0.0)
}

fn soft(scale: f32, anchor: Vec2, blur: f32) -> Transition {
    Transition::scale_anchor(scale, anchor).combined(Transition::blur(blur))
}

impl Moves<'_> {
    // why: the side of the glass that stays put as it changes width: its leading edge at top left, its middle at top centre, its trailing edge at top right.
    pub fn anchor_x(&self) -> f32 {
        match self.spot.column() {
            Column::Left => tokens::ANCHOR_START,
            Column::Centre => tokens::ANCHOR_MIDDLE,
            Column::Right => tokens::ANCHOR_END,
        }
    }

    // why: the edge of the glass that stays put as it changes height: its top along the top of the screen, its foot along the bottom.
    pub fn anchor_y(&self) -> f32 {
        match self.spot.row() {
            Row::Top => tokens::ANCHOR_START,
            Row::Bottom => tokens::ANCHOR_END,
        }
    }

    fn anchor(&self) -> Vec2 {
        Vec2::new(self.anchor_x(), tokens::ANCHOR_MIDDLE)
    }

    pub fn glass(&self) -> Spring {
        self.tuning.glass(self.morph)
    }

    // why: the mark travels on the glass's spring at the pace of its width, which leads, so it stays inside the glass's edge and is past the countdown before the countdown arrives.
    pub fn mark(&self) -> Spring {
        let glass = self.glass();
        Spring::new(glass.duration * tokens::WIDTH_LEAD, glass.bounce)
    }

    // why: content that arrives with the glass itself, after a hide, arrives whole: the glass's own entrance carries it.
    fn arriving(&self) -> bool {
        !matches!(self.morph, Morph::Show)
    }

    // why: the quiet pill leaves only as the bar opens: it grows with the glass and fades soft.
    pub fn pill_leave(&self) -> Transition {
        let leave = soft(tokens::PILL_LEAVE_SCALE, self.anchor(), tokens::LEAVE_BLUR);
        Transition::asymmetric(Transition::identity(), leave)
            .springs(pair(self.tuning.within, flat(self.tuning.fade)))
    }

    // why: what follows the pill's mark arrives as the bar folds back, a beat after the glass starts.
    pub fn pill_enter(&self) -> (Transition, f32) {
        if !self.arriving() {
            return (Transition::none(), 0.0);
        }
        let enter = soft(tokens::PILL_ENTER_SCALE, self.anchor(), tokens::ENTER_BLUR);
        let shown = Transition::asymmetric(enter, Transition::opacity())
            .springs(pair(tokens::PILL_ENTER, flat(self.tuning.fade)));
        (shown, tokens::PILL_ENTER_DELAY)
    }

    // why: the wide bar leaves only as it folds: it shrinks toward where the glass is going and is gone before the glass closes over it.
    pub fn bar_leave(&self) -> Transition {
        let leave = soft(tokens::BAR_LEAVE_SCALE, self.anchor(), tokens::LEAVE_BLUR);
        let fade = flat(self.tuning.fade * tokens::BAR_LEAVE_SHARE);
        Transition::asymmetric(Transition::identity(), leave)
            .springs(pair(self.tuning.within, fade))
    }

    // why: the parts arrive in order of their distance from the side of the glass that stays put, so the bar unfolds from where the pill lived, and the part the travelling mark passes over arrives last, after it has gone by.
    fn rank(&self, index: usize, count: usize) -> usize {
        let last = count.saturating_sub(1);
        match self.spot.column() {
            Column::Left => index,
            Column::Right => last.saturating_sub(index),
            Column::Centre => {
                let twice = index.saturating_mul(2);
                twice.abs_diff(last).saturating_add(1) / 2
            }
        }
    }

    // why: each part of the bar arrives on the glass's spring, one a few hundredths after the other.
    pub fn bar_part(&self, index: usize, count: usize) -> (Transition, f32) {
        if !self.arriving() {
            return (Transition::none(), 0.0);
        }
        let middle = Vec2::new(tokens::ANCHOR_MIDDLE, tokens::ANCHOR_MIDDLE);
        let enter = soft(tokens::BAR_ENTER_SCALE, middle, tokens::ENTER_BLUR);
        let shown = Transition::asymmetric(enter, Transition::opacity())
            .springs(pair(self.glass(), flat(self.tuning.fade)));
        let steps = f32::from(u16::try_from(self.rank(index, count)).unwrap_or(u16::MAX));
        (shown, tokens::BAR_ENTER_DELAY + tokens::BAR_STAGGER * steps)
    }

    // why: the countdown's places for `text`. The overlay's record is of the time the pill shows; a view asked to draw another time draws it as simply there.
    pub fn cells(&self, text: &str) -> Vec<Cell> {
        if self.clock.text() == text {
            self.clock.cells()
        } else {
            Rolling::of(text).cells()
        }
    }

    // why: a mark swaps in place from half its size, soft and faint; the finish lands with more bounce.
    pub fn swap(&self, mark: Mark) -> Transition {
        if !self.arriving() {
            return Transition::none();
        }
        let enter = match mark {
            Mark::Done => tokens::DONE_ENTER,
            Mark::Effort(_)
            | Mark::Riding
            | Mark::Paused
            | Mark::Waiting
            | Mark::Reconnecting
            | Mark::Connected => tokens::ICON_ENTER,
        };
        Transition::scale(tokens::ICON_SWAP_SCALE)
            .combined(Transition::blur(tokens::ICON_SWAP_BLUR))
            .allow_small_scale()
            .springs(pair(enter, tokens::ICON_EXIT))
    }

    // why: the finish lands in a bar that is already open, so it is a change within; a bar opened on a finished ride arrives whole, as any bar does.
    fn handing_over(&self, finish: bool) -> bool {
        finish && matches!(self.morph, Morph::Within)
    }

    // why: each part of the finish arrives a beat after the one on its left: "Done", the workout's name, then each reading.
    pub fn finish_part(&self, finish: bool, index: u8) -> f32 {
        if !self.handing_over(finish) {
            return 0.0;
        }
        tokens::FINISH_GAP + tokens::FINISH_BEAT * f32::from(index)
    }

    // why: the letters of "Done" drop in one after another, as a countdown's digits do, each this long after the finish lands; outside the hand-over the word is replaced whole.
    pub fn letter(&self, finish: bool, at: u8) -> Option<f32> {
        self.handing_over(finish)
            .then(|| self.finish_part(finish, 0) + tokens::LETTER_STAGGER * f32::from(at))
    }

    // why: the tick draws only as the finish lands in the bar; carried to the pill, or shown again after a hide, it is simply there.
    pub fn tick(&self) -> (Transition, f32) {
        if !matches!(self.morph, Morph::Within) {
            return (Transition::none(), 0.0);
        }
        let draw =
            Transition::reveal(Edge::Leading).springs(pair(tokens::TICK_DRAW, tokens::ICON_EXIT));
        (draw, tokens::TICK_DELAY)
    }

    fn tally_stagger(blocks: usize) -> f32 {
        let count = f32::from(u16::try_from(blocks.max(1)).unwrap_or(u16::MAX));
        tokens::TALLY_STAGGER.min(tokens::TALLY_MOST / count)
    }

    // why: the profile's blocks take their colour one after another, in the order they were ridden.
    pub fn tally(index: usize, blocks: usize) -> LoopSpec {
        let steps = f32::from(u16::try_from(index).unwrap_or(u16::MAX));
        let wait = tokens::TALLY_START + Moves::tally_stagger(blocks) * steps;
        LoopSpec::sequence(Sequence::new(tokens::TALLY_BEATS).delay(f64::from(wait)))
    }

    // why: the line under the profile lands as the last block takes its colour.
    pub fn finish_tail(&self, finish: bool, blocks: usize) -> f32 {
        if !self.handing_over(finish) {
            return 0.0;
        }
        let count = f32::from(u16::try_from(blocks).unwrap_or(u16::MAX));
        tokens::TALLY_START + Moves::tally_stagger(blocks) * count
    }

    // why: "still looking": one mark of the ring, lit when the turn reaches its place on it; nothing else on the pill moves at rest.
    pub fn orbit(turn: f32) -> LoopSpec {
        LoopSpec::cycle(Cycle {
            period: tokens::ORBIT_PERIOD,
            phase: turn,
            stops: tokens::ORBIT,
            still: tokens::ORBIT_STILL,
            fps: tokens::ORBIT_FPS,
        })
    }

    // why: the nudge chip grows from its leading edge, beside the power it is about: a wipe that starts at its leading edge and opens toward the trailing one as the pill makes room there.
    pub fn nudge(&self) -> Transition {
        let leading = Vec2::new(tokens::ANCHOR_START, tokens::ANCHOR_MIDDLE);
        soft(tokens::NUDGE_FROM, leading, tokens::NUDGE_BLUR)
            .combined(Transition::reveal(Edge::Leading))
            .springs(pair(tokens::NUDGE_ENTER, tokens::NUDGE_EXIT))
    }

    // why: its arrow comes in a few points along the way it points.
    pub fn arrow(&self, direction: NudgeDirection) -> Transition {
        let from = match direction {
            NudgeDirection::Up => tokens::NUDGE_ARROW_TRAVEL,
            NudgeDirection::Down => -tokens::NUDGE_ARROW_TRAVEL,
        };
        Transition::offset(0.0, from)
            .combined(Transition::opacity())
            .springs(pair(tokens::NUDGE_ENTER, tokens::NUDGE_EXIT))
    }

    // why: a number turning into a dash, a caption or target at a block boundary: replaced in place.
    pub fn replace(&self) -> Transition {
        let middle = Vec2::new(tokens::ANCHOR_MIDDLE, tokens::ANCHOR_MIDDLE);
        let leave = soft(
            tokens::REPLACE_LEAVE_SCALE,
            middle,
            tokens::REPLACE_LEAVE_BLUR,
        );
        Transition::asymmetric(Transition::blur_replace(), leave)
            .springs(pair(tokens::REPLACE_ENTER, tokens::REPLACE_EXIT))
    }

    // why: the line under the pill comes out of the glass, from the edge of it the line sits against, and goes faster than it came.
    pub fn hint(&self) -> Transition {
        let (from, edge) = match self.spot.row() {
            Row::Top => (-tokens::HINT_TRAVEL, tokens::ANCHOR_START),
            Row::Bottom => (tokens::HINT_TRAVEL, tokens::ANCHOR_END),
        };
        let anchor = Vec2::new(self.anchor_x(), edge);
        Transition::offset(0.0, from)
            .combined(Transition::scale_anchor(tokens::HINT_SCALE, anchor))
            .combined(Transition::opacity())
            .springs(pair(tokens::HINT_ENTER, tokens::HINT_EXIT))
    }

    // why: the glass comes from behind the screen's edge at its spot and goes back there: down from the top along the top of the screen, up from the foot along the bottom. `height` is the glass's own, so a bar starts as far out of view as a pill does.
    pub fn hide(&self, height: f32) -> Transition {
        let reach = tokens::PILL_TOP + height + tokens::EDGE_CLEAR;
        let from = match self.spot.row() {
            Row::Top => -reach,
            Row::Bottom => reach,
        };
        let edge = Vec2::new(self.anchor_x(), self.anchor_y());
        Transition::offset(0.0, from)
            .combined(soft(tokens::HIDE_SCALE, edge, tokens::HIDE_BLUR))
            .springs(pair(tokens::SHOW, tokens::HIDE))
    }

    // why: the glass swells once as the finish lands, about the corner it rests at.
    pub fn done_bump(&self, finish: bool) -> Option<LoopSpec> {
        let bump = Sequence::new(tokens::DONE_BUMP).delay(f64::from(tokens::DONE_BUMP_DELAY));
        self.handing_over(finish).then(|| LoopSpec::sequence(bump))
    }
}
