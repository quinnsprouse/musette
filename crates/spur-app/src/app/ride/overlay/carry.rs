use super::Overlay;
use crate::app::ride::carry::{Carry, Pace, Settle, bounded, nearest};
use crate::app::ride::landing::Mover;
use crate::app::ride::menu::Control;
use crate::app::ride::panel::{Screen, Spot, placement, strip};
use crate::app::{self, Position};
use crate::tokens;
use rune::{Drag, Phase, Tx};

fn dragged(drag: &Drag) -> bool {
    drag.dx.hypot(drag.dy) > tokens::CLICK_SLOP
}

impl Overlay {
    pub fn attach_mover(&mut self, mover: Mover, tx: &mut Tx) -> bool {
        self.mover = Some(mover);
        self.reach();
        self.launched(tx);
        false
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    // why: the Space or the screen changed. The strip follows at once, unless the pill is in the hand or on its way, when the drop puts it right.
    pub fn set_screen(&mut self, screen: Screen) -> bool {
        self.screen = screen;
        if let Some(mover) = &self.mover {
            mover.on_screen(screen);
        }
        if self.carry.is_none() && self.settle.is_none() {
            self.place(self.screen.panel_y(self.spot.row()));
        }
        self.reach();
        false
    }

    pub fn carry(&self) -> Option<&Carry> {
        self.carry.as_ref()
    }

    pub fn settling(&self) -> Option<&Settle> {
        self.settle.as_ref()
    }

    // why: how far the held glass is drawn from where its spot rests it, sideways; the strip's own window carries it up and down.
    pub fn carried_x(&self) -> f32 {
        self.carry.map_or(0.0, |carry| {
            let (rest_x, _) = self.screen.free(carry.glass).rest(carry.from);
            carry.at.0 - rest_x
        })
    }

    fn place(&self, y: f32) {
        if let Some(mover) = &self.mover {
            mover.panel.set_placement(Some(strip(self.screen, y)));
        }
    }

    fn panel_y(&self, carry: &Carry) -> f32 {
        let (_, rest_y) = self.screen.free(carry.glass).rest(carry.from);
        self.screen.panel_y(carry.from.row()) + (carry.at.1 - rest_y)
    }

    // why: the one handler of a press on the glass. Short of CLICK_SLOP of travel it is a click, which opens the bar or shuts it. Past that it is a drag: the pill is picked up there, carried, and dropped on a spot, and a cancelled drag puts it back. So a click never shows where the pill could land.
    pub fn carried(&mut self, drag: &Drag, tx: &mut Tx) {
        let wall_ms = app::ride::now_ms();
        match drag.phase {
            Phase::Down => self.spend_hint(),
            Phase::Move => {
                if self.carry.is_none() && dragged(drag) {
                    self.pick_up(drag);
                }
                self.carry_to(drag, wall_ms);
            }
            Phase::Up if self.carry.is_some() => self.put_down(drag, wall_ms, tx),
            Phase::Up => self.clicked(drag, tx),
        }
    }

    // why: a click is the bar's shortcut made with the pointer, so it goes through the same door and does nothing where that does nothing.
    fn clicked(&mut self, drag: &Drag, tx: &mut Tx) {
        if !drag.cancelled() {
            self.press(Control::Bar, tx);
        }
    }

    // why: the pill as a held one stands, before it has moved; a story's held pill is made the same way.
    pub fn hold(&mut self, glass: (f32, f32)) {
        self.settle = None;
        self.carry = Some(Carry {
            from: self.spot,
            glass,
            at: self.screen.free(glass).rest(self.spot),
            landing: self.spot,
            pace: None,
        });
    }

    fn pick_up(&mut self, drag: &Drag) {
        self.hold((drag.w, drag.h));
        if let Some(mover) = &self.mover {
            mover.mark(self.carry.as_ref());
            mover.shown(true);
        }
    }

    fn carry_to(&mut self, drag: &Drag, wall_ms: u64) {
        let Some(mut carry) = self.carry else {
            return;
        };
        let free = self.screen.free(carry.glass);
        let (rest_x, rest_y) = free.rest(carry.from);
        let pointed = (rest_x + drag.dx, rest_y + drag.dy);
        carry.at = (
            bounded(pointed.0, free.left, free.right),
            bounded(pointed.1, free.top, free.bottom),
        );
        carry.pace = Some(Pace::after(carry.pace, wall_ms, pointed));
        let landing = nearest(carry.at, free);
        let moved = landing != carry.landing;
        carry.landing = landing;
        self.place(self.panel_y(&carry));
        self.carry = Some(carry);
        if let Some(mover) = self.mover.as_ref().filter(|_| moved) {
            mover.mark(self.carry.as_ref());
        }
    }

    fn put_down(&mut self, drag: &Drag, wall_ms: u64, tx: &mut Tx) {
        let Some(carry) = self.carry.take() else {
            return;
        };
        let free = self.screen.free(carry.glass);
        let target = if drag.cancelled() {
            carry.from
        } else {
            carry.target(free, wall_ms)
        };
        let to_y = self.screen.panel_y(target.row());
        self.settle = Some(Settle::new(self.panel_y(&carry), to_y, wall_ms));
        self.spot = target;
        tx.animated();
        tx.motion(tokens::SETTLE);
        self.ask_wake(self.now(), tx);
        if let Some(mover) = &self.mover {
            mover.shown(false);
        }
        self.reach();
        self.keep(target);
    }

    // why: the drop is a choice of position like the menu's, so it is saved through the same door; the overlay already stands there, so that door moves nothing.
    fn keep(&self, spot: Spot) {
        if let Some(mover) = &self.mover {
            mover
                .window
                .update(move |s, _| app::set_position(s, Position::of(spot)));
        }
    }

    // why: one step of the window's way to its row; the last step leaves it placed as its spot is.
    pub(super) fn settle_step(&mut self, wall_ms: u64) {
        let Some(settle) = self.settle else {
            return;
        };
        let (y, arrived) = settle.at(wall_ms);
        if arrived {
            self.settle = None;
            if let Some(mover) = &self.mover {
                let rest = placement(self.spot, self.screen);
                mover.panel.set_placement(Some(rest));
            }
        } else {
            self.place(y);
        }
    }
}
