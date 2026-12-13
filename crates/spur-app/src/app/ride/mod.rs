pub mod bench;
pub mod builtin;
mod carry;
mod controls;
mod face;
mod feeds;
mod journal;
mod keycaps;
mod landing;
mod launch;
mod library;
mod live;
mod log;
mod menu;
mod motion;
mod motion_stories;
mod offer_stories;
mod overlay;
mod panel;
mod pill;
mod placed_stories;
mod reach;
mod replay;
mod scripts;
mod shell;
mod sources;
mod stories;
mod translate;
mod window;
pub mod workout_file;

pub use carry::{Carry, Settle, bounded, nearest};
pub use controls::{
    Targets, choose_source, chosen, install_update, move_pill, open_settings, press,
};
pub use face::{
    CONNECTED, DONE, Face, Lead, Mark, Number, PAUSED, RECONNECTING, Time, Tone, WAITING,
};
pub use feeds::{DeviceRow, Feeds, MAX_DEVICE_ROWS, Source};
pub use journal::{
    Entry, JOURNAL_FOLDER, JOURNAL_ON, JOURNAL_VERSION, Journal, MALFORMED_EVERY_MS, MalformedNote,
    entry_for, file_name, line, showing,
};
pub use keycaps::keycaps;
pub use landing::{LANDING_NAME, Landing, Mover, attach};
pub use launch::{BENCH_FLAG, Launch, REPLAY_FLAG, builtin_places, launch, workouts_folder};
pub use library::{Finder, Library, MAX_SOURCES, Names, name_key};
pub use live::{SensorsLink, scan, start_sensors, zwift_changed};
pub use log::{
    LOG_FOLDER, LogSource, MAX_NOTE_CHARS, Note, Read, Told, event_for, local_offset, log_folder,
    note_for,
};
pub use menu::{
    CHORDS, Choice, Control, MenuInput, SensorsState, Status, UPDATE_ROW, available, card, choice,
    describe, status,
};
pub use motion::{Knob, Morph, Shape, Slow, Tuning, Turn};
pub use motion_stories::{MOVING, Moving, Step, times};
pub use offer_stories::{OFFERED, Offered, STORY_VERSION, UPDATING};
pub use overlay::{
    AskForWorkouts, CLICK_TO_CLOSE, CLICK_TO_OPEN, HintLine, LOG_POLL, Logged, MAX_ASKED,
    MEASURE_RIDE, MenuItemLink, Notice, Overlay, WORKOUTS_WAIT_MS, poll,
};
pub use panel::{
    Column, DEFAULT_SPOT, Free, PANEL_NAME, Row, SPOTS, STAGE, Screen, Spot, configured, placement,
    spec, strip,
};
pub use pill::numerals;
pub use pill::words::UNIT_SPACE;
pub use pill::{
    Caption, Cell, CellInk, Reading, Sheet, Tail, Trend, Words, effort_layers, tail_width, view,
    words,
};
pub use placed_stories::{Hand, LANDING_STORY, PLACED, Placed};
pub use reach::zone;
pub use replay::{
    Cue, LOG_LATE_S, MAX_REPLAY_EVENTS, REPLAY_EPOCH_MS, Replay, SCRIPTS, Script, events, fixture,
    fixture_with, script,
};
pub use shell::put_up;
pub use sources::screen;
pub use sources::{Sources, ZWIFT, install, opening};
pub use stories::{Fixture, STORIES, board_config, names, playground};
pub use translate::{Offer, Untranslated, translate};
pub use window::{
    MAX_FRAME_AGE_MS, Observation, READ_WINDOW, Request as WindowRequest, RequestWindow,
    WindowState, read_interval,
};

use rune::{AppHandle, OverlayHandle};
use spur_core::ride::{Event, Sensor};

pub type Handle = OverlayHandle<Overlay>;

// why: what the app's state keeps of a running overlay: the handle that feeds it and the window's handle, which reopening the app shows.
pub struct Link {
    pub overlay: Handle,
    pub window: AppHandle<super::State>,
}

pub fn now_ms() -> u64 {
    spur_platform::follow::now_ms()
}

// why: the one door every outside event goes through; the time is the caller's, taken when the event happened, and the overlay takes its own fresh time to draw.
pub fn send(handle: &Handle, event: Event) {
    handle.update_if(move |s, tx| s.take(event, tx));
}

// why: the seam for Bluetooth: a decoded reading enters here, on the main thread, stamped as it arrives.
pub fn reading(handle: &Handle, sensor: Sensor, value: u32) {
    let at_ms = now_ms();
    send(
        handle,
        Event::Reading {
            sensor,
            value,
            at_ms,
        },
    );
}

pub fn sensor_dropped(handle: &Handle, sensor: Sensor) {
    let at_ms = now_ms();
    send(handle, Event::SensorDropped { sensor, at_ms });
}

pub fn trainer_target(handle: &Handle, watts: u32) {
    let at_ms = now_ms();
    send(handle, Event::TrainerTarget { watts, at_ms });
}

// why: what Settings hands the overlay in one go, so the screens never reach inside it.
#[derive(Clone, Copy)]
pub struct Settings {
    pub config: spur_core::ride::Config,
    pub spot: Spot,
    pub read_window: bool,
}

pub fn apply_settings(handle: &Handle, settings: Settings) {
    let Settings { config, spot, .. } = settings;
    // why: the strip moves only when the spot changed, so saving zones never nudges the pill.
    handle.update_if(move |s, tx| {
        s.set_spot(spot);
        s.set_config(config, tx)
    });
}

// why: how a live launch lets the overlay ask for the workouts to be read again: when Zwift launches, and when its log names or starts a workout nothing on offer has.
pub fn ask_for_workouts_with(handle: &Handle, ask: AskForWorkouts) {
    handle.update_if(move |s, _| s.ask_for_workouts_with(ask));
}

// why: the seam for a source of workouts: it offers what it can find by name, under a name of its own, each time its list changes. The overlay looks there for the workout Zwift's log names.
pub fn offer_workouts(handle: &Handle, origin: &'static str, finder: std::sync::Arc<dyn Finder>) {
    handle.update_if(move |s, tx| s.offer_workouts(origin, finder, tx));
}

// why: the seam for the update checker: the newer version it found, or none, each time a check answers. The pill offers it with Update and Later while no workout is running, and the menu keeps a row for it.
pub fn offer_update(handle: &Handle, version: Option<spur_core::Version>) {
    handle.update_if(move |s, tx| s.offer_update(version, tx));
}

// why: Musette was opened again while it runs. With no Dock icon the pill is how that is seen to have worked, so it comes into view for a moment, as it does at launch.
pub fn peek(handle: &Handle) {
    handle.update_if(|s, tx| s.peek(tx));
}

pub fn update_began(handle: &Handle) {
    handle.update_if(|s, tx| s.update_began(tx));
}

pub fn update_handed_over(handle: &Handle) {
    handle.update(|s, tx| s.later(tx));
}
