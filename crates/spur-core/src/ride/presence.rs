use super::Ride;
use super::event::OverlayRequest;
use super::rules::PEEK_MS;

// why: who decides whether the pill is in view. Left alone it follows Zwift: in view while Zwift is open and away while it is closed, so nothing waits over the rider's other work. A rider who hides or shows it has chosen, and the choice holds until Zwift next opens or closes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Presence {
    #[default]
    Following,
    Shown,
    Hidden,
}

impl Ride {
    pub fn presence(&self) -> Presence {
        self.presence
    }

    pub(super) fn ask_overlay(&mut self, request: OverlayRequest, at: u64) {
        match request {
            OverlayRequest::Hide => self.presence = Presence::Hidden,
            OverlayRequest::Show => self.presence = Presence::Shown,
            // why: the app was opened, so the pill comes into view for a moment to say it is running, then goes back to following Zwift. A rider who hid it keeps it hidden.
            OverlayRequest::Peek => self.peek_until = Some(at.saturating_add(PEEK_MS)),
        }
    }

    // why: Zwift opened or closed, which is a new sitting: the pill goes back to following it.
    pub(super) fn follow_zwift(&mut self) {
        self.presence = Presence::Following;
    }

    // why: when a peek that is keeping the pill in view ends; None when nothing but the peek could change whether it is in view.
    pub(super) fn peek_end(&self) -> Option<u64> {
        self.peek_until
            .filter(|_| self.presence == Presence::Following && self.looking())
    }

    // why: a peek is what has the pill in view, or had it until just now; whoever watches the pointer keeps it going while the pill is touched.
    pub fn peeking(&self) -> bool {
        self.peek_end().is_some()
    }

    pub(super) fn away(&self, now: u64) -> bool {
        match self.presence {
            Presence::Shown => false,
            Presence::Hidden => true,
            Presence::Following => {
                self.looking() && self.peek_until.is_none_or(|until| now >= until)
            }
        }
    }
}
