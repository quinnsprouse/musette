use super::Handle;
use super::menu::SensorsState;
use super::overlay::Overlay;
use crate::log;
use spur_platform::apps::AppEvent;
use spur_platform::on_main::OnMain;
use spur_platform::sensors::{Sensors, can_use_bluetooth};
use std::sync::Arc;

// why: the Bluetooth manager, carried into the menu's and Zwift watch's callbacks; reached only on the main thread.
pub type SensorsLink = Arc<OnMain<Sensors>>;

// why: once, at a live launch, and only inside the signed bundle; a refusal is logged and the ride runs without live numbers. Nothing retries. With Zwift not running it lets go at once, so nothing is joined before Zwift is.
pub fn start_sensors(handle: &Handle, zwift_running: bool) -> Option<SensorsLink> {
    if !can_use_bluetooth() {
        log::event(
            "sensors",
            "not the signed app with its Bluetooth usage text, so this ride has no live numbers",
        );
        return None;
    }
    let feed = handle.clone();
    let started = Sensors::start(move |event| {
        feed.update_if(move |s: &mut Overlay, tx| s.sensor_event(event, tx));
    });
    let sensors = match started {
        Ok(sensors) => sensors,
        Err(error) => {
            log::event(
                "sensors",
                format_args!(
                    "Bluetooth did not start, so this ride has no live numbers: {error:?}"
                ),
            );
            return None;
        }
    };
    let state = if zwift_running {
        SensorsState::Joined
    } else {
        sensors.release();
        SensorsState::Released
    };
    set_state(handle, state);
    OnMain::new(sensors)
        .inspect_err(|_off_main| log::event("sensors", "Bluetooth needs the main thread"))
        .ok()
        .map(Arc::new)
}

fn set_state(handle: &Handle, state: SensorsState) {
    handle.update_if(move |s: &mut Overlay, tx| s.set_sensors(state, tx));
}

fn with_sensors(sensors: Option<&SensorsLink>, act: impl FnOnce(&Sensors)) {
    match sensors.map(|link| link.get()) {
        Some(Ok(sensors)) => act(sensors),
        Some(Err(_off_main)) => log::event("sensors", "Bluetooth was asked off the main thread"),
        None => {}
    }
}

// why: join when Zwift starts; let go when it ends, so the trainer advertises for Zwift's next launch.
pub fn zwift_changed(sensors: Option<&SensorsLink>, handle: &Handle, event: AppEvent) {
    if sensors.is_none() {
        return;
    }
    match event {
        AppEvent::Launched => {
            with_sensors(sensors, Sensors::resume);
            set_state(handle, SensorsState::Joined);
        }
        AppEvent::Ended => {
            with_sensors(sensors, Sensors::release);
            handle.update_if(|s: &mut Overlay, tx| s.release_sensors(tx));
        }
    }
}

// why: only from the menu, whose row says to use it once Zwift is riding, because a trainer Musette reaches first may vanish from Zwift's pairing screen.
pub fn scan(sensors: Option<&SensorsLink>, handle: &Handle, on: bool) {
    if sensors.is_none() {
        return;
    }
    if on {
        with_sensors(sensors, |sensors| {
            if sensors.is_released() {
                sensors.resume();
            }
            sensors.scan();
        });
        set_state(handle, SensorsState::Scanning);
    } else {
        with_sensors(sensors, Sensors::stop_scan);
        set_state(handle, SensorsState::Joined);
    }
}
