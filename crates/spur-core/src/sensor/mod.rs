mod cadence;
mod cycling;
mod ftms;
mod reader;

pub use cadence::{CadenceMeter, CadenceUpdate, MAX_RPM};
pub use cycling::{
    CrankData, CscMeasurement, CyclingPower, WheelData, csc, cycling_power, heart_rate,
};
pub use ftms::{IndoorBike, MachineStatus, StopKind, indoor_bike, machine_status};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    Empty,
    // why: `needed` is the length the flags promised up to the field that ran out, so a log of rejects shows which field a device left off.
    Short { needed: usize, len: usize },
}
