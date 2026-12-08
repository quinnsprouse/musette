use super::{SensorEvent, Service, gatt::STREAMS, uuid_text};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, NSObject, NSObjectProtocol},
};
use objc2_core_bluetooth::{
    CBCentralManager, CBCentralManagerDelegate, CBCharacteristic, CBPeripheral,
    CBPeripheralDelegate, CBService, CBUUID,
};
use objc2_foundation::{NSArray, NSDictionary, NSError, NSNumber, NSString};
use std::{cell::RefCell, rc::Rc};

pub(super) struct Ivars {
    pub(super) emit: Rc<dyn Fn(SensorEvent)>,
    pub(super) state: RefCell<State>,
    pub(super) uuids: Uuids,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) held: Vec<Held>,
    pub(super) scanning: bool,
    pub(super) released: bool,
}

pub(super) struct Held {
    pub(super) id: String,
    pub(super) peripheral: Retained<CBPeripheral>,
}

pub(super) struct Uuids {
    pub(super) all: Retained<NSArray<CBUUID>>,
    pub(super) each: Vec<(Service, Retained<NSArray<CBUUID>>)>,
    pub(super) streams: Retained<NSArray<CBUUID>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and the class does not implement Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "SpurSensorDelegate"]
    #[ivars = Ivars]
    pub(super) struct Delegate;

    // SAFETY: NSObjectProtocol asks nothing of a subclass of NSObject.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: each method's selector and argument types match CBCentralManagerDelegate's declaration.
    unsafe impl CBCentralManagerDelegate for Delegate {
        #[unsafe(method(centralManagerDidUpdateState:))]
        fn did_update_state(&self, central: &CBCentralManager) {
            let _alive = (self.retain(), central.retain());
            self.state_changed(central);
        }

        #[unsafe(method(centralManager:didDiscoverPeripheral:advertisementData:RSSI:))]
        fn did_discover(
            &self,
            central: &CBCentralManager,
            peripheral: &CBPeripheral,
            advertisement: &NSDictionary<NSString, AnyObject>,
            _rssi: &NSNumber,
        ) {
            let _alive = (self.retain(), central.retain());
            self.discovered(central, peripheral, advertisement);
        }

        #[unsafe(method(centralManager:didConnectPeripheral:))]
        fn did_connect(&self, _central: &CBCentralManager, peripheral: &CBPeripheral) {
            let _alive = self.retain();
            self.connected(peripheral);
        }

        #[unsafe(method(centralManager:didFailToConnectPeripheral:error:))]
        fn did_fail(
            &self,
            _central: &CBCentralManager,
            peripheral: &CBPeripheral,
            _error: Option<&NSError>,
        ) {
            let _alive = self.retain();
            self.lost(peripheral);
        }

        #[unsafe(method(centralManager:didDisconnectPeripheral:error:))]
        fn did_disconnect(
            &self,
            _central: &CBCentralManager,
            peripheral: &CBPeripheral,
            _error: Option<&NSError>,
        ) {
            let _alive = self.retain();
            self.lost(peripheral);
        }
    }

    // SAFETY: each method's selector and argument types match CBPeripheralDelegate's declaration.
    unsafe impl CBPeripheralDelegate for Delegate {
        #[unsafe(method(peripheral:didDiscoverServices:))]
        fn did_discover_services(&self, peripheral: &CBPeripheral, _error: Option<&NSError>) {
            let _alive = self.retain();
            self.services_found(peripheral);
        }

        #[unsafe(method(peripheral:didDiscoverCharacteristicsForService:error:))]
        fn did_discover_characteristics(
            &self,
            peripheral: &CBPeripheral,
            service: &CBService,
            _error: Option<&NSError>,
        ) {
            let _alive = self.retain();
            self.characteristics_found(peripheral, service);
        }

        #[unsafe(method(peripheral:didUpdateValueForCharacteristic:error:))]
        fn did_update_value(
            &self,
            peripheral: &CBPeripheral,
            characteristic: &CBCharacteristic,
            error: Option<&NSError>,
        ) {
            let _alive = self.retain();
            if error.is_none() {
                self.value(peripheral, characteristic);
            }
        }
    }
);

impl Delegate {
    pub(super) fn new(emit: Rc<dyn Fn(SensorEvent)>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            emit,
            state: RefCell::new(State::default()),
            uuids: Uuids::new(),
        });
        // SAFETY: NSObject's init takes no arguments and returns the initialised object.
        unsafe { msg_send![super(this), init] }
    }

    // why: the app's callback may call back into `Sensors`, so it runs with no borrow of the state held.
    pub(super) fn send(&self, events: Vec<SensorEvent>) {
        let emit = self.ivars().emit.clone();
        for event in events {
            emit(event);
        }
    }
}

impl Uuids {
    fn new() -> Self {
        let each = Service::ALL
            .into_iter()
            .map(|service| {
                (
                    service,
                    NSArray::from_retained_slice(&[cb_uuid(service.uuid())]),
                )
            })
            .collect();
        let all: Vec<_> = Service::ALL
            .into_iter()
            .map(|service| cb_uuid(service.uuid()))
            .collect();
        let streams: Vec<_> = STREAMS.into_iter().map(cb_uuid).collect();
        Self {
            all: NSArray::from_retained_slice(&all),
            each,
            streams: NSArray::from_retained_slice(&streams),
        }
    }
}

fn cb_uuid(uuid: u16) -> Retained<CBUUID> {
    // SAFETY: the string is four hex digits, the form CBUUID documents for a 16-bit number.
    unsafe { CBUUID::UUIDWithString(&NSString::from_str(&uuid_text(uuid))) }
}
