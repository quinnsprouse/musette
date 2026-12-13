use super::{Pref, Preferences};
use crate::app::{State, ride};
use serde::{Deserialize, Serialize};
use spur_core::{
    ride::{Config, PowerShown},
    zone::{Ftp, HrScheme, HrZones},
};

// why: the rider's own FTP, typed in Settings. None, the usual case, leaves the FTP to Musette.
pub const FTP: Pref<Option<u32>> = Pref::new("ftp");
// why: Zwift keeps no FTP on this Mac, so what its targets showed on an earlier ride is kept here, and the next ride starts from it.
pub const LEARNED_FTP: Pref<Option<u32>> = Pref::new("learned_ftp");
pub const HEART_ZONES_FROM: Pref<HeartFrom> = Pref::new("heart_zones_from");
pub const MAX_HR: Pref<Option<u32>> = Pref::new("max_heart_rate");
pub const THRESHOLD_HR: Pref<Option<u32>> = Pref::new("threshold_heart_rate");
// why: the floors of Z2 to Z5 in beats a minute, as core's custom zones take them.
pub const HEART_FLOORS: Pref<Option<[u32; 4]>> = Pref::new("heart_zone_floors");
pub const POSITION: Pref<Position> = Pref::new("overlay_position");
pub const POWER_SHOWN: Pref<Power> = Pref::new("power_shown");
pub const OPEN_BAR: SwitchPref = SwitchPref::new("open_bar_each_block", Switch::On);
pub const NUDGE: SwitchPref = SwitchPref::new("nudge_off_target", Switch::On);
// why: off until asked for, as the settings board draws it.
pub const HEART_TAG: SwitchPref = SwitchPref::new("heart_zone_tag", Switch::Off);

spur_core::listed! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Switch {
        On,
        Off,
    }
}

impl Switch {
    pub fn label(self) -> &'static str {
        match self {
            Switch::On => "On",
            Switch::Off => "Off",
        }
    }

    pub fn is_on(self) -> bool {
        self == Switch::On
    }
}

// why: a switch whose default is on can't take it from `Default`, so each one names its own and stores None until changed.
#[derive(Clone, Copy)]
pub struct SwitchPref {
    pref: Pref<Option<Switch>>,
    default: Switch,
}

impl SwitchPref {
    const fn new(key: &'static str, default: Switch) -> SwitchPref {
        SwitchPref {
            pref: Pref::new(key),
            default,
        }
    }

    pub fn get(self, preferences: &Preferences) -> Switch {
        preferences.get(self.pref).unwrap_or(self.default)
    }

    pub fn set(self, preferences: &mut Preferences, value: Switch) {
        preferences.set(self.pref, Some(value));
    }
}

spur_core::listed! {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum HeartFrom {
        #[default]
        MaxHeartRate,
        Threshold,
        Custom,
    }
}

impl HeartFrom {
    pub fn label(self) -> &'static str {
        match self {
            HeartFrom::MaxHeartRate => "Max heart rate",
            HeartFrom::Threshold => "Threshold",
            HeartFrom::Custom => "Custom",
        }
    }
}

spur_core::listed! {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Position {
        TopLeft,
        #[default]
        TopCentre,
        TopRight,
        BottomLeft,
        BottomRight,
    }
}

impl Position {
    pub fn label(self) -> &'static str {
        match self {
            Position::TopLeft => "Top left",
            Position::TopCentre => "Top center",
            Position::TopRight => "Top right",
            Position::BottomLeft => "Bottom left",
            Position::BottomRight => "Bottom right",
        }
    }

    pub fn spot(self) -> ride::Spot {
        match self {
            Position::TopLeft => ride::Spot::TopLeft,
            Position::TopCentre => ride::Spot::TopCentre,
            Position::TopRight => ride::Spot::TopRight,
            Position::BottomLeft => ride::Spot::BottomLeft,
            Position::BottomRight => ride::Spot::BottomRight,
        }
    }

    // why: the menu's Position rows name a spot; this is the saved value for it.
    pub fn of(spot: ride::Spot) -> Position {
        match spot {
            ride::Spot::TopLeft => Position::TopLeft,
            ride::Spot::TopCentre => Position::TopCentre,
            ride::Spot::TopRight => Position::TopRight,
            ride::Spot::BottomLeft => Position::BottomLeft,
            ride::Spot::BottomRight => Position::BottomRight,
        }
    }
}

