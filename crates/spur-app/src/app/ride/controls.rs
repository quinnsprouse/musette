use super::Handle;
use super::feeds::Source;
use super::live::{self, SensorsLink};
use super::menu::{self, Choice, Control};
use super::overlay::Overlay;
use super::panel::Spot;
use crate::app::{self, State};
use crate::log;
use rune::AppHandle;
use spur_core::ride::Sensor;

// why: a menu row or a shortcut.
pub fn press(handle: &Handle, control: Control) {
    handle.update_if(move |s: &mut Overlay, tx| s.press(control, tx));
}

// why: a Position row goes through the app's state, the same door as Settings' picker, so the choice is saved and moves the pill in one step.
pub fn move_pill(window: &AppHandle<State>, spot: Spot) {
    window.update(move |s, _| app::set_position(s, app::Position::of(spot)));
}

pub fn choose_source(handle: &Handle, sensor: Sensor, source: Option<Source>) {
    handle.update_if(move |s: &mut Overlay, tx| s.choose_source(sensor, source, tx));
}

// why: the window is Settings and nothing else, so opening it is all there is to do.
pub fn open_settings(window: &AppHandle<State>) {
    window.open();
}

// why: Update, from the pill or the menu, asks the app's own checker, the same door its dialog's Update uses, so there is one way an install starts.
pub fn install_update(window: &AppHandle<State>) {
    window.update(|s, _| app::install_update(s));
}

// why: the menu's Check for Updates opens Settings on the card that says how the check went, since the pill has no place for an answer of "up to date".
fn check_updates(window: &AppHandle<State>) {
    window.update(app::update::requested);
    window.open();
}

fn update(handle: &Handle) {
    handle.update_if(|s: &mut Overlay, tx| s.update_now(tx));
}

pub struct Targets {
    pub overlay: Handle,
    pub window: AppHandle<State>,
    pub sensors: Option<SensorsLink>,
}

// why: what a menu row does once AppKit reports it chosen, on the main thread.
pub fn chosen(id: &str, targets: &Targets) {
    match menu::choice(id) {
        Some(Choice::Control(control)) => press(&targets.overlay, control),
        Some(Choice::Spot(spot)) => move_pill(&targets.window, spot),
        Some(Choice::Scan) => live::scan(targets.sensors.as_ref(), &targets.overlay, true),
        Some(Choice::StopScan) => live::scan(targets.sensors.as_ref(), &targets.overlay, false),
        Some(Choice::ReloadWorkout) => targets.overlay.update_if(|s, _| s.reload_workout()),
        Some(Choice::ReadWindow) => read_window(targets, true),
        Some(Choice::StopWindow) => read_window(targets, false),
        Some(Choice::Access(pane)) => {
            if !spur_platform::apps::open_access(pane) {
                log::event("menu", "could not open System Settings");
            }
        }
        Some(Choice::Update) => update(&targets.overlay),
        Some(Choice::Check) => check_updates(&targets.window),
        Some(Choice::Settings) => open_settings(&targets.window),
        Some(Choice::Quit) => targets.window.quit(),
        None => log::event("menu", format_args!("no row has the id {id}")),
    }
}

fn read_window(targets: &Targets, enabled: bool) {
    if enabled {
        spur_platform::window_text::request_access();
    }
    targets
        .window
        .update(move |s, _| s.preferences.set(super::window::READ_WINDOW, enabled));
    targets
        .overlay
        .update_if(move |s, tx| s.enable_window(enabled, tx));
}
