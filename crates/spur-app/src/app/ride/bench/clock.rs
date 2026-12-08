use std::time::Duration;

spur_core::listed! {
    // why: how much faster than real time a playing bench ride runs.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Speed {
        One,
        Four,
        Sixteen,
    }
}

impl Speed {
    pub fn factor(self) -> u64 {
        match self {
            Speed::One => 1,
            Speed::Four => 4,
            Speed::Sixteen => 16,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Speed::One => "1×",
            Speed::Four => "4×",
            Speed::Sixteen => "16×",
        }
    }
}

// why: the bench's own clock. Ride time is a straight line through one point, (`ride_ms`, `wall_ms`), with a slope of 0 while frozen and the speed while playing; every change moves that point to now first, so ride time never jumps when the rate changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchClock {
    ride_ms: u64,
    wall_ms: u64,
    speed: Speed,
    playing: bool,
}

impl BenchClock {
    pub fn frozen(ride_ms: u64, wall_ms: u64) -> BenchClock {
        BenchClock {
            ride_ms,
            wall_ms,
            speed: Speed::One,
            playing: false,
        }
    }

    pub fn rate(&self) -> u64 {
        if self.playing { self.speed.factor() } else { 0 }
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    pub fn speed(&self) -> Speed {
        self.speed
    }

    pub fn wall_ms(&self) -> u64 {
        self.wall_ms
    }

    pub fn now(&self, wall_ms: u64) -> u64 {
        let passed = wall_ms.saturating_sub(self.wall_ms);
        self.ride_ms
            .saturating_add(passed.saturating_mul(self.rate()))
    }

    // why: ride time stands at `ride_ms` from `wall_ms` on, at the same rate.
    pub fn set(&mut self, ride_ms: u64, wall_ms: u64) {
        self.ride_ms = ride_ms;
        self.wall_ms = wall_ms;
    }

    pub fn play(&mut self, playing: bool, wall_ms: u64) {
        self.set(self.now(wall_ms), wall_ms);
        self.playing = playing;
    }

    pub fn set_speed(&mut self, speed: Speed, wall_ms: u64) {
        self.set(self.now(wall_ms), wall_ms);
        self.speed = speed;
    }

    // why: how long to sleep in real time for ride time to pass `ride`, rounded up so the wake never lands before the change it is for; frozen, nothing in the ride moves, so there is nothing to wake for.
    pub fn wall_wait(&self, ride: Duration) -> Option<Duration> {
        let rate = u128::from(self.rate());
        if rate == 0 {
            return None;
        }
        let ms = ride.as_millis().div_ceil(rate);
        Some(Duration::from_millis(u64::try_from(ms).unwrap_or(u64::MAX)))
    }
}
