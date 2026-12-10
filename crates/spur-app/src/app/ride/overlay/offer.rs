use super::Overlay;
use crate::app::ride::controls;
use crate::app::ride::motion::Morph;
use crate::app::ride::now_ms;
use rune::Tx;
use spur_core::Version;
use spur_core::ride::{NumbersOnly, Phase};

// why: the newer version the update checker found, and whether the rider has put its notice away. Later and Update both put it away, in memory only; the checker's next report of a version brings the notice back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Offer {
    #[default]
    Nothing,
    Showing(Version),
    PutAway(Version),
}

impl Offer {
    fn version(self) -> Option<Version> {
        match self {
            Offer::Nothing => None,
            Offer::Showing(version) | Offer::PutAway(version) => Some(version),
        }
    }
}

// why: the notice never takes room or attention from a workout. It shows while the pill looks for Zwift, while Zwift is open with no workout running, and after one has finished. A workout Musette can only show numbers for may be running, so that counts as one.
fn idle(phase: &Phase) -> bool {
    match phase {
        Phase::WaitingForZwift
        | Phase::Reconnecting
        | Phase::Connected
        | Phase::NumbersOnly(NumbersOnly::NoPlan | NumbersOnly::NotStarted)
        | Phase::Finished(_)
        | Phase::FreeRide(_) => true,
        Phase::NumbersOnly(NumbersOnly::CannotFollow { .. })
        | Phase::Workout(_)
        | Phase::Paused(_) => false,
    }
}

impl Overlay {
    // why: the version the menu-bar menu offers: the one the checker last found, put away or not, during a workout or not.
    pub fn offered(&self) -> Option<Version> {
        self.offer.version()
    }

    // why: the version the pill itself offers now, with Update and Later; None during a workout, on a hidden pill, and once the rider has put the notice away.
    pub fn notice(&self) -> Option<Version> {
        let showing = match self.offer {
            Offer::Showing(version) => Some(version),
            Offer::Nothing | Offer::PutAway(_) => None,
        };
        showing.filter(|_| !self.snapshot.hidden && idle(&self.snapshot.phase))
    }

    // why: the one place the offer changes. The menu gains or loses its row at once, and a notice that comes or goes on a face that did not change is a change within the pill, so the glass takes its in-place spring.
    fn set_offer(&mut self, offer: Offer) -> bool {
        if offer == self.offer {
            return false;
        }
        let was = self.notice();
        self.offer = offer;
        self.publish_menu(now_ms());
        let turned = self.notice() != was;
        if turned {
            self.morph = Morph::Within;
        }
        turned
    }

    // why: what the checker's report does to the overlay: a newer version is offered, again if it was put away, and no newer version takes the offer back. A story's offered pill is made the same way.
    pub fn offer(&mut self, version: Option<Version>) -> bool {
        self.set_offer(version.map_or(Offer::Nothing, Offer::Showing))
    }

    pub fn put_away(&mut self) -> bool {
        match self.offer.version() {
            Some(version) => self.set_offer(Offer::PutAway(version)),
            None => false,
        }
    }

    pub fn offer_update(&mut self, version: Option<Version>, tx: &mut Tx) -> bool {
        let turned = self.offer(version);
        if turned {
            tx.animated();
        }
        turned
    }

    // why: Later, on the pill: the notice goes until the checker next reports the version. The menu keeps its row, so this never hides the only way to update.
    pub fn later(&mut self, tx: &mut Tx) {
        if self.put_away() {
            tx.animated();
        }
    }

    // why: Update, on the pill or in the menu: the app opens the download in the browser, as its dialog's Download does, and the notice has done its work. A story, a test and the bench have no window to ask, and there it only puts the notice away.
    pub fn update_now(&mut self, tx: &mut Tx) -> bool {
        if self.offered().is_none() {
            return false;
        }
        if let Some(mover) = &self.mover {
            controls::download_update(&mover.window);
        }
        let turned = self.put_away();
        if turned {
            tx.animated();
        }
        turned
    }
}
