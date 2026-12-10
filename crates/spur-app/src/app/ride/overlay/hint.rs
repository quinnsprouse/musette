use super::Overlay;
use crate::app::ride::keycaps::keycaps;
use crate::app::ride::menu::{self, Control};
use rune::Tx;

// why: whether the line under the pill is up. Resting on the glass raises it; a press takes it down, and it stays down until the pointer has left and come back, so it never answers a click by saying how to click.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Hint {
    #[default]
    Away,
    Up,
    Spent,
}

// why: what the line says: what a click does now, and the keys that do the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintLine {
    pub words: &'static str,
    pub keys: Vec<String>,
}

pub const CLICK_TO_OPEN: &str = "Click to open";
pub const CLICK_TO_CLOSE: &str = "Click to close";

impl Overlay {
    // why: Rune says the pointer has rested on the glass, or has left it.
    pub fn rested(&mut self, over: bool, tx: &mut Tx) {
        let next = match (over, self.hint) {
            (true, Hint::Away) => Hint::Up,
            (true, Hint::Up | Hint::Spent) => self.hint,
            (false, Hint::Away | Hint::Up | Hint::Spent) => Hint::Away,
        };
        if next != self.hint {
            self.hint = next;
            tx.animated();
        }
    }

    // why: the overlay as one the pointer has rested on stands; a story's hinted pill is made the same way.
    pub fn rest_on(&mut self) {
        self.hint = Hint::Up;
    }

    pub(super) fn spend_hint(&mut self) {
        self.hint = Hint::Spent;
    }

    // why: a pointer that left the pill's reach has left the pill, whether or not it rested there long enough for Rune to say so.
    pub(super) fn forget_hint(&mut self) {
        self.hint = Hint::Away;
    }

    // why: the line is drawn only where a click does something: never on a held pill, a hidden one, or one still looking for Zwift. A pill that offers an update says nothing either: under Update and Later, "Click to open" would read as what those do.
    pub fn hint(&self) -> Option<HintLine> {
        let showing = self.hint == Hint::Up && self.carry.is_none() && self.notice().is_none();
        let can = menu::available(Control::Bar, &self.menu_input(0));
        (showing && can).then(|| HintLine {
            words: if self.snapshot.bar.is_open() {
                CLICK_TO_CLOSE
            } else {
                CLICK_TO_OPEN
            },
            keys: keycaps(Control::Bar),
        })
    }
}
