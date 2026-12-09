use super::act::{Act, OFF_TARGET_WATTS};
use crate::app::ride::overlay::Overlay;
use crate::app::ride::replay::LOG_LATE_S;
use spur_core::ride::{Event, LogLine, Phase};

// why: what Zwift is doing in the bench's ride, which decides what the Zwift row offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zwift {
    Riding,
    Paused,
    Gone,
}

pub fn zwift(phase: &Phase) -> Zwift {
    match phase {
        Phase::Paused(_) => Zwift::Paused,
        Phase::WaitingForZwift | Phase::Reconnecting => Zwift::Gone,
        Phase::Connected
        | Phase::Workout(_)
        | Phase::NumbersOnly(_)
        | Phase::Finished(_)
        | Phase::FreeRide(_) => Zwift::Riding,
    }
}

fn log(line: LogLine, at_ms: u64) -> Event {
    Event::Log {
        line,
        stamp_s: (at_ms / 1_000).saturating_sub(u64::from(LOG_LATE_S)),
        arrived_ms: at_ms,
    }
}

// why: a poke is one made-up event, stamped on the bench's clock, through the overlay's own `apply`.
pub fn poke(o: &Overlay, act: Act, at_ms: u64) -> Option<Event> {
    let snapshot = o.snapshot();
    let gone = zwift(&snapshot.phase);
    match act {
        Act::Mute(sensor) => o
            .bench()
            .filter(|bench| bench.is_muted(sensor))
            .map(|_| Event::SensorDropped { sensor, at_ms }),
        Act::ZwiftMenu => Some(log(
            match gone {
                Zwift::Paused => LogLine::ResumeRequested,
                Zwift::Riding | Zwift::Gone => LogLine::PauseRequested,
            },
            at_ms,
        )),
        Act::Skip => Some(log(LogLine::Skip, at_ms)),
        Act::OffTarget => {
            let planned = snapshot.workout().and_then(|view| view.target);
            let watts = planned.map_or(0, |target| target.now_watts);
            Some(Event::TrainerTarget {
                watts: watts.saturating_add(OFF_TARGET_WATTS),
                at_ms,
            })
        }
        Act::ZwiftQuits => Some(match gone {
            Zwift::Gone => Event::ZwiftConnected { at_ms },
            Zwift::Riding | Zwift::Paused => Event::ZwiftDisconnected { at_ms },
        }),
        Act::Play
        | Act::Speed(_)
        | Act::Seek(_)
        | Act::Step(_)
        | Act::Moment(_)
        | Act::Workout(_)
        | Act::Bar
        | Act::Hide
        | Act::Spot(_)
        | Act::Motion(_)
        | Act::ShowTuning => None,
    }
}
