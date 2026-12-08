use super::controls::{Targets, chosen, press};
use super::menu::CHORDS;
use super::overlay::Overlay;
use super::panel::PANEL_NAME;
use super::sources::Sources;
use super::{Handle, Link};
use crate::app::State;
use crate::log;
use rune::{AppHandle, Shortcut};
use spur_platform::on_main::OnMain;
use spur_platform::status_item::StatusItem;
use std::sync::Arc;

// why: the flame, drawn as a template so macOS tints it for the menu bar.
const FLAME: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/menu-bar/flame.pdf"
));

// why: the menu-bar item and the global shortcuts go up once the app is running, on the main thread, as Rune and AppKit require; both act on the overlay through the same doors.
pub fn put_up(link: &Link, sources: &Sources) {
    let targets = Targets {
        overlay: link.overlay.clone(),
        window: link.window.clone(),
        sensors: sources.sensors().cloned(),
    };
    link.window.update(move |_, _| {
        register_shortcuts(&targets.window, &targets.overlay);
        menu_item(targets);
    });
}

fn menu_item(targets: Targets) {
    let overlay = targets.overlay.clone();
    let item = StatusItem::new(Some(FLAME), PANEL_NAME, move |id| chosen(id, &targets));
    let shared = item.and_then(OnMain::new);
    match shared {
        Ok(item) => {
            let item = Arc::new(item);
            overlay.update_if(move |s: &mut Overlay, _| s.attach_menu(item));
        }
        Err(_off_main) => log::event("menu", "the menu-bar item needs the main thread"),
    }
}

// why: Carbon hot keys, which need no Accessibility permission.
fn register_shortcuts(window: &AppHandle<State>, overlay: &Handle) {
    for (control, chord, _) in CHORDS {
        let target = overlay.clone();
        register(window, chord, move || press(&target, control));
    }
}

// why: a chord another app holds is logged and left; its menu row still works.
fn register(window: &AppHandle<State>, chord: &str, run: impl Fn() + Send + Sync + 'static) {
    let shortcut = match chord.parse::<Shortcut>() {
        Ok(shortcut) => shortcut,
        Err(error) => {
            log::event("shortcuts", format_args!("{chord} does not parse: {error}"));
            return;
        }
    };
    let registered = window.register_shortcut(shortcut.clone(), move |_, _| run());
    if let Err(error) = registered {
        let owner = window.shortcut_owner(&shortcut);
        log::event(
            "shortcuts",
            format_args!("{chord} is taken ({error}, held by {owner:?}); its menu row still works"),
        );
    }
}