spur_core::listed! {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Power {
        #[default]
        Instant,
        ThreeSecond,
    }
}

impl Power {
    pub fn label(self) -> &'static str {
        match self {
            Power::Instant => "Instant",
            Power::ThreeSecond => "3-second average",
        }
    }

    fn shown(self) -> PowerShown {
        match self {
            Power::Instant => PowerShown::Instant,
            Power::ThreeSecond => PowerShown::ThreeSecond,
        }
    }
}

// why: None unless the rider typed one; a stored FTP that core no longer accepts counts as none.
pub fn own_ftp(preferences: &Preferences) -> Option<Ftp> {
    preferences.get(FTP).and_then(Ftp::new)
}

pub fn learned_ftp(preferences: &Preferences) -> Option<Ftp> {
    preferences.get(LEARNED_FTP).and_then(Ftp::new)
}

// why: the FTP in use: the rider's own, else what Zwift's targets showed, else core's default until they show one.
pub fn ftp(preferences: &Preferences) -> Ftp {
    own_ftp(preferences)
        .or_else(|| learned_ftp(preferences))
        .unwrap_or_default()
}

// why: the overlay calls this when Zwift's targets show an FTP. It is saved and the ride is left alone, because the ride is where it came from.
pub fn save_learned_ftp(s: &mut State, ftp: Ftp) {
    if learned_ftp(&s.preferences) != Some(ftp) {
        s.preferences.set(LEARNED_FTP, Some(ftp.watts()));
    }
}

// why: Zwift keeps a rider's maximum heart rate on its servers and never writes it to this Mac, so until one is typed the zones stand on a common adult maximum, and Settings says it is an estimate.
pub const ESTIMATED_MAX_HR: u32 = 185;

// why: None until the chosen way has the numbers it needs; the maximum heart rate always has one, typed or estimated.
pub fn heart_zones(preferences: &Preferences) -> Option<HrZones> {
    let scheme = match preferences.get(HEART_ZONES_FROM) {
        HeartFrom::MaxHeartRate => {
            HrScheme::MaxHeartRate(preferences.get(MAX_HR).unwrap_or(ESTIMATED_MAX_HR))
        }
        HeartFrom::Threshold => HrScheme::Threshold(preferences.get(THRESHOLD_HR)?),
        HeartFrom::Custom => HrScheme::Custom(preferences.get(HEART_FLOORS)?),
    };
    scheme.zones().ok()
}

// why: the one place preferences become the ride's settings. The early margin, rounding and stop rule keep core's defaults until the owner's test ride sets them.
pub fn ride_settings(preferences: &Preferences) -> ride::Settings {
    let tag = HEART_TAG.get(preferences).is_on();
    let config = Config {
        ftp: ftp(preferences),
        learn_ftp: own_ftp(preferences).is_none(),
        power_shown: preferences.get(POWER_SHOWN).shown(),
        auto_open_bar: OPEN_BAR.get(preferences).is_on(),
        nudge: NUDGE.get(preferences).is_on(),
        heart_zones: heart_zones(preferences).filter(|_| tag),
        ..Config::default()
    };
    ride::Settings {
        config,
        spot: preferences.get(POSITION).spot(),
        read_window: preferences.get(ride::READ_WINDOW),
    }
}

// why: the one door for the pill's position: Settings' picker and the menu's Position rows both come here, so the saved choice and the pill always agree and the choice outlives a relaunch.
pub fn set_position(s: &mut State, position: Position) {
    s.preferences.set(POSITION, position);
    apply_to_overlay(s);
}

// why: every change in Settings reaches the overlay at once; with no overlay, as in tests and scenes, there is nothing to tell.
pub fn apply_to_overlay(s: &State) {
    if let Some(link) = &s.ride {
        ride::apply_settings(&link.overlay, ride_settings(&s.preferences));
    }
}
