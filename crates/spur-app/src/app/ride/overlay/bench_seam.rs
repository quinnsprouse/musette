use super::Overlay;
use crate::app::ride::bench::Bench;
use spur_core::ride::Ride;

// why: the bench's seam in the overlay: its state, the ride it rebuilds, and the clock everything in the overlay reads.
impl Overlay {
    pub fn with_bench(mut self, bench: Bench) -> Overlay {
        self.bench = Some(bench);
        self
    }

    pub fn bench(&self) -> Option<&Bench> {
        self.bench.as_ref()
    }

    pub(in crate::app::ride) fn bench_mut(&mut self) -> Option<&mut Bench> {
        self.bench.as_mut()
    }

    // why: the bench rebuilds the ride from its script when it jumps.
    pub(in crate::app::ride) fn set_ride(&mut self, ride: Ride) {
        self.ride = ride;
        self.rest_until = None;
    }

    // why: the time the overlay rides at: the wall clock, or the bench's clock on the bench.
    pub fn clock_at(&self, wall_ms: u64) -> u64 {
        self.bench
            .as_ref()
            .map_or(wall_ms, |bench| bench.now(wall_ms))
    }

    pub fn now(&self) -> u64 {
        self.clock_at(crate::app::ride::now_ms())
    }
}
