use super::Overlay;
use crate::app::ride::reach::zone;
use rune::OverlayInput;

// why: what the overlay knows of the pointer: whether it is in reach of the pill, whether the panel was last told to listen, and whether the panel listened at any moment since the last measurement report, so a pointer that crossed the pill between two reports is still told. All start true, which is how the panel is made.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pointer {
    pub(super) near: bool,
    pub(super) heard: bool,
    pub(super) seen: bool,
}

impl Default for Pointer {
    fn default() -> Pointer {
        Pointer {
            near: true,
            heard: true,
            seen: true,
        }
    }
}

impl Overlay {
    // why: the pointer came into reach of the pill or left it, as the pointer watch saw.
    pub fn set_near(&mut self, near: bool) -> bool {
        self.pointer.near = near;
        if !near {
            self.forget_hint();
        }
        self.listen();
        false
    }

    // why: a held pill is listened to wherever the pointer takes it, or the drag would end when it left the pill's own corner of the screen.
    pub fn listening(&self) -> bool {
        self.pointer.near || self.carry.is_some()
    }

    // why: the panel is told only when the answer changes; with no mover, as in a story or a test, nothing is told.
    pub(super) fn listen(&mut self) {
        let listening = self.listening();
        if listening == self.pointer.heard {
            return;
        }
        self.pointer.heard = listening;
        self.pointer.seen |= listening;
        if let Some(mover) = &self.mover {
            mover.panel.set_input(if listening {
                OverlayInput::Regions
            } else {
                OverlayInput::None
            });
        }
    }

    // why: the pill moved or the screen changed, so the pointer watch gets the new zone and says at once whether the pointer is in it. Waiting for the watch's own word would leave a pill dropped under the pointer deaf for a turn of the loop.
    pub(super) fn reach(&mut self) {
        let near = self
            .mover
            .as_ref()
            .and_then(|mover| mover.reach(zone(self.spot, self.screen)));
        if let Some(near) = near {
            self.pointer.near = near;
        }
        self.listen();
    }
}
