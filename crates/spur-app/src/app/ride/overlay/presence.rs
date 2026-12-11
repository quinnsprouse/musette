use super::Overlay;
use super::hint::Hint;
use crate::app::ride::motion::Morph;
use crate::app::ride::now_ms;
use crate::tokens;
use rune::Tx;
use spur_core::ride::{Event, OverlayRequest};
use std::time::Duration;

// why: the panel's own window goes where the pill goes. While the pill is away, with Zwift closed or hidden by the rider, the window is down, so nothing of Musette is over the rider's other work; it comes up as the pill comes into view and goes once the pill has left.
impl Overlay {
    // why: whether the view may draw the glass: the window is up and has had its beat.
    pub fn drawn(&self) -> bool {
        self.raised && self.reveal_at.is_none()
    }

    // why: the next moment this file has work: the launch's peek, or the glass entering a window that just came up.
    pub(super) fn presence_due(&self) -> Option<u64> {
        self.launch_at.into_iter().chain(self.reveal_at).min()
    }

    // why: a launch that has a window. The window starts down and the pill comes in a beat later, so it is seen arriving, which is how a launch with no Dock icon is seen to have worked.
    pub(super) fn launched(&mut self, tx: &mut Tx) {
        self.raised = false;
        self.launch_at = Some(now_ms().saturating_add(tokens::LAUNCH_BEAT_MS));
        tx.wake_after(Duration::from_millis(tokens::LAUNCH_BEAT_MS));
    }

    fn ask_peek(&mut self, at_ms: u64) {
        let request = OverlayRequest::Peek;
        self.apply(Event::Overlay { request, at_ms });
    }

    // why: Musette was opened again while it runs; the pill answers as it does at launch.
    pub fn peek(&mut self, tx: &mut Tx) -> bool {
        let now = self.now();
        self.ask_peek(now);
        self.refresh(now, tx)
    }

    // why: runs before each snapshot; true when the glass may now be drawn. The launch's beat is over, so the pill peeks; a window that came up has had its beat, so the glass enters, whole, as after any hide; and a pill the pointer rests on or holds stays for as long as it does, so a peek never takes the pill out of the rider's hand.
    pub(super) fn keep_peek(&mut self, now_ms: u64) -> bool {
        let launching = self.launch_at.is_some_and(|at| now_ms >= at);
        if launching {
            self.launch_at = None;
        }
        let touched = self.hint != Hint::Away || self.carry.is_some();
        let held = touched && !self.snapshot.hidden && self.ride.peeking();
        if launching || held {
            self.ask_peek(now_ms);
        }
        let revealed = self.reveal_at.is_some_and(|at| now_ms >= at);
        if revealed {
            self.reveal_at = None;
            self.morph = Morph::Show;
        }
        revealed
    }

    // why: runs after each snapshot, and does nothing where there is no window.
    pub(super) fn keep_panel(&mut self, now_ms: u64) {
        let Some(mover) = &self.mover else {
            return;
        };
        if self.launch_at.is_some() {
            return;
        }
        let wanted = !self.snapshot.hidden;
        if wanted == self.raised {
            return;
        }
        self.raised = wanted;
        if wanted {
            self.reveal_at = Some(now_ms.saturating_add(tokens::RISE_BEAT_MS));
            mover.panel.show();
        } else {
            self.reveal_at = None;
            mover
                .panel
                .fade_out(Duration::from_secs_f32(tokens::PANEL_LEAVE_S));
        }
    }
}
