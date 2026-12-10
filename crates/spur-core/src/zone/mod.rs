mod heart;
mod learn;
mod power;

pub use heart::{
    BpmRange, HrScheme, HrZone, HrZoneError, HrZones, MAX_HEART_RATE,
    MAX_HEART_RATE_FLOOR_PERCENTS, MIN_HEART_RATE, PROVISIONAL_THRESHOLD_FLOOR_PERCENTS,
};
pub use learn::{
    FtpLearner, MAX_BLOCK_READINGS, MAX_FTP_TARGETS, MIN_BLOCK_READINGS, MIN_SAMPLE_PERMILLE,
    NUDGED_AFTER, OUTLIER_PERMILLE, SAMPLE_SLACK_TENTHS, TRUSTED_SAMPLES,
};
pub use power::{DEFAULT_FTP, Ftp, MAX_FTP, MIN_FTP, PowerZone, TARGET_STEP_WATTS, WattRange};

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
