use super::{MenuItemLink, Overlay};
use crate::app::ride::journal::{self, Entry, sensor_name};
use crate::app::ride::log::local_offset;
use crate::app::ride::menu::{self, Control, MenuInput, SensorsState};
use crate::app::ride::now_ms;
use crate::log;
use rune::Tx;
use spur_core::ride::{BarRequest, Event, OverlayRequest, Sensor};
use spur_platform::sensors::{Radio, Reading, SensorEvent};
use spur_platform::status_item::MenuEntry;

// why: the live half of the overlay's state: Bluetooth readings through the source rule, the rider's controls, the journal and the menu-bar item.
impl Overlay {
    pub fn menu_input(&self, offset_s: i32) -> MenuInput<'_> {
        MenuInput {
            snapshot: &self.snapshot,
            plan: self.ride.plan(),
            spot: self.spot,
            sensors: self.sensors,
            radio: self.radio,
            window: self.window.state,
            update: self.offered(),
            offset_s,
        }
    }

    pub fn menu(&self, offset_s: i32) -> Vec<MenuEntry> {
        menu::describe(&self.menu_input(offset_s))
    }

    // why: runs after every snapshot: the journal gets a `showing` line when what the pill shows moves and a `malformed` line when bad packets were counted, and the menu is rebuilt only when its rows changed. A count held back by the once-a-second rule goes out at a later settle.
    pub(super) fn after_settle(&mut self, now_ms: u64) {
        let showing = journal::showing(&self.snapshot);
        if self.showing.as_ref() != Some(&showing) {
            self.note(now_ms, &showing);
            self.showing = Some(showing);
        }
        self.note_malformed(now_ms);
        self.publish_menu(now_ms);
    }

    fn note_malformed(&mut self, now_ms: u64) {
        if let Some(malformed) = self.malformed.due(self.feeds.malformed(), now_ms) {
            self.note(now_ms, &malformed);
        }
    }

    pub(super) fn publish_menu(&mut self, now_ms: u64) {
        let Some(item) = self.menu.clone() else {
            return;
        };
        let entries = self.menu(local_offset(now_ms));
        if entries == self.menu_shown {
            return;
        }
        let set = item.get().map(|item| item.set_menu(&entries));
        if !matches!(set, Ok(Ok(()))) {
            log::event(
                "menu",
                format_args!("the menu-bar item kept its rows: {set:?}"),
            );
        }
        self.menu_shown = entries;
    }

    pub fn attach_menu(&mut self, item: MenuItemLink) -> bool {
        self.menu = Some(item);
        self.menu_shown.clear();
        self.publish_menu(now_ms());
        false
    }

    // why: Settings' choice of which device feeds a number; the old source's number goes blank until the new one sends.
    pub fn choose_source(
        &mut self,
        sensor: Sensor,
        source: Option<crate::app::ride::Source>,
        tx: &mut Tx,
    ) -> bool {
        self.feeds.choose(sensor, source);
        let dropped = Event::SensorDropped {
            sensor,
            at_ms: now_ms(),
        };
        self.take(dropped, tx)
    }

    pub fn set_sensors(&mut self, state: SensorsState, tx: &mut Tx) -> bool {
        self.sensors = state;
        self.refresh(now_ms(), tx)
    }

    pub fn sensor_event(&mut self, event: SensorEvent, tx: &mut Tx) -> bool {
        match event {
            SensorEvent::Radio(radio) => {
                log::event("sensors", format_args!("Bluetooth is {radio:?}"));
                self.radio = Some(radio);
                if radio != Radio::PoweredOn {
                    for event in self.feeds.release(now_ms()) {
                        self.apply(event);
                    }
                }
                self.refresh(now_ms(), tx)
            }
            SensorEvent::Seen(device) => {
                self.feeds.seen(&device);
                false
            }
            SensorEvent::Connected(id) => {
                self.feeds.connected(&id);
                false
            }
            SensorEvent::Disconnected(id) => {
                let dropped = self.feeds.disconnected(&id, now_ms());
                self.take_all(dropped, tx)
            }
            SensorEvent::Reading(reading) => self.reading(&reading, tx),
        }
    }

    fn take_all(&mut self, events: Vec<Event>, tx: &mut Tx) -> bool {
        if events.is_empty() {
            return false;
        }
        for event in events {
            self.apply(event);
        }
        self.refresh(now_ms(), tx)
    }

    // why: each reading is journalled with when it arrived and when the snapshot that shows it settled, the quarter-second check of step 2.
    fn reading(&mut self, reading: &Reading, tx: &mut Tx) -> bool {
        let events = self.feeds.reading(reading);
        let readings: Vec<(Sensor, u32, u64)> = events
            .iter()
            .filter_map(|event| {
                if let Event::Reading {
                    sensor,
                    value,
                    at_ms,
                } = event
                {
                    Some((*sensor, *value, *at_ms))
                } else {
                    None
                }
            })
            .collect();
        // why: a packet that did not decode brings no event and so no settle; its count is checked here.
        if events.is_empty() {
            self.note_malformed(now_ms());
        }
        let changed = self.take_all(events, tx);
        let settled_ms = self.taken_ms;
        for (sensor, value, at_ms) in readings {
            let entry = Entry::Reading {
                sensor: sensor_name(sensor),
                value,
                settled_ms,
                changed,
            };
            self.note(at_ms, &entry);
        }
        changed
    }

    // why: Zwift has quit, so every sensor is let go and each number it fed goes blank.
    pub fn release_sensors(&mut self, tx: &mut Tx) -> bool {
        let dropped = self.feeds.release(now_ms());
        if self.sensors != SensorsState::Unavailable {
            self.sensors = SensorsState::Released;
        }
        let changed = self.take_all(dropped, tx);
        self.refresh(now_ms(), tx) || changed
    }

    // why: a menu row or a shortcut; one that cannot act now does nothing, by the same rule that hides its row.
    pub fn press(&mut self, control: Control, tx: &mut Tx) -> bool {
        if !menu::available(control, &self.menu_input(0)) {
            return false;
        }
        let at_ms = now_ms();
        let event = match control {
            Control::Overlay => Event::Overlay {
                request: if self.snapshot.hidden {
                    OverlayRequest::Show
                } else {
                    OverlayRequest::Hide
                },
                at_ms,
            },
            Control::Bar => Event::Bar {
                request: if self.snapshot.bar.is_open() {
                    BarRequest::Close
                } else {
                    BarRequest::Open
                },
                at_ms,
            },
            Control::Start
            | Control::Next
            | Control::Previous
            | Control::Ahead
            | Control::Back
            | Control::Confirm => {
                let Some(action) = control.rider() else {
                    return false;
                };
                Event::Rider { action, at_ms }
            }
        };
        self.take(event, tx)
    }
}
