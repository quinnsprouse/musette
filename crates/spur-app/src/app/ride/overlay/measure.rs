use super::Overlay;
use rune::Tx;
use std::time::Duration;

pub const MEASURE_RIDE: &str = "SPUR_MEASURE_RIDE";
const EVERY: Duration = Duration::from_secs(1);

impl Overlay {
    // why: only `cargo xtask ride` asks for the report, so a rider's overlay never wakes for it.
    pub fn measured(&mut self) -> bool {
        self.report_at = Some(0.0);
        true
    }

    // why: scripts/ride.mjs reads these lines to count what a ride second costs: frames presented, redraws, turns of the event loop, the turns a timer started, whether the panel listened for the pointer since the last line, and Rune's clock, which the script divides by. The counts are Rune's own. The report costs the loop one turn a second, which the ceilings include.
    pub(super) fn report(&mut self, clock: f64, tx: &mut Tx) {
        if !self.report_at.is_some_and(|at| clock >= at) {
            return;
        }
        let Some(mover) = &self.mover else {
            return;
        };
        let counts = mover.panel.surface_stats().totals;
        crate::log::event(
            "ride",
            format_args!(
                "presents={} redraws={} turns={} wakes={} near={} drawn={} clock={clock:.3}",
                counts.presents,
                counts.redraws,
                counts.turns,
                counts.wakes,
                u8::from(self.pointer.seen),
                u8::from(self.drawn())
            ),
        );
        self.pointer.seen = self.pointer.heard;
        self.report_at = Some(clock + EVERY.as_secs_f64());
        tx.wake_after(EVERY);
    }
}
