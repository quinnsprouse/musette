use super::{
    MAX_READING_BYTES, Reading, STREAMS, SensorEvent, Service, delegate::Delegate, short_uuid,
};
use crate::follow::now_ms;
use objc2::DefinedClass;
use objc2_core_bluetooth::{
    CBCharacteristic, CBCharacteristicProperties, CBPeripheral, CBService, CBUUID,
};

// why: what happens to one peripheral after it is joined: connect, find the four services, subscribe, and hand on each reading.
impl Delegate {
    pub(super) fn connected(&self, peripheral: &CBPeripheral) {
        let id = identifier(peripheral);
        let ours = self
            .ivars()
            .state
            .try_borrow()
            .is_ok_and(|state| state.held.iter().any(|held| held.id == id));
        if !ours {
            return;
        }
        // SAFETY: the array holds CBUUIDs and the peripheral is connected.
        unsafe { peripheral.discoverServices(Some(&self.ivars().uuids.all)) };
        self.send(vec![SensorEvent::Connected(id)]);
    }

    pub(super) fn lost(&self, peripheral: &CBPeripheral) {
        let id = identifier(peripheral);
        if let Ok(mut state) = self.ivars().state.try_borrow_mut() {
            state.held.retain(|held| held.id != id);
        }
        self.send(vec![SensorEvent::Disconnected(id)]);
    }

    pub(super) fn services_found(&self, peripheral: &CBPeripheral) {
        // SAFETY: reading the discovered services has no requirements.
        let Some(services) = (unsafe { peripheral.services() }) else {
            return;
        };
        for service in services.iter() {
            if service_of(&service).is_some() {
                // SAFETY: the array holds CBUUIDs and the service belongs to this peripheral.
                unsafe {
                    peripheral.discoverCharacteristics_forService(
                        Some(&self.ivars().uuids.streams),
                        &service,
                    );
                };
            }
        }
    }

    pub(super) fn characteristics_found(&self, peripheral: &CBPeripheral, service: &CBService) {
        // SAFETY: reading the discovered characteristics has no requirements.
        let Some(characteristics) = (unsafe { service.characteristics() }) else {
            return;
        };
        let listens = CBCharacteristicProperties::Notify | CBCharacteristicProperties::Indicate;
        for characteristic in characteristics.iter() {
            // SAFETY: reading the properties has no requirements.
            let properties = unsafe { characteristic.properties() };
            if stream_of(&characteristic).is_some() && properties.intersects(listens) {
                // SAFETY: the characteristic belongs to this peripheral and notifies; subscribing writes only the client configuration the system manages, never the characteristic.
                unsafe { peripheral.setNotifyValue_forCharacteristic(true, &characteristic) };
            }
        }
    }

    pub(super) fn value(&self, peripheral: &CBPeripheral, characteristic: &CBCharacteristic) {
        let at_ms = now_ms();
        let Some(number) = stream_of(characteristic) else {
            return;
        };
        // SAFETY: reading the latest value has no requirements.
        let Some(data) = (unsafe { characteristic.value() }) else {
            return;
        };
        if data.len() > MAX_READING_BYTES {
            return;
        }
        self.send(vec![SensorEvent::Reading(Reading {
            device: identifier(peripheral),
            characteristic: number,
            bytes: data.to_vec(),
            at_ms,
        })]);
    }
}

pub(super) fn identifier(peripheral: &CBPeripheral) -> String {
    // SAFETY: reading the identifier has no requirements.
    unsafe { peripheral.identifier() }.UUIDString().to_string()
}

pub(super) fn short_of(uuid: &CBUUID) -> Option<u16> {
    // SAFETY: reading a CBUUID's bytes has no requirements.
    short_uuid(&unsafe { uuid.data() }.to_vec())
}

fn service_of(service: &CBService) -> Option<Service> {
    // SAFETY: reading an attribute's UUID has no requirements.
    let uuid = unsafe { service.UUID() };
    short_of(&uuid).and_then(Service::from_uuid)
}

fn stream_of(characteristic: &CBCharacteristic) -> Option<u16> {
    // SAFETY: reading an attribute's UUID has no requirements.
    let uuid = unsafe { characteristic.UUID() };
    short_of(&uuid).filter(|number| STREAMS.contains(number))
}
