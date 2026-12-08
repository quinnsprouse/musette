use super::Overlay;
use crate::app::ride::motion::{Morph, Tuning};

// why: the motion's seam in the overlay: the view reads the morph and the tuning, and only the bench changes the tuning.
impl Overlay {
    pub fn morph(&self) -> Morph {
        self.morph
    }

    pub fn tuning(&self) -> Tuning {
        self.tuning
    }

    pub(in crate::app::ride) fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }
}
