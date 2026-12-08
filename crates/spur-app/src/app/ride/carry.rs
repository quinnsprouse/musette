use super::panel::{Free, SPOTS, Spot};
use crate::tokens;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    at_ms: u64,
    point: (f32, f32),
    speed: (f32, f32),
}

// why: the pill while it is held: where it was picked up, how large it is, where its top-left corner is on the screen now, and the spot it would land on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carry {
    pub(super) from: Spot,
    pub(super) glass: (f32, f32),
    pub(super) at: (f32, f32),
    pub(super) landing: Spot,
    pub(super) pace: Option<Pace>,
}

// why: the strip's window on its way to the row the pill was dropped in, as a spring sampled by its own clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settle {
    from_y: f32,
    to_y: f32,
    started_ms: u64,
    lasts_ms: u64,
}

fn resist(over: f32, room: f32) -> f32 {
    let give = tokens::EDGE_GIVE;
    let eased = (1.0 - 1.0 / (over * tokens::EDGE_PULL / give + 1.0)) * give;
    eased.min(room * tokens::EDGE_SHARE)
}

// why: free between the two ends, and past either a little give that runs out.
pub fn bounded(value: f32, least: f32, most: f32) -> f32 {
    let room = most - least;
    if value < least {
        least - resist(least - value, room)
    } else if value > most {
        most + resist(value - most, room)
    } else {
        value
    }
}

pub fn nearest(point: (f32, f32), free: Free) -> Spot {
    let far = |spot: Spot| {
        let (x, y) = free.rest(spot);
        (x - point.0).hypot(y - point.1)
    };
    SPOTS
        .into_iter()
        .min_by(|a, b| far(*a).total_cmp(&far(*b)))
        .unwrap_or(tokens_default())
}

fn tokens_default() -> Spot {
    super::panel::DEFAULT_SPOT
}

fn seconds(ms: u64) -> f32 {
    Duration::from_millis(ms).as_secs_f32()
}

impl Pace {
    pub(super) fn after(last: Option<Pace>, at_ms: u64, point: (f32, f32)) -> Pace {
        let still = Pace {
            at_ms,
            point,
            speed: (0.0, 0.0),
        };
        let Some(last) = last else {
            return still;
        };
        let passed = seconds(at_ms.saturating_sub(last.at_ms));
        if passed <= 0.0 {
            return Pace { point, ..last };
        }
        let fresh = tokens::PACE_FRESH;
        let blend =
            |now: f32, was: f32, before: f32| (now - was) / passed * fresh + before * (1.0 - fresh);
        Pace {
            speed: (
                blend(point.0, last.point.0, last.speed.0),
                blend(point.1, last.point.1, last.speed.1),
            ),
            ..still
        }
    }
}

impl Carry {
    pub fn from(&self) -> Spot {
        self.from
    }

    pub fn landing(&self) -> Spot {
        self.landing
    }

    pub fn glass(&self) -> (f32, f32) {
        self.glass
    }

    // why: where the pill lands when let go: the spot nearest to where a flick would carry it.
    pub(super) fn target(&self, free: Free, now_ms: u64) -> Spot {
        let moving = self
            .pace
            .filter(|pace| now_ms.saturating_sub(pace.at_ms) < tokens::STILL_MS);
        let (speed_x, speed_y) = moving.map_or((0.0, 0.0), |pace| pace.speed);
        let thrown = (
            self.at.0 + speed_x * tokens::THROW_S,
            self.at.1 + speed_y * tokens::THROW_S,
        );
        nearest(thrown, free)
    }
}

impl Settle {
    pub(super) fn new(from_y: f32, to_y: f32, started_ms: u64) -> Settle {
        let far = (to_y - from_y).abs();
        let lasts = if far <= tokens::SETTLE_REST {
            0.0
        } else {
            tokens::SETTLE.settling_duration(tokens::SETTLE_REST / far)
        };
        Settle {
            from_y,
            to_y,
            started_ms,
            lasts_ms: Duration::try_from_secs_f32(lasts)
                .ok()
                .and_then(|lasts| u64::try_from(lasts.as_millis()).ok())
                .unwrap_or(0),
        }
    }

    // why: the window's top edge at this moment, and whether it has arrived.
    pub fn at(&self, now_ms: u64) -> (f32, bool) {
        let passed = now_ms.saturating_sub(self.started_ms);
        if passed >= self.lasts_ms {
            return (self.to_y, true);
        }
        let (y, _speed) = tokens::SETTLE.sample(self.from_y, 0.0, self.to_y, seconds(passed));
        (y, false)
    }
}
