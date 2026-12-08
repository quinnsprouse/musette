use super::DecodeError;
use super::reader::{Reader, flag};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrankData {
    pub revolutions: u16,
    // why: units of 1/1024 s, wrapping every 64 s, as both the power and the speed-and-cadence services send it.
    pub event_time: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WheelData {
    pub revolutions: u32,
    // why: units of 1/1024 s in the speed-and-cadence service; the power service sends 1/2048 s and is not returned.
    pub event_time: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CyclingPower {
    pub watts: i16,
    pub crank: Option<CrankData>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CscMeasurement {
    pub wheel: Option<WheelData>,
    pub crank: Option<CrankData>,
}

const HR_VALUE_U16: u8 = 0;

const CP_BALANCE: u8 = 0;
const CP_TORQUE: u8 = 2;
const CP_WHEEL: u8 = 4;
const CP_CRANK: u8 = 5;
const CP_EXTREME_FORCE: u8 = 6;
const CP_EXTREME_TORQUE: u8 = 7;
const CP_EXTREME_ANGLES: u8 = 8;
const CP_TOP_DEAD_SPOT: u8 = 9;
const CP_BOTTOM_DEAD_SPOT: u8 = 10;
const CP_ENERGY: u8 = 11;

// why: the optional fields after crank data, in the order and widths the Cycling Power Measurement specification lays them out.
const CP_TAIL: [(u8, usize); 6] = [
    (CP_EXTREME_FORCE, 4),
    (CP_EXTREME_TORQUE, 4),
    (CP_EXTREME_ANGLES, 3),
    (CP_TOP_DEAD_SPOT, 2),
    (CP_BOTTOM_DEAD_SPOT, 2),
    (CP_ENERGY, 2),
];

const CSC_WHEEL: u8 = 0;
const CSC_CRANK: u8 = 1;

pub fn heart_rate(bytes: &[u8]) -> Result<u16, DecodeError> {
    let mut reader = Reader::new(bytes)?;
    let flags = reader.u8()?;
    if flag(u16::from(flags), HR_VALUE_U16) {
        reader.u16()
    } else {
        reader.u8().map(u16::from)
    }
}

pub fn cycling_power(bytes: &[u8]) -> Result<CyclingPower, DecodeError> {
    let mut reader = Reader::new(bytes)?;
    let flags = reader.u16()?;
    let watts = reader.i16()?;
    if flag(flags, CP_BALANCE) {
        reader.skip(1)?;
    }
    if flag(flags, CP_TORQUE) {
        reader.skip(2)?;
    }
    if flag(flags, CP_WHEEL) {
        reader.skip(6)?;
    }
    let crank = if flag(flags, CP_CRANK) {
        Some(crank_data(&mut reader)?)
    } else {
        None
    };
    for (bit, width) in CP_TAIL {
        if flag(flags, bit) {
            reader.skip(width)?;
        }
    }
    Ok(CyclingPower { watts, crank })
}

pub fn csc(bytes: &[u8]) -> Result<CscMeasurement, DecodeError> {
    let mut reader = Reader::new(bytes)?;
    let flags = u16::from(reader.u8()?);
    let wheel = if flag(flags, CSC_WHEEL) {
        Some(WheelData {
            revolutions: reader.u32()?,
            event_time: reader.u16()?,
        })
    } else {
        None
    };
    let crank = if flag(flags, CSC_CRANK) {
        Some(crank_data(&mut reader)?)
    } else {
        None
    };
    Ok(CscMeasurement { wheel, crank })
}

fn crank_data(reader: &mut Reader<'_>) -> Result<CrankData, DecodeError> {
    Ok(CrankData {
        revolutions: reader.u16()?,
        event_time: reader.u16()?,
    })
}
