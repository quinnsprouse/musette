use super::translate::{Offer, Untranslated, translate};
use spur_core::ride::{Event, PerSensor, Sensor, THREE_SECOND_MS};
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

// why: after a full averaging window without a reading, another live stream may take over without mixing two meters' watts. An explicit choice has no timeout.
#[derive(Debug)]
struct Claim {
    source: Source,
    last_ms: Option<u64>,
}

#[derive(Debug, Default)]
pub struct Feeds {
    devices: Vec<DeviceRow>,
    sources: PerSensor<Option<Claim>>,
    meter: CadenceMeter,
    malformed: u64,
}

impl Feeds {
    pub fn devices(&self) -> &[DeviceRow] {
        &self.devices
    }

    pub fn source(&self, sensor: Sensor) -> Option<&Source> {
        self.sources.get(sensor).as_ref().map(|claim| &claim.source)
    }

    pub fn malformed(&self) -> u64 {
        self.malformed
    }

    // why: Settings' later "use this device" choice; a new cadence source starts its crank count afresh.
    pub fn choose(&mut self, sensor: Sensor, source: Option<Source>) {
        if sensor == Sensor::Cadence {
            self.meter.reset();
        }
        *self.sources.get_mut(sensor) = source.map(|source| Claim {
            source,
            last_ms: None,
        });
    }

    fn claim(&mut self, sensor: Sensor, offered: &Source, at_ms: u64) -> bool {
        if let Some(held) = self.sources.get_mut(sensor) {
            let Some(last) = held.last_ms else {
                return held.source == *offered;
            };
            if at_ms < last {
                return false;
            }
            if held.source == *offered {
                return true;
            }
            let dedicated = held.source.device == offered.device
                && held.source.characteristic == INDOOR_BIKE_DATA
                && offered.characteristic != INDOOR_BIKE_DATA;
            if !dedicated && at_ms.saturating_sub(last) < THREE_SECOND_MS {
                return false;
            }
        }
        if sensor == Sensor::Cadence {
            self.meter.reset();
        }
        *self.sources.get_mut(sensor) = Some(Claim {
            source: offered.clone(),
            last_ms: Some(at_ms),
        });
        true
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
                Offer::Crank(crank) => (Sensor::Cadence, self.crank_rpm(&from, crank, at_ms)),
                Offer::Target(watts) => {
                    if self
                        .source(Sensor::Power)
                        .is_none_or(|power| power.device == from.device)
                    {
                        events.push(Event::TrainerTarget { watts, at_ms });
                    }
                    continue;
                }
            };
            if let Some(value) = value.filter(|_| self.claim(sensor, &from, at_ms)) {
                if let Some(Claim {
                    last_ms: Some(last),
                    ..
                }) = self.sources.get_mut(sensor)
                {
                    *last = at_ms;
                }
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
    fn crank_rpm(
        &mut self,
        from: &Source,
        crank: spur_core::sensor::CrankData,
        at_ms: u64,
    ) -> Option<u32> {
        if !self.claim(Sensor::Cadence, from, at_ms) {
            return None;
        }
        match self.meter.update(crank) {
            CadenceUpdate::Rpm(rpm) => Some(u32::from(rpm)),
            CadenceUpdate::First | CadenceUpdate::NoNewRevolution | CadenceUpdate::Rejected => None,
        }
    }
}
