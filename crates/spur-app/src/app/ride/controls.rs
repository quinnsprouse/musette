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

// why: the id of Settings' own action, run as ⌘, runs it so the window opens on the Settings screen without naming a screen here.
pub const SETTINGS_ACTION: &str = "settings";

// why: a menu row or a shortcut. Hiding the overlay also hides the panel itself, so nothing is left over the film.
pub fn press(handle: &Handle, control: Control) {
    let panel = handle.clone();
    handle.update_if(move |s: &mut Overlay, tx| {
        let changed = s.press(control, tx);
        if control == Control::Overlay {
            show_or_hide(&panel, s.snapshot().hidden);
        }
        changed
    });
}

fn show_or_hide(panel: &Handle, hidden: bool) {
    if hidden {
        panel.hide();
    } else {
        panel.show();
    }
}

// why: a Position row goes through the app's state, the same door as Settings' picker, so the choice is saved and moves the pill in one step.
pub fn move_pill(window: &AppHandle<State>, spot: Spot) {
    window.update(move |s, _| app::set_position(s, app::Position::of(spot)));
}

pub fn choose_source(handle: &Handle, sensor: Sensor, source: Option<Source>) {
    handle.update_if(move |s: &mut Overlay, tx| s.choose_source(sensor, source, tx));
}

pub fn open_settings(window: &AppHandle<State>) {
    window.update(|s, tx| {
        if let Some(action) = app::actions().find(|action| action.id == SETTINGS_ACTION) {
            (action.run)(s, tx);
        }
    });
    window.open();
}

// why: Update, from the pill or the menu, asks the app's own checker, the same door its dialog's Download uses, so there is one way a download starts.
pub fn download_update(window: &AppHandle<State>) {
    window.update(|s, _| s.update.download());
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
        Some(Choice::Update) => update(&targets.overlay),
        Some(Choice::Settings) => open_settings(&targets.window),
        Some(Choice::Quit) => targets.window.quit(),
        None => log::event("menu", format_args!("no row has the id {id}")),
    }
}
