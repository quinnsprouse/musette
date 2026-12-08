mod heart;
mod power;

pub use heart::{
    BpmRange, HrScheme, HrZone, HrZoneError, HrZones, MAX_HEART_RATE,
    MAX_HEART_RATE_FLOOR_PERCENTS, MIN_HEART_RATE, PROVISIONAL_THRESHOLD_FLOOR_PERCENTS,
};
pub use power::{DEFAULT_FTP, Ftp, MAX_FTP, MIN_FTP, PowerZone, WattRange};

// why: what picks the icon; warm-up and cool-down keep their own, every other block takes its target's zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Effort {
    Zone(PowerZone),
    WarmUp,
    CoolDown,
}

impl Effort {
    pub fn name(self) -> &'static str {
        match self {
            Effort::Zone(zone) => zone.name(),
            Effort::WarmUp => "Warm-up",
            Effort::CoolDown => "Cool-down",
        }
    }
}
