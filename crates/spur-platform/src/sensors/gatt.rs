// why: the four services a trainer, power meter, strap or cadence sensor offers, as the Bluetooth SIG numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Service {
    HeartRate,
    CyclingPower,
    FitnessMachine,
    SpeedCadence,
}

impl Service {
    pub const ALL: [Self; 4] = [
        Self::HeartRate,
        Self::CyclingPower,
        Self::FitnessMachine,
        Self::SpeedCadence,
    ];

    pub const fn uuid(self) -> u16 {
        match self {
            Self::HeartRate => 0x180D,
            Self::CyclingPower => 0x1818,
            Self::FitnessMachine => 0x1826,
            Self::SpeedCadence => 0x1816,
        }
    }

    pub fn from_uuid(uuid: u16) -> Option<Self> {
        Self::ALL.into_iter().find(|service| service.uuid() == uuid)
    }
}

// why: the readings the app decodes. Each is subscribed to and never written; the fitness machine control point (0x2AD9) is deliberately absent.
pub mod characteristic {
    pub const HEART_RATE_MEASUREMENT: u16 = 0x2A37;
    pub const CYCLING_POWER_MEASUREMENT: u16 = 0x2A63;
    pub const CSC_MEASUREMENT: u16 = 0x2A5B;
    pub const INDOOR_BIKE_DATA: u16 = 0x2AD2;
    pub const FITNESS_MACHINE_STATUS: u16 = 0x2ADA;
}

pub const STREAMS: [u16; 5] = [
    characteristic::HEART_RATE_MEASUREMENT,
    characteristic::CYCLING_POWER_MEASUREMENT,
    characteristic::CSC_MEASUREMENT,
    characteristic::INDOOR_BIKE_DATA,
    characteristic::FITNESS_MACHINE_STATUS,
];

// why: the largest value the attribute protocol allows, so no real reading is ever refused; anything longer is not a reading.
pub const MAX_READING_BYTES: usize = 512;
// why: a strap, a trainer and a spare or two; more than this connected at once is not a ride.
pub const MAX_DEVICES: usize = 8;
// why: the Bluetooth name field holds at most 248 bytes, and a menu shows far fewer.
pub const MAX_NAME_CHARS: usize = 64;

// why: the SIG base UUID with a 16-bit number in bytes 2 and 3; CoreBluetooth usually shortens these to two bytes, but not always.
const BASE: [u8; 16] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
];

pub fn short_uuid(bytes: &[u8]) -> Option<u16> {
    match bytes {
        [high, low] => Some(u16::from_be_bytes([*high, *low])),
        [0, 0, high, low, rest @ ..] if rest == BASE.get(4..).unwrap_or_default() => {
            Some(u16::from_be_bytes([*high, *low]))
        }
        _ => None,
    }
}

// why: CBUUID reads a 16-bit number as four hex digits.
pub fn uuid_text(uuid: u16) -> String {
    format!("{uuid:04X}")
}

pub fn short_name(name: &str) -> String {
    name.chars().take(MAX_NAME_CHARS).collect()
}
