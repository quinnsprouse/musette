use super::ms;
use crate::app::ride::offer_stories::STORY_VERSION;
use crate::app::ride::overlay::Overlay;
use spur_core::ride::{BarRequest, Event, OverlayRequest};

// why: one thing that happens to the overlay during a motion story: the script played on to a second, the rider's bar hotkey, the hide shortcut, the update checker offering a version (true) and the rider's Later (false), or the app being opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    To(u32),
    Bar(bool),
    Hide(bool),
    Offer(bool),
    Peek,
}

pub fn apply(overlay: &mut Overlay, step: Step) {
    let at_ms = overlay.taken_ms();
    match step {
        Step::To(second) => {
            overlay.tick(ms(second));
        }
        Step::Bar(open) => {
            let request = if open {
                BarRequest::Open
            } else {
                BarRequest::Close
            };
            overlay.apply(Event::Bar { request, at_ms });
            overlay.settle(at_ms);
        }
        Step::Hide(hide) => {
            let request = if hide {
                OverlayRequest::Hide
            } else {
                OverlayRequest::Show
            };
            overlay.apply(Event::Overlay { request, at_ms });
            overlay.settle(at_ms);
        }
        Step::Offer(true) => {
            overlay.offer(Some(STORY_VERSION));
        }
        Step::Peek => {
            let request = OverlayRequest::Peek;
            overlay.apply(Event::Overlay { request, at_ms });
            overlay.settle(at_ms);
        }
        Step::Offer(false) => {
            overlay.put_away();
        }
    }
}
