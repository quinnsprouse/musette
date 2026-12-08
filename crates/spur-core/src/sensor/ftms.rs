use super::DecodeError;
use super::reader::{Reader, flag};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndoorBike {
    pub watts: Option<i16>,
    // why: the trainer sends cadence in half revolutions per minute; `cadence_rpm` rounds it down.
    pub cadence_half_rpm: Option<u16>,
    pub heart_rate: Option<u8>,
}

impl IndoorBike {
    pub fn cadence_rpm(self) -> Option<u16> {
        self.cadence_half_rpm.map(|half| half / 2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopKind {
    Stop,
    Pause,
    Other(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MachineStatus {
    Reset,
    StoppedByUser(StopKind),
    StoppedBySafetyKey,
    StartedOrResumed,
    TargetPowerChanged(i16),
    ControlPermissionLost,
    Other(u8),
}

// why: bit 0 is "more data"; when it is CLEAR, instantaneous speed is present.
const MORE_DATA: u8 = 0;
const AVERAGE_SPEED: u8 = 1;
const CADENCE: u8 = 2;
const AVERAGE_CADENCE: u8 = 3;
const TOTAL_DISTANCE: u8 = 4;
const RESISTANCE: u8 = 5;
const POWER: u8 = 6;
const AVERAGE_POWER: u8 = 7;
const EXPENDED_ENERGY: u8 = 8;
const HEART_RATE: u8 = 9;
const METABOLIC_EQUIVALENT: u8 = 10;
const ELAPSED_TIME: u8 = 11;
const REMAINING_TIME: u8 = 12;

// why: widths from the Indoor Bike Data specification; energy is total (2), per hour (2) and per minute (1).
const DISTANCE_WIDTH: usize = 3;
const ENERGY_WIDTH: usize = 5;

const OP_RESET: u8 = 0x01;
const OP_STOPPED_BY_USER: u8 = 0x02;
const OP_SAFETY_KEY: u8 = 0x03;
const OP_STARTED: u8 = 0x04;
const OP_TARGET_POWER: u8 = 0x08;
const OP_PERMISSION_LOST: u8 = 0xFF;
const STOP_PARAM_STOP: u8 = 0x01;
const STOP_PARAM_PAUSE: u8 = 0x02;

pub fn indoor_bike(bytes: &[u8]) -> Result<IndoorBike, DecodeError> {
    let mut reader = Reader::new(bytes)?;
    let flags = reader.u16()?;
    let mut data = IndoorBike::default();
    if !flag(flags, MORE_DATA) {
        reader.skip(2)?;
    }
    skip_if(&mut reader, flags, AVERAGE_SPEED, 2)?;
    if flag(flags, CADENCE) {
        data.cadence_half_rpm = Some(reader.u16()?);
    }
    skip_if(&mut reader, flags, AVERAGE_CADENCE, 2)?;
    skip_if(&mut reader, flags, TOTAL_DISTANCE, DISTANCE_WIDTH)?;
    skip_if(&mut reader, flags, RESISTANCE, 2)?;
    if flag(flags, POWER) {
        data.watts = Some(reader.i16()?);
    }
    skip_if(&mut reader, flags, AVERAGE_POWER, 2)?;
    skip_if(&mut reader, flags, EXPENDED_ENERGY, ENERGY_WIDTH)?;
    if flag(flags, HEART_RATE) {
        data.heart_rate = Some(reader.u8()?);
    }
    skip_if(&mut reader, flags, METABOLIC_EQUIVALENT, 1)?;
    skip_if(&mut reader, flags, ELAPSED_TIME, 2)?;
    skip_if(&mut reader, flags, REMAINING_TIME, 2)?;
    Ok(data)
}

fn skip_if(reader: &mut Reader<'_>, flags: u16, bit: u8, width: usize) -> Result<(), DecodeError> {
    if flag(flags, bit) {
        reader.skip(width)?;
    }
    Ok(())
}

pub fn machine_status(bytes: &[u8]) -> Result<MachineStatus, DecodeError> {
    let mut reader = Reader::new(bytes)?;
    let status = match reader.u8()? {
        OP_RESET => MachineStatus::Reset,
        OP_STOPPED_BY_USER => MachineStatus::StoppedByUser(match reader.u8()? {
            STOP_PARAM_STOP => StopKind::Stop,
            STOP_PARAM_PAUSE => StopKind::Pause,
            other => StopKind::Other(other),
        }),
        OP_SAFETY_KEY => MachineStatus::StoppedBySafetyKey,
        OP_STARTED => MachineStatus::StartedOrResumed,
        OP_TARGET_POWER => MachineStatus::TargetPowerChanged(reader.i16()?),
        OP_PERMISSION_LOST => MachineStatus::ControlPermissionLost,
        other => MachineStatus::Other(other),
    };
    Ok(status)
}
