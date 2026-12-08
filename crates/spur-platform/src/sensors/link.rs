use super::{
    Device, Found, MAX_DEVICES, Radio, SensorEvent, Service,
    delegate::{Delegate, Held},
    short_name,
    subscribe::{identifier, short_of},
};
use objc2::{
    DefinedClass, Message,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_core_bluetooth::{
    CBAdvertisementDataServiceUUIDsKey, CBCentralManager, CBManagerState, CBPeripheral,
    CBPeripheralDelegate, CBUUID,
};
use objc2_foundation::{NSArray, NSDictionary, NSString};

impl Delegate {
    pub(super) fn is_released(&self) -> bool {
        self.ivars()
            .state
            .try_borrow()
            .is_ok_and(|state| state.released)
    }

    fn is_scanning(&self) -> bool {
        self.ivars()
            .state
            .try_borrow()
            .is_ok_and(|state| state.scanning)
    }

    pub(super) fn state_changed(&self, central: &CBCentralManager) {
        let radio = radio(central);
        if radio != Radio::PoweredOn
            && let Ok(mut state) = self.ivars().state.try_borrow_mut()
        {
            // why: macOS invalidates every peripheral when the radio goes off.
            state.held.clear();
        }
        self.send(vec![SensorEvent::Radio(radio)]);
        self.survey(central);
        self.start_scan(central);
    }

    // why: one list per service, so each device is reported with the services it offers.
    pub(super) fn survey(&self, central: &CBCentralManager) {
        if self.is_released() || radio(central) != Radio::PoweredOn {
            return;
        }
        let mut found: Vec<(Retained<CBPeripheral>, String, Vec<Service>)> = Vec::new();
        for (service, uuids) in &self.ivars().uuids.each {
            // SAFETY: the array holds CBUUIDs, and the manager is powered on as CoreBluetooth requires.
            let listed = unsafe { central.retrieveConnectedPeripheralsWithServices(uuids) };
            for peripheral in listed.iter() {
                let id = identifier(&peripheral);
                if let Some((_, _, services)) = found.iter_mut().find(|(_, known, _)| *known == id)
                {
                    services.push(*service);
                } else if found.len() < MAX_DEVICES {
                    found.push((peripheral, id, vec![*service]));
                }
            }
        }
        let events = found
            .into_iter()
            .filter_map(|(peripheral, id, services)| {
                self.attach(central, &peripheral, id, services, Found::AlreadyConnected)
            })
            .collect();
        self.send(events);
    }

    pub(super) fn scan(&self, central: &CBCentralManager) {
        if let Ok(mut state) = self.ivars().state.try_borrow_mut() {
            state.scanning = true;
        }
        self.start_scan(central);
    }

    fn start_scan(&self, central: &CBCentralManager) {
        if self.is_released() || !self.is_scanning() || radio(central) != Radio::PoweredOn {
            return;
        }
        // SAFETY: the array holds CBUUIDs, no options are passed, and the manager is powered on.
        unsafe {
            central.scanForPeripheralsWithServices_options(Some(&self.ivars().uuids.all), None)
        };
    }

    pub(super) fn stop_scan(&self, central: &CBCentralManager) {
        if let Ok(mut state) = self.ivars().state.try_borrow_mut() {
            state.scanning = false;
        }
        if radio(central) == Radio::PoweredOn {
            // SAFETY: stopping a scan takes no arguments and is harmless when none is running.
            unsafe { central.stopScan() };
        }
    }

    pub(super) fn release(&self, central: &CBCentralManager) {
        let held = match self.ivars().state.try_borrow_mut() {
            Ok(mut state) => {
                state.released = true;
                state.scanning = false;
                std::mem::take(&mut state.held)
            }
            Err(_busy) => Vec::new(),
        };
        if radio(central) == Radio::PoweredOn {
            // SAFETY: as in `stop_scan`.
            unsafe { central.stopScan() };
        }
        for held in held {
            // SAFETY: the peripheral came from this manager; cancelling ends only this app's use of the link.
            unsafe { central.cancelPeripheralConnection(&held.peripheral) };
        }
    }

    pub(super) fn resume(&self, central: &CBCentralManager) {
        if let Ok(mut state) = self.ivars().state.try_borrow_mut() {
            state.released = false;
        }
        self.survey(central);
    }

    pub(super) fn discovered(
        &self,
        central: &CBCentralManager,
        peripheral: &CBPeripheral,
        advertisement: &NSDictionary<NSString, AnyObject>,
    ) {
        if self.is_released() || !self.is_scanning() {
            return;
        }
        let services = advertised(advertisement);
        let id = identifier(peripheral);
        let seen = self.attach(central, peripheral, id, services, Found::Scan);
        self.send(seen.into_iter().collect());
    }

    fn attach(
        &self,
        central: &CBCentralManager,
        peripheral: &CBPeripheral,
        id: String,
        services: Vec<Service>,
        found: Found,
    ) -> Option<SensorEvent> {
        {
            let mut state = self.ivars().state.try_borrow_mut().ok()?;
            if state.held.len() >= MAX_DEVICES || state.held.iter().any(|held| held.id == id) {
                return None;
            }
            state.held.push(Held {
                id: id.clone(),
                peripheral: peripheral.retain(),
            });
        }
        let me = ProtocolObject::<dyn CBPeripheralDelegate>::from_ref(self);
        // SAFETY: the delegate is held weakly; `Sensors` keeps it alive and cancels every link before it goes, and its callbacks run on the main queue.
        unsafe { peripheral.setDelegate(Some(me)) };
        // SAFETY: the peripheral came from this manager and no options are passed; for a device another app holds, this only opens local use of its link.
        unsafe { central.connectPeripheral_options(peripheral, None) };
        // SAFETY: reading the name has no requirements.
        let name = unsafe { peripheral.name() }.map(|name| short_name(&name.to_string()));
        Some(SensorEvent::Seen(Device {
            id,
            name,
            services,
            found,
        }))
    }
}

fn radio(central: &CBCentralManager) -> Radio {
    // SAFETY: reading the state has no requirements.
    let state = unsafe { central.state() };
    match state {
        CBManagerState::PoweredOn => Radio::PoweredOn,
        CBManagerState::PoweredOff => Radio::PoweredOff,
        CBManagerState::Unauthorized => Radio::Unauthorized,
        CBManagerState::Unsupported => Radio::Unsupported,
        CBManagerState::Resetting => Radio::Resetting,
        _ => Radio::Unknown,
    }
}

fn advertised(advertisement: &NSDictionary<NSString, AnyObject>) -> Vec<Service> {
    // SAFETY: CoreBluetooth defines this key as a constant string.
    let key = unsafe { CBAdvertisementDataServiceUUIDsKey };
    advertisement
        .objectForKey(key)
        .and_then(|list| list.downcast::<NSArray>().ok())
        .map(|list| {
            list.iter()
                .filter_map(|item| item.downcast::<CBUUID>().ok())
                .filter_map(|uuid| short_of(&uuid).and_then(Service::from_uuid))
                .take(Service::ALL.len())
                .collect()
        })
        .unwrap_or_default()
}
