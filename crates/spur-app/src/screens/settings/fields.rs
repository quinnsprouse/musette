use super::State;
use crate::app::{
    self, FTP, HEART_FLOORS, HEART_ZONES_FROM, HeartFrom, MAX_HR, POWER_SHOWN, Power, Switch,
    SwitchPref, THRESHOLD_HR,
};
use rune::TextEdit;
use spur_core::zone::{Ftp, HrZones};

pub const FTP_FIELD: &str = "ftp";
pub const MAX_HR_FIELD: &str = "max-heart-rate";
pub const THRESHOLD_HR_FIELD: &str = "threshold-heart-rate";
const FLOOR_PREFIX: &str = "floor-z";

// why: the floors are Z2 to Z5, so the field for floor `index` names the zone it starts.
pub fn floor_field(index: usize) -> String {
    format!("{FLOOR_PREFIX}{}", index.saturating_add(2))
}

fn number(edit: &TextEdit) -> Option<u32> {
    edit.text.trim().parse().ok()
}

impl State {
    pub fn follows_zwift(&self) -> bool {
        self.follows_zwift
    }

    pub fn ftp_field(&mut self) -> &mut TextEdit {
        &mut self.ftp
    }

    pub fn max_hr_field(&mut self) -> &mut TextEdit {
        &mut self.max_hr
    }

    pub fn threshold_hr_field(&mut self) -> &mut TextEdit {
        &mut self.threshold_hr
    }

    // why: the four floor fields are Z2 to Z5; an index past them is the last.
    pub fn floor_field(&mut self, index: usize) -> &mut TextEdit {
        let [z2, z3, z4, z5] = &mut self.floors;
        match index {
            0 => z2,
            1 => z3,
            2 => z4,
            _ => z5,
        }
    }

    pub fn ftp_text(&self) -> &TextEdit {
        &self.ftp
    }

    pub fn max_hr_text(&self) -> &TextEdit {
        &self.max_hr
    }

    pub fn threshold_hr_text(&self) -> &TextEdit {
        &self.threshold_hr
    }

    pub fn floors_text(&self) -> &[TextEdit; 4] {
        &self.floors
    }

    // why: None while the field holds anything core refuses, an empty field included.
    pub fn typed_ftp(&self) -> Option<Ftp> {
        number(&self.ftp).and_then(Ftp::new)
    }

    pub fn typed_max_hr(&self) -> Option<u32> {
        number(&self.max_hr).filter(|bpm| HrZones::from_max(*bpm).is_ok())
    }

    pub fn typed_threshold_hr(&self) -> Option<u32> {
        number(&self.threshold_hr).filter(|bpm| HrZones::from_threshold(*bpm).is_ok())
    }

    pub fn typed_floors(&self) -> Option<[u32; 4]> {
        let [a, b, c, d] = &self.floors;
        let floors = [number(a)?, number(b)?, number(c)?, number(d)?];
        HrZones::custom(floors).is_ok().then_some(floors)
    }
}

// why: the switch beside the FTP. On, nothing of the rider's is kept and the FTP is what Zwift's targets show. Off, the FTP in use becomes theirs, in a field they can change, so turning the switch off never moves a zone by itself.
pub fn follow_zwift(s: &mut app::State, follows: bool) {
    let own = (!follows).then(|| app::ftp(&s.preferences).watts());
    let settings = &mut s.screens.settings;
    settings.follows_zwift = follows;
    settings.ftp = TextEdit::new(own.map(|watts| watts.to_string()).unwrap_or_default());
    s.preferences.set(FTP, own);
    app::apply_to_overlay(s);
}

// why: each change is saved and handed to the overlay at once; a number core refuses is kept in its field, unsaved, with a message beside it.
pub fn typed_ftp(s: &mut app::State) {
    if let Some(ftp) = s.screens.settings.typed_ftp() {
        s.preferences.set(FTP, Some(ftp.watts()));
        app::apply_to_overlay(s);
    }
}

pub fn typed_max_hr(s: &mut app::State) {
    if let Some(bpm) = s.screens.settings.typed_max_hr() {
        s.preferences.set(MAX_HR, Some(bpm));
        app::apply_to_overlay(s);
    }
}

pub fn typed_threshold_hr(s: &mut app::State) {
    if let Some(bpm) = s.screens.settings.typed_threshold_hr() {
        s.preferences.set(THRESHOLD_HR, Some(bpm));
        app::apply_to_overlay(s);
    }
}

pub fn typed_floor(s: &mut app::State) {
    if let Some(floors) = s.screens.settings.typed_floors() {
        s.preferences.set(HEART_FLOORS, Some(floors));
        app::apply_to_overlay(s);
    }
}

pub fn pick_heart_from(s: &mut app::State, from: HeartFrom) {
    s.preferences.set(HEART_ZONES_FROM, from);
    app::apply_to_overlay(s);
}

// why: the one habit that is not on or off in core: on shows the three-second average, off each reading as it comes.
pub fn smooth_power(s: &mut app::State, smooth: bool) {
    let power = if smooth {
        Power::ThreeSecond
    } else {
        Power::Instant
    };
    s.preferences.set(POWER_SHOWN, power);
    app::apply_to_overlay(s);
}

pub fn set_switch(s: &mut app::State, pref: SwitchPref, value: Switch) {
    pref.set(&mut s.preferences, value);
    app::apply_to_overlay(s);
}
