use crate::workout::Plan;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sensor {
    Power,
    HeartRate,
    Cadence,
}

// why: one value for each number the pill shows, so nothing matches on the sensor by hand twice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PerSensor<T> {
    pub power: T,
    pub heart_rate: T,
    pub cadence: T,
}

impl<T> PerSensor<T> {
    pub fn get(&self, sensor: Sensor) -> &T {
        match sensor {
            Sensor::Power => &self.power,
            Sensor::HeartRate => &self.heart_rate,
            Sensor::Cadence => &self.cadence,
        }
    }

    pub fn get_mut(&mut self, sensor: Sensor) -> &mut T {
        match sensor {
            Sensor::Power => &mut self.power,
            Sensor::HeartRate => &mut self.heart_rate,
            Sensor::Cadence => &mut self.cadence,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trim {
    Ahead,
    Behind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RiderAction {
    Start,
    NextBlock,
    PreviousBlock,
    Trim(Trim),
    Confirm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LogLine {
    WorkoutStarted,
    Split { number: u32 },
    Skip,
    PauseRequested,
    ResumeRequested,
    WorkoutFinished,
    TargetSet { watts: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BarRequest {
    Open,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OverlayRequest {
    Hide,
    Show,
    // why: not the rider's choice of either: the app was opened, and the pill shows itself for a moment.
    Peek,
}

// why: every time is milliseconds on the one wall clock the caller passes in; a log line's own stamp is whole seconds on that clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Reading {
        sensor: Sensor,
        value: u32,
        at_ms: u64,
    },
    SensorDropped {
        sensor: Sensor,
        at_ms: u64,
    },
    PlanChosen {
        plan: Plan,
        at_ms: u64,
    },
    PlanCleared {
        at_ms: u64,
    },
    Rider {
        action: RiderAction,
        at_ms: u64,
    },
    Log {
        line: LogLine,
        stamp_s: u64,
        arrived_ms: u64,
    },
    TrainerTarget {
        watts: u32,
        at_ms: u64,
    },
    ZwiftConnected {
        at_ms: u64,
    },
    ZwiftDisconnected {
        at_ms: u64,
    },
    Bar {
        request: BarRequest,
        at_ms: u64,
    },
    Overlay {
        request: OverlayRequest,
        at_ms: u64,
    },
}

impl Event {
    pub fn at_ms(&self) -> u64 {
        match self {
            Event::Reading { at_ms, .. }
            | Event::SensorDropped { at_ms, .. }
            | Event::PlanChosen { at_ms, .. }
            | Event::PlanCleared { at_ms }
            | Event::Rider { at_ms, .. }
            | Event::TrainerTarget { at_ms, .. }
            | Event::ZwiftConnected { at_ms }
            | Event::ZwiftDisconnected { at_ms }
            | Event::Bar { at_ms, .. }
            | Event::Overlay { at_ms, .. } => *at_ms,
            Event::Log { arrived_ms, .. } => *arrived_ms,
        }
    }
}
