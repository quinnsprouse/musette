pub const MIN_FTP: u32 = 50;
pub const MAX_FTP: u32 = 1_000;
pub const DEFAULT_FTP: u32 = 200;
pub const TARGET_STEP_WATTS: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ftp(u32);

impl Ftp {
    pub fn new(watts: u32) -> Option<Ftp> {
        (MIN_FTP..=MAX_FTP).contains(&watts).then_some(Ftp(watts))
    }

    pub fn watts(self) -> u32 {
        self.0
    }

    // why: the one rounding rule every zone question goes through: a whole percent, half up.
    pub fn percent_of(self, watts: u32) -> u32 {
        let ftp = u64::from(self.0);
        let twice = u64::from(watts).saturating_mul(200).saturating_add(ftp);
        let percent = twice.checked_div(ftp.saturating_mul(2)).unwrap_or(0);
        u32::try_from(percent).unwrap_or(u32::MAX)
    }

    // why: a share of FTP in thousandths, to whole watts, half up.
    pub fn watts_at(self, permille: u32) -> u32 {
        let product = u64::from(self.0).saturating_mul(u64::from(permille));
        let watts = product.saturating_mul(2).saturating_add(1_000) / 2_000;
        u32::try_from(watts).unwrap_or(u32::MAX)
    }
}

impl Ftp {
    // why: a workout's target for a share of FTP in thousandths. Zwift sets targets in steps of 5 W, seen with Zwift 1.126 where shares of 50, 60, 70 and 75 percent gave 105, 125, 145 and 155 W, which no FTP gives to the watt. The nearest step, half up.
    pub fn target_at(self, permille: u32) -> u32 {
        let step = u64::from(TARGET_STEP_WATTS);
        let product = u64::from(self.0).saturating_mul(u64::from(permille));
        let half = step.saturating_mul(500);
        let steps = product
            .saturating_add(half)
            .checked_div(step.saturating_mul(1_000))
            .unwrap_or(0);
        u32::try_from(steps.saturating_mul(step)).unwrap_or(u32::MAX)
    }
}

impl Default for Ftp {
    fn default() -> Ftp {
        Ftp(DEFAULT_FTP)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PowerZone {
    Recovery,
    Endurance,
    Tempo,
    SweetSpot,
    Threshold,
    Vo2Max,
    Anaerobic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WattRange {
    pub low: u32,
    pub high: Option<u32>,
}

impl WattRange {
    pub fn contains(self, watts: u32) -> bool {
        watts >= self.low && self.high.is_none_or(|high| watts <= high)
    }
}

impl PowerZone {
    pub const ALL: [PowerZone; 7] = [
        PowerZone::Recovery,
        PowerZone::Endurance,
        PowerZone::Tempo,
        PowerZone::SweetSpot,
        PowerZone::Threshold,
        PowerZone::Vo2Max,
        PowerZone::Anaerobic,
    ];

    pub fn name(self) -> &'static str {
        match self {
            PowerZone::Recovery => "Recovery",
            PowerZone::Endurance => "Endurance",
            PowerZone::Tempo => "Tempo",
            PowerZone::SweetSpot => "Sweet spot",
            PowerZone::Threshold => "Threshold",
            PowerZone::Vo2Max => "VO2 max",
            PowerZone::Anaerobic => "Anaerobic",
        }
    }

    pub fn bottom_percent(self) -> u32 {
        match self {
            PowerZone::Recovery => 0,
            PowerZone::Endurance => 56,
            PowerZone::Tempo => 76,
            PowerZone::SweetSpot => 88,
            PowerZone::Threshold => 95,
            PowerZone::Vo2Max => 106,
            PowerZone::Anaerobic => 121,
        }
    }

    pub fn top_percent(self) -> Option<u32> {
        match self {
            PowerZone::Recovery => Some(55),
            PowerZone::Endurance => Some(75),
            PowerZone::Tempo => Some(87),
            PowerZone::SweetSpot => Some(94),
            PowerZone::Threshold => Some(105),
            PowerZone::Vo2Max => Some(120),
            PowerZone::Anaerobic => None,
        }
    }

    pub fn for_percent(percent: u32) -> PowerZone {
        PowerZone::ALL
            .into_iter()
            .find(|zone| zone.top_percent().is_none_or(|top| percent <= top))
            .unwrap_or(PowerZone::Anaerobic)
    }

    pub fn for_watts(watts: u32, ftp: Ftp) -> PowerZone {
        PowerZone::for_percent(ftp.percent_of(watts))
    }

    pub fn for_permille(permille: u32) -> PowerZone {
        PowerZone::for_percent(permille.saturating_add(5) / 10)
    }

    // why: derived from the same half-up rule as `for_watts`, so a watt sits in exactly one range.
    pub fn watts(self, ftp: Ftp) -> WattRange {
        let ftp = u64::from(ftp.watts());
        let low = match self.bottom_percent() {
            0 => 0,
            bottom => {
                let edge = u64::from(bottom)
                    .saturating_mul(2)
                    .saturating_sub(1)
                    .saturating_mul(ftp);
                edge.saturating_add(199) / 200
            }
        };
        let high = self.top_percent().map(|top| {
            let edge = u64::from(top)
                .saturating_mul(2)
                .saturating_add(1)
                .saturating_mul(ftp);
            edge.saturating_sub(1) / 200
        });
        WattRange {
            low: u32::try_from(low).unwrap_or(u32::MAX),
            high: high.map(|high| u32::try_from(high).unwrap_or(u32::MAX)),
        }
    }
}
