use super::translate::{Offer, Untranslated, translate};
use spur_core::ride::{Event, PerSensor, Sensor};
use spur_core::sensor::{CadenceMeter, CadenceUpdate};
use spur_platform::sensors::characteristic::INDOOR_BIKE_DATA;
use spur_platform::sensors::{Device, MAX_DEVICES, Reading};

// why: the list Settings will show; as many rows as the platform joins devices, so it can never outgrow them.
pub const MAX_DEVICE_ROWS: usize = MAX_DEVICES;

// why: one characteristic on one device; the unit the source rule picks between.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub device: String,
    pub characteristic: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRow {
    pub id: String,
    pub name: Option<String>,
    pub connected: bool,
}

// why: the source rule, one source per number, so two devices never take turns on the pill. (1) Per number, the first source to send it is kept until its device disconnects or Musette lets go. (2) On the same device, a dedicated characteristic (Cycling Power 2A63, Heart Rate 2A37, Speed and Cadence 2A5B) takes the number over from Indoor Bike Data 2AD2, because a trainer sends power on both and the dedicated one is the power meter's own. (3) A trainer's target notice counts from the device feeding power, or from any device while none is.
#[derive(Debug, Default)]
pub struct Feeds {
    devices: Vec<DeviceRow>,
    sources: PerSensor<Option<Source>>,
    meter: CadenceMeter,
    malformed: u64,
}

impl Feeds {
    pub fn devices(&self) -> &[DeviceRow] {
        &self.devices
    }

    pub fn source(&self, sensor: Sensor) -> Option<&Source> {
        self.sources.get(sensor).as_ref()
    }

    pub fn malformed(&self) -> u64 {
        self.malformed
    }

    // why: Settings' later "use this device" choice; a new cadence source starts its crank count afresh.
    pub fn choose(&mut self, sensor: Sensor, source: Option<Source>) {
        if sensor == Sensor::Cadence {
            self.meter.reset();
        }
        *self.sources.get_mut(sensor) = source;
    }

    fn claim(&mut self, sensor: Sensor, offered: &Source) -> bool {
        let takes = match self.sources.get_mut(sensor) {
            None => true,
            Some(held) if held == offered => return true,
            Some(held) => {
                held.device == offered.device
                    && held.characteristic == INDOOR_BIKE_DATA
                    && offered.characteristic != INDOOR_BIKE_DATA
            }
        };
        if takes {
            self.choose(sensor, Some(offered.clone()));
        }
        takes
    }

    pub fn seen(&mut self, device: &Device) {
        if let Some(row) = self.devices.iter_mut().find(|row| row.id == device.id) {
            row.name.clone_from(&device.name);
        } else if self.devices.len() < MAX_DEVICE_ROWS {
            self.devices.push(DeviceRow {
                id: device.id.clone(),
                name: device.name.clone(),
                connected: false,
            });
        }
    }

    pub fn connected(&mut self, id: &str) {
        if let Some(row) = self.devices.iter_mut().find(|row| row.id == id) {
            row.connected = true;
        }
    }

    // why: every number the device fed goes blank at once and is free for the next source that sends it.
    pub fn disconnected(&mut self, id: &str, at_ms: u64) -> Vec<Event> {
        self.devices.retain(|row| row.id != id);
        self.free(at_ms, |source| source.device == id)
    }

    pub fn release(&mut self, at_ms: u64) -> Vec<Event> {
        self.devices.clear();
        self.free(at_ms, |_| true)
    }

    fn free(&mut self, at_ms: u64, gone: impl Fn(&Source) -> bool) -> Vec<Event> {
        let mut dropped = Vec::new();
        for sensor in [Sensor::Power, Sensor::HeartRate, Sensor::Cadence] {
            if self.source(sensor).is_some_and(&gone) {
                self.choose(sensor, None);
                dropped.push(Event::SensorDropped { sensor, at_ms });
            }
        }
        dropped
    }

    // why: a malformed packet is counted and dropped; the ride never sees it.
    pub fn reading(&mut self, reading: &Reading) -> Vec<Event> {
        let offers = match translate(reading.characteristic, &reading.bytes) {
            Ok(offers) => offers,
            Err(Untranslated::Malformed(_)) => {
                self.malformed = self.malformed.saturating_add(1);
                return Vec::new();
            }
            Err(Untranslated::Unknown(_)) => return Vec::new(),
        };
        let from = Source {
            device: reading.device.clone(),
            characteristic: reading.characteristic,
        };
        let at_ms = reading.at_ms;
        let mut events = Vec::new();
        for offer in offers {
            let (sensor, value) = match offer {
                Offer::Power(watts) => (Sensor::Power, Some(watts)),
                Offer::HeartRate(bpm) => (Sensor::HeartRate, Some(bpm)),
                Offer::Cadence(rpm) => (Sensor::Cadence, Some(rpm)),
                Offer::Crank(crank) => (Sensor::Cadence, self.crank_rpm(&from, crank)),
                Offer::Target(watts) => {
                    if self
                        .sources
                        .power
                        .as_ref()
                        .is_none_or(|power| power.device == from.device)
                    {
                        events.push(Event::TrainerTarget { watts, at_ms });
                    }
                    continue;
                }
            };
            if let Some(value) = value.filter(|_| self.claim(sensor, &from)) {
                events.push(Event::Reading {
                    sensor,
                    value,
                    at_ms,
                });
            }
        }
        events
    }

    // why: a crank count only means something against the previous one from the same source, so only the source feeding cadence moves the meter.
    fn crank_rpm(&mut self, from: &Source, crank: spur_core::sensor::CrankData) -> Option<u32> {
        if !self.claim(Sensor::Cadence, from) {
            return None;
        }
        match self.meter.update(crank) {
            CadenceUpdate::Rpm(rpm) => Some(u32::from(rpm)),
            CadenceUpdate::First | CadenceUpdate::NoNewRevolution | CadenceUpdate::Rejected => None,
        }
    }
}
