mod bar;
mod clock;
mod config;
mod course;
mod effort;
mod erg;
mod event;
mod learn;
mod next;
mod presence;
mod render;
mod rules;
mod sensors;
mod snapshot;
mod stop;
mod totals;

pub use clock::Certainty;
pub use config::{
    Config, HoldFrom, PROVISIONAL_EARLY_MARGIN_MS, PROVISIONAL_STOP_HOLD_AFTER_MS,
    PROVISIONAL_STOP_WATTS, PowerShown, Restart, Rounding, StopRule,
};
pub use effort::EFFORT_SETTLE_MS;
pub use erg::ERG_FRESH_MS;
pub use event::{BarRequest, Event, LogLine, OverlayRequest, PerSensor, RiderAction, Sensor, Trim};
pub use presence::Presence;
pub use rules::{
    BAR_AFTER_START_MS, BAR_BEFORE_END_MS, CONNECTED_MS, EARLY_QUIT_MS, FINISH_BAR_MS,
    FREE_RIDE_AFTER_MS, LEARN_GUARD_MS, LEARN_SETTLE_MS, LONG_BLOCK_INVERT_MS, NUDGE_AFTER_MS,
    NUDGE_OFF_PERMILLE, PEEK_MS, SHORT_BLOCK_INVERT_MS, SPLIT_WINDOW_MS,
    TARGET_NOTICE_TOLERANCE_WATTS,
};
pub use sensors::{FRESH_MS, HELD_MS, MAX_POWER_SAMPLES, POWER_MEMORY_MS, Shown, THREE_SECOND_MS};
pub use snapshot::{
    Bar, BarOpen, BarShut, Finished, FreeRide, NextBlock, Nudge, NudgeDirection, NumbersOnly,
    Phase, Snapshot, TargetView, WorkoutView,
};
pub use totals::{MAX_GAP_MS, Summary};

