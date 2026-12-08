use spur_core::sensor::{
    CrankData, DecodeError, MachineStatus, csc, cycling_power, heart_rate, indoor_bike,
    machine_status,
};
use spur_platform::sensors::characteristic::{
    CSC_MEASUREMENT, CYCLING_POWER_MEASUREMENT, FITNESS_MACHINE_STATUS, HEART_RATE_MEASUREMENT,
    INDOOR_BIKE_DATA,
};

// why: what one Bluetooth packet says, before the source rule picks which device feeds each number. Crank data is raw because cadence comes from two packets in a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    Power(u32),
    HeartRate(u32),
    Cadence(u32),
    Crank(CrankData),
    Target(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Untranslated {
    Malformed(DecodeError),
    // why: a characteristic Musette subscribes to none of; it is not counted as malformed.
    Unknown(u16),
}

// why: a trainer reports a negative figure while freewheeling backwards or settling; on the pill that is no power, not an error.
fn watts(value: i16) -> u32 {
    u32::try_from(value).unwrap_or(0)
}

// why: a strap off the skin, or a trainer with no strap paired, sends 0; that is no reading, not a heart rate of 0.
fn beats(value: u32) -> Option<Offer> {
    (value > 0).then_some(Offer::HeartRate(value))
}

// why: the plain decoders in spur-core, chosen by characteristic; at most three offers come from one packet.
pub fn translate(characteristic: u16, bytes: &[u8]) -> Result<Vec<Offer>, Untranslated> {
    let mut offers = Vec::new();
    match characteristic {
        CYCLING_POWER_MEASUREMENT => {
            let power = cycling_power(bytes).map_err(Untranslated::Malformed)?;
            offers.push(Offer::Power(watts(power.watts)));
            offers.extend(power.crank.map(Offer::Crank));
        }
        INDOOR_BIKE_DATA => {
            let bike = indoor_bike(bytes).map_err(Untranslated::Malformed)?;
            offers.extend(bike.watts.map(|value| Offer::Power(watts(value))));
            offers.extend(bike.cadence_rpm().map(|rpm| Offer::Cadence(u32::from(rpm))));
            offers.extend(bike.heart_rate.and_then(|bpm| beats(u32::from(bpm))));
        }
        HEART_RATE_MEASUREMENT => {
            let bpm = heart_rate(bytes).map_err(Untranslated::Malformed)?;
            offers.extend(beats(u32::from(bpm)));
        }
        CSC_MEASUREMENT => {
            let measured = csc(bytes).map_err(Untranslated::Malformed)?;
            offers.extend(measured.crank.map(Offer::Crank));
        }
        FITNESS_MACHINE_STATUS => {
            if let MachineStatus::TargetPowerChanged(target) =
                machine_status(bytes).map_err(Untranslated::Malformed)?
            {
                offers.push(Offer::Target(watts(target)));
            }
        }
        other => return Err(Untranslated::Unknown(other)),
    }
    Ok(offers)
}
