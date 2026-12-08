pub const MIN_HEART_RATE: u32 = 30;
pub const MAX_HEART_RATE: u32 = 250;

pub const MAX_HEART_RATE_FLOOR_PERCENTS: [u32; 4] = [60, 70, 80, 90];
// why: provisional; no source fixed these for threshold heart rate, so they wait for the owner's call.
pub const PROVISIONAL_THRESHOLD_FLOOR_PERCENTS: [u32; 4] = [85, 90, 95, 100];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HrZone {
    Z1,
    Z2,
    Z3,
    Z4,
    Z5,
}

impl HrZone {
    pub const ALL: [HrZone; 5] = [HrZone::Z1, HrZone::Z2, HrZone::Z3, HrZone::Z4, HrZone::Z5];

    pub fn name(self) -> &'static str {
        match self {
            HrZone::Z1 => "Easy",
            HrZone::Z2 => "Steady",
            HrZone::Z3 => "Brisk",
            HrZone::Z4 => "Hard",
            HrZone::Z5 => "All out",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            HrZone::Z1 => "Z1",
            HrZone::Z2 => "Z2",
            HrZone::Z3 => "Z3",
            HrZone::Z4 => "Z4",
            HrZone::Z5 => "Z5",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HrZoneError {
    OutOfRange,
    NotRising,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BpmRange {
    pub low: u32,
    pub high: Option<u32>,
}

// why: the floors of Z2 to Z5; Z1 is whatever sits below Z2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HrZones {
    floors: [u32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HrScheme {
    MaxHeartRate(u32),
    Threshold(u32),
    Custom([u32; 4]),
}

impl HrScheme {
    pub fn zones(self) -> Result<HrZones, HrZoneError> {
        match self {
            HrScheme::MaxHeartRate(max) => HrZones::from_max(max),
            HrScheme::Threshold(threshold) => HrZones::from_threshold(threshold),
            HrScheme::Custom(floors) => HrZones::custom(floors),
        }
    }
}

fn share(bpm: u32, percent: u32) -> u32 {
    let product = bpm.saturating_mul(percent);
    product.saturating_mul(2).saturating_add(100) / 200
}

fn in_range(bpm: u32) -> bool {
    (MIN_HEART_RATE..=MAX_HEART_RATE).contains(&bpm)
}

impl HrZones {
    pub fn from_max(max: u32) -> Result<HrZones, HrZoneError> {
        HrZones::from_percents(max, MAX_HEART_RATE_FLOOR_PERCENTS)
    }

    pub fn from_threshold(threshold: u32) -> Result<HrZones, HrZoneError> {
        HrZones::from_percents(threshold, PROVISIONAL_THRESHOLD_FLOOR_PERCENTS)
    }

    fn from_percents(bpm: u32, percents: [u32; 4]) -> Result<HrZones, HrZoneError> {
        if !in_range(bpm) {
            return Err(HrZoneError::OutOfRange);
        }
        HrZones::custom(percents.map(|percent| share(bpm, percent)))
    }

    pub fn custom(floors: [u32; 4]) -> Result<HrZones, HrZoneError> {
        if !floors.iter().all(|floor| in_range(*floor)) {
            return Err(HrZoneError::OutOfRange);
        }
        if !floors.windows(2).all(|pair| pair.first() < pair.last()) {
            return Err(HrZoneError::NotRising);
        }
        Ok(HrZones { floors })
    }

    pub fn floors(self) -> [u32; 4] {
        self.floors
    }

    pub fn zone(self, bpm: u32) -> HrZone {
        let above = self.floors.iter().filter(|floor| bpm >= **floor).count();
        HrZone::ALL.get(above).copied().unwrap_or(HrZone::Z5)
    }

    pub fn floor(self, zone: HrZone) -> u32 {
        let [z2, z3, z4, z5] = self.floors;
        match zone {
            HrZone::Z1 => 0,
            HrZone::Z2 => z2,
            HrZone::Z3 => z3,
            HrZone::Z4 => z4,
            HrZone::Z5 => z5,
        }
    }

    pub fn range(self, zone: HrZone) -> BpmRange {
        let next = match zone {
            HrZone::Z1 => Some(HrZone::Z2),
            HrZone::Z2 => Some(HrZone::Z3),
            HrZone::Z3 => Some(HrZone::Z4),
            HrZone::Z4 => Some(HrZone::Z5),
            HrZone::Z5 => None,
        };
        BpmRange {
            low: self.floor(zone),
            high: next.map(|next| self.floor(next).saturating_sub(1)),
        }
    }
}