use crate::workout::Plan;
use crate::zone::{FtpLearner, PowerZone};
use clock::{Clock, Hold};
use effort::EffortTracker;
use sensors::{Channel, PowerChannel};
use stop::StopTracker;
use totals::Totals;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Stage {
    Before { clock: Option<Clock> },
    Workout(Clock),
    Done { at_ms: u64, summary: Summary },
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ZwiftLink {
    Never,
    Connected,
    Lost,
}

// why: how long the rider's ask lasts. A close lasts while the overlay shows the same thing it showed when they asked: this block, the finish, or the time outside a workout. An open in a workout is the rider keeping the bar, so it lasts the whole workout, through every block, until they close it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BarScope {
    Workout,
    Block(usize),
    Finish,
    Elsewhere,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BarOverride {
    open: bool,
    scope: BarScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ride {
    config: Config,
    learner: FtpLearner,
    plan: Plan,
    stage: Stage,
    last_erg: Option<(u64, u32)>,
    power: PowerChannel,
    heart_rate: Channel,
    cadence: Channel,
    stop: StopTracker,
    ride_totals: Totals,
    workout_totals: Totals,
    effort: EffortTracker,
    moving_since: Option<u64>,
    skipped: usize,
    bar: Option<BarOverride>,
    zwift: ZwiftLink,
    // why: when Zwift was found while the pill said only that it was looking; the pill says so for a moment before it goes on.
    found_at: Option<u64>,
    presence: Presence,
    // why: until when a launch keeps the pill in view with Zwift closed.
    peek_until: Option<u64>,
}

impl Ride {
    pub fn new(config: Config) -> Ride {
        Ride {
            config,
            learner: FtpLearner::default(),
            plan: Plan::None,
            stage: Stage::Before { clock: None },
            power: PowerChannel::default(),
            last_erg: None,
            heart_rate: Channel::default(),
            cadence: Channel::default(),
            stop: StopTracker::default(),
            ride_totals: Totals::default(),
            workout_totals: Totals::default(),
            effort: EffortTracker::default(),
            moving_since: None,
            skipped: 0,
            bar: None,
            zwift: ZwiftLink::Never,
            found_at: None,
            presence: Presence::Following,
            peek_until: None,
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn set_config(&mut self, config: Config) {
        self.config = config;
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    pub fn apply(&mut self, event: Event) {
        self.advance(event.at_ms());
        self.observe_erg(&event);
        match event {
            Event::Reading {
                sensor,
                value,
                at_ms,
            } => self.reading(sensor, value, at_ms),
            Event::SensorDropped { sensor, at_ms } => self.drop_out(sensor, at_ms),
            Event::PlanChosen { plan, at_ms } => self.choose(plan, at_ms),
            Event::PlanCleared { .. } => self.clear_plan(),
            Event::Rider { action, at_ms } => self.rider(action, at_ms),
            Event::Log {
                line,
                stamp_s,
                arrived_ms,
            } => self.log(line, stamp_s.saturating_mul(1_000), arrived_ms),
            Event::TrainerTarget { watts, at_ms } => self.check_target(watts, at_ms),
            Event::ZwiftConnected { at_ms } => self.connect(at_ms),
            Event::ZwiftDisconnected { .. } => {
                if self.zwift == ZwiftLink::Connected {
                    self.zwift = ZwiftLink::Lost;
                    self.follow_zwift();
                }
            }
            Event::Bar { request, at_ms } => self.ask_bar(request, at_ms),
            Event::Overlay { request, at_ms } => self.ask_overlay(request, at_ms),
        }
    }

    // why: Zwift is found. Only a pill that was saying it was looking says it has found it; one already showing numbers goes on showing them.
    fn connect(&mut self, at: u64) {
        if self.looking() {
            self.found_at = Some(at);
        }
        if self.zwift != ZwiftLink::Connected {
            self.follow_zwift();
        }
        self.zwift = ZwiftLink::Connected;
    }

    pub fn snapshot(&self, now_ms: u64) -> Snapshot {
        let mut ride = self.clone();
        ride.advance(now_ms);
        ride.render(now_ms)
    }

    fn stop_hold(&self, now: u64) -> Option<Hold> {
        let Stage::Workout(clock) = &self.stage else {
            return None;
        };
        if clock.paused_from().is_some() {
            return None;
        }
        self.config.stop.and_then(|rule| self.stop.hold(&rule, now))
    }

    fn elapsed(&self, clock: &Clock, now: u64) -> u64 {
        clock.elapsed(now, self.stop_hold(now))
    }

    // why: every change that time alone causes is applied here, both before an event and inside `snapshot`, so the two never disagree.
    fn advance(&mut self, now: u64) {
        self.effort.settle(now);
        if let (Stage::Workout(clock), Some(rule)) = (&mut self.stage, self.config.stop)
            && clock.paused_from().is_none()
            && let Some(hold) = self.stop.ended(&rule, now)
        {
            clock.fold(hold);
        }
        self.finish_if_over(now);
        if let Stage::Done { at_ms, .. } = self.stage
            && self.free_ride_due(at_ms).is_some_and(|due| now >= due)
            && self
                .power
                .shown(now, self.config.power_shown)
                .value()
                .is_some()
        {
            self.stage = Stage::Free;
        }
    }

    fn free_ride_due(&self, finished_at: u64) -> Option<u64> {
        self.moving_since
            .map(|since| since.max(finished_at).saturating_add(FREE_RIDE_AFTER_MS))
    }

    fn reading(&mut self, sensor: Sensor, value: u32, at: u64) {
        let moving_above = self.config.moving_above_watts();
        self.ride_totals.reading(sensor, at, value, moving_above);
        if let Stage::Workout(_) = self.stage {
            self.workout_totals.reading(sensor, at, value, moving_above);
        }
        match sensor {
            Sensor::Power => self.power_reading(value, at),
            Sensor::HeartRate => self.heart_rate.record(at, value),
            Sensor::Cadence => self.cadence.record(at, value),
        }
    }

    fn power_reading(&mut self, watts: u32, at: u64) {
        self.power.record(at, watts);
        if watts > self.config.moving_above_watts() {
            self.moving_since.get_or_insert(at);
        } else {
            self.moving_since = None;
        }
        if let Some(sample) = self.power.latest() {
            let zone = PowerZone::for_watts(sample.three_second, self.ftp());
            self.effort.observe(zone, at);
        }
        let Stage::Workout(clock) = &mut self.stage else {
            return;
        };
        if clock.paused_from().is_some() {
            return;
        }
        if let Some(rule) = self.config.stop
            && let Some(hold) = self.stop.reading(&rule, watts, at)
        {
            clock.fold(hold);
        }
        self.learn_reading(watts, at);
    }

    fn drop_out(&mut self, sensor: Sensor, at: u64) {
        self.ride_totals.drop_out(sensor);
        self.workout_totals.drop_out(sensor);
        match sensor {
            Sensor::Power => self.power.channel.drop_out(at),
            Sensor::HeartRate => self.heart_rate.drop_out(at),
            Sensor::Cadence => self.cadence.drop_out(at),
        }
    }
}
