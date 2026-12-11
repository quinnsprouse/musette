mod overlay;

pub use overlay::{
    ESTIMATED_MAX_HR, FTP, HEART_FLOORS, HEART_TAG, HEART_ZONES_FROM, HeartFrom, LEARNED_FTP,
    MAX_HR, NUDGE, OPEN_BAR, POSITION, POWER_SHOWN, Position, Power, Switch, SwitchPref,
    THRESHOLD_HR, apply_to_overlay, ftp, heart_zones, learned_ftp, own_ftp, ride_settings,
    save_learned_ftp, set_position,
};

use super::Storage;
use crate::log;
use rune::prefs::Prefs;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{any::type_name, cell::RefCell, collections::BTreeSet, marker::PhantomData};

pub const APPEARANCE: Pref<Appearance> = Pref::new("appearance");

spur_core::listed! {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Appearance {
        #[default]
        System,
        Light,
        Dark,
    }
}

impl Appearance {
    pub fn label(self) -> &'static str {
        match self {
            Appearance::System => "System",
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
        }
    }

    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Appearance::System => system_dark,
            Appearance::Light => false,
            Appearance::Dark => true,
        }
    }
}

pub struct Pref<T> {
    key: &'static str,
    value: PhantomData<fn() -> T>,
}

impl<T> Pref<T> {
    pub const fn new(key: &'static str) -> Pref<T> {
        Pref {
            key,
            value: PhantomData,
        }
    }
}

impl<T> Clone for Pref<T> {
    fn clone(&self) -> Pref<T> {
        *self
    }
}

impl<T> Copy for Pref<T> {}

pub struct Preferences {
    store: Prefs,
    unreadable: RefCell<BTreeSet<&'static str>>,
}

impl Preferences {
    pub fn open(storage: &Storage) -> Preferences {
        Preferences {
            store: storage.preferences(),
            unreadable: RefCell::default(),
        }
    }

    pub fn get<T: DeserializeOwned + Default>(&self, pref: Pref<T>) -> T {
        if let Some(value) = self.store.get(pref.key) {
            return value;
        }
        // why: views read preferences on every frame, so a stored value of another type is reported once.
        if self.store.contains(pref.key) && self.unreadable.borrow_mut().insert(pref.key) {
            let wanted = type_name::<T>();
            log::event(
                "preferences",
                format_args!(
                    "{}: the stored value is not a {wanted}, so the default applies",
                    pref.key
                ),
            );
        }
        T::default()
    }

    pub fn set<T: Serialize>(&mut self, pref: Pref<T>, value: T) {
        // why: Rune keeps a value that failed to save in memory, so the app runs on and only reports it.
        if let Err(error) = self.store.set(pref.key, &value) {
            log::event("preferences", format_args!("{}: {error}", pref.key));
        }
    }
}
