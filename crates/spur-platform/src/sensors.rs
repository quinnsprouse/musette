use crate::OffMainThread;
use block2::RcBlock;
use dispatch2::{
    _dispatch_source_type_timer, DispatchObject, DispatchQueue, DispatchRetained, DispatchSource,
    DispatchTime, MainThreadBound,
};
use objc2::{AnyThread, MainThreadMarker, rc::Retained, runtime::ProtocolObject};
use objc2_core_bluetooth::{CBCentralManager, CBCentralManagerDelegate};
use objc2_foundation::{NSBundle, NSString};
use std::rc::{Rc, Weak};

mod delegate;
mod gatt;
mod link;
mod subscribe;

use delegate::Delegate;
pub use gatt::{
    MAX_DEVICES, MAX_NAME_CHARS, MAX_READING_BYTES, STREAMS, Service, characteristic, short_name,
    short_uuid, uuid_text,
};

// why: macOS ends a process that touches Bluetooth when its bundle lacks this key, so nothing here starts without it.
pub const USAGE_KEY: &str = "NSBluetoothAlwaysUsageDescription";
// why: the plan checks for sensors Zwift has connected about once a second until they appear.
pub const CHECK_INTERVAL_MS: u64 = 1000;
const CHECK_LEEWAY_MS: u64 = 100;
const NANOS_PER_MS: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorError {
    OffMainThread,
    // why: a test, a story or `cargo run` has no bundle with the usage text, and macOS would end the process.
    NotInBundle,
}

impl From<OffMainThread> for SensorError {
    fn from(_: OffMainThread) -> Self {
        Self::OffMainThread
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Radio {
    Unknown,
    Resetting,
    Unsupported,
    Unauthorized,
    PoweredOff,
    PoweredOn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    // why: listed by macOS because another app, usually Zwift, holds the link.
    AlreadyConnected,
    Scan,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    // why: CoreBluetooth's identifier for the device, stable on this Mac, so a saved choice of sensor survives a relaunch.
    pub id: String,
    pub name: Option<String>,
    pub services: Vec<Service>,
    pub found: Found,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub device: String,
    pub characteristic: u16,
    pub bytes: Vec<u8>,
    // why: taken fresh when the notification lands, because Rune's clock inside an update is the last drawn frame.
    pub at_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SensorEvent {
    Radio(Radio),
    Seen(Device),
    Connected(String),
    Disconnected(String),
    Reading(Reading),
}

pub fn can_use_bluetooth() -> bool {
    NSBundle::mainBundle()
        .objectForInfoDictionaryKey(&NSString::from_str(USAGE_KEY))
        .and_then(|value| value.downcast::<NSString>().ok())
        .is_some_and(|text| text.length() > 0)
}

// why: read-only and join-only. It lists the sensors other apps already hold, connects to them locally, and subscribes; it never writes and scans only when asked.
pub struct Sensors {
    core: Rc<Core>,
    _timer: Option<Timer>,
}

struct Core {
    central: Retained<CBCentralManager>,
    delegate: Retained<Delegate>,
}

impl Sensors {
    // why: every event arrives on the main thread, because the manager is made with no queue of its own.
    pub fn start(on_event: impl Fn(SensorEvent) + 'static) -> Result<Self, SensorError> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        if !can_use_bluetooth() {
            return Err(SensorError::NotInBundle);
        }
        let delegate = Delegate::new(Rc::new(on_event), mtm);
        let as_delegate = ProtocolObject::<dyn CBCentralManagerDelegate>::from_ref(&*delegate);
        // SAFETY: no queue means the main queue, so every callback runs on the main thread where the delegate lives; the delegate is kept alive by `Core` for as long as the manager is.
        let central = unsafe {
            CBCentralManager::initWithDelegate_queue(
                CBCentralManager::alloc(),
                Some(as_delegate),
                None,
            )
        };
        let core = Rc::new(Core { central, delegate });
        let timer = Timer::new(Rc::downgrade(&core), mtm);
        Ok(Self {
            core,
            _timer: timer,
        })
    }

    // why: the timer already calls this each second; the app calls it too when Zwift launches, so a sensor is joined without waiting.
    pub fn check(&self) {
        self.core.delegate.survey(&self.core.central);
    }

    pub fn scan(&self) {
        self.core.delegate.scan(&self.core.central);
    }

    pub fn stop_scan(&self) {
        self.core.delegate.stop_scan(&self.core.central);
    }

    // why: when Zwift quits, every local link is cancelled so the trainer is free and advertising for its next launch; nothing is joined again until `resume`.
    pub fn release(&self) {
        self.core.delegate.release(&self.core.central);
    }

    pub fn resume(&self) {
        self.core.delegate.resume(&self.core.central);
    }

    pub fn is_released(&self) -> bool {
        self.core.delegate.is_released()
    }
}

impl Drop for Sensors {
    fn drop(&mut self) {
        self.release();
        // SAFETY: clearing the weak delegate reference is always allowed, and it stops callbacks reaching a delegate about to go.
        unsafe { self.core.central.setDelegate(None) };
    }
}

struct Timer(DispatchRetained<DispatchSource>);

impl Drop for Timer {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

impl Timer {
    fn new(core: Weak<Core>, mtm: MainThreadMarker) -> Option<Self> {
        // SAFETY: the type is libdispatch's timer type, which takes a zero handle and mask, and the queue is the main queue.
        let source = unsafe {
            DispatchSource::new(
                (&raw const _dispatch_source_type_timer).cast_mut(),
                0,
                0,
                Some(DispatchQueue::main()),
            )
        };
        let interval = CHECK_INTERVAL_MS.saturating_mul(NANOS_PER_MS);
        let first = i64::try_from(interval).ok()?;
        source.set_timer(
            DispatchTime::NOW.time(first),
            interval,
            CHECK_LEEWAY_MS.saturating_mul(NANOS_PER_MS),
        );
        let shared = MainThreadBound::new(core, mtm);
        let tick = RcBlock::new(move || {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            if let Some(core) = shared.get(mtm).upgrade() {
                core.delegate.survey(&core.central);
            }
        });
        // SAFETY: libdispatch copies the block, which takes no arguments and returns nothing; its capture sits in a MainThreadBound, so a release off the main thread is sound, and it runs only on the main queue.
        unsafe { source.set_event_handler_with_block(RcBlock::as_ptr(&tick)) };
        source.activate();
        Some(Self(source))
    }
}
