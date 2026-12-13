use super::journal::{JOURNAL_ON, Journal};
use super::launch::Launch;
use super::live::{self, SensorsLink};
use super::log::{LogSource, local_offset, log_folder};
use super::overlay::Overlay;
use super::panel::{STAGE, Screen, configured};
use super::replay::Replay;
use super::{Handle, Settings, now_ms, send};
use crate::log;
use rune::App;
use spur_core::ride::Event;
use spur_platform::apps::{AppEvent, AppWatch, Wanted, is_running};
use spur_platform::screen::{ScreenWatch, menu_bar_height, size};
use spur_platform::watch::Watch;
use std::path::Path;

// why: the game itself, not the launcher in Applications. Seen on a live ride with Zwift 1.126: the launcher starts the game as a bare program from Zwift's folder in Application Support, so it has no identifier and is known by its file name, one for Apple silicon and one for Intel. The identifier is the one the program's own settings name, kept in case a later Zwift ships the game as an app.
pub const ZWIFT: Wanted = Wanted {
    bundle_ids: &["com.zwift.zwiftgame"],
    programs: &["ZwiftAppSilicon", "ZwiftApp"],
};

// why: the main-thread watches and the Bluetooth manager that feed the overlay; each stops when this drops, so main keeps it until the app ends.
pub struct Sources {
    _log: Option<Watch>,
    _zwift: Option<AppWatch>,
    _screen: Option<ScreenWatch>,
    sensors: Option<SensorsLink>,
}

impl Sources {
    pub fn sensors(&self) -> Option<&SensorsLink> {
        self.sensors.as_ref()
    }
}

// why: the screen as it is now. With no screen attached, or off the main thread, the strip keeps the size of the stories' stage.
pub fn screen() -> Screen {
    let read = size().and_then(|size| Ok((size, menu_bar_height()?)));
    match read {
        Ok((Some((width, height)), menu_bar)) => Screen {
            width,
            height,
            menu_bar,
        },
        Ok((None, _)) => STAGE,
        Err(_off_main) => {
            log::event("overlay", "the screen was asked off the main thread");
            STAGE
        }
    }
}

fn zwift_event(event: AppEvent) -> Event {
    let at_ms = now_ms();
    match event {
        AppEvent::Launched => Event::ZwiftConnected { at_ms },
        AppEvent::Ended => Event::ZwiftDisconnected { at_ms },
    }
}

// why: the Space or the screen changed, so the menu bar may have come or gone; a full-screen Space has none. The pill stays at the spot the rider last chose.
fn follow_screen(handle: &Handle) -> Option<ScreenWatch> {
    let handle = handle.clone();
    let moved = move || {
        handle.update_if(|s: &mut Overlay, _| s.set_screen(screen()));
    };
    ScreenWatch::new(moved)
        .inspect_err(|_off_main| log::event("overlay", "the screen watch needs the main thread"))
        .ok()
}

// why: Zwift starting lets Musette join its sensors and has the workouts read again; Zwift ending lets every sensor go, so the trainer is free and advertising for its next launch.
fn follow_zwift(handle: &Handle, sensors: Option<SensorsLink>, running: bool) -> Option<AppWatch> {
    let handle = handle.clone();
    AppWatch::following(ZWIFT, running, move |event| {
        live::zwift_changed(sensors.as_ref(), &handle, event);
        send(&handle, zwift_event(event));
        if matches!(event, AppEvent::Launched) {
            handle.update_if(|s: &mut Overlay, _| s.zwift_launched());
        }
    })
    .inspect_err(|_off_main| log::event("overlay", "the Zwift watch needs the main thread"))
    .ok()
}

// why: when the watch cannot start, the overlay keeps reading the log from its own poll at LOG_POLL.
fn follow_log(handle: &Handle) -> Option<Watch> {
    let folder = log_folder()?;
    let reader = handle.clone();
    let notify = move || {
        reader.update_if(|s: &mut Overlay, tx| s.read_log(tx));
        false
    };
    match Watch::new(&folder, notify) {
        Ok(watch) => {
            handle.update_if(|s: &mut Overlay, _| s.watch_log());
            Some(watch)
        }
        Err(error) => {
            log::event(
                "overlay",
                format_args!("reading Zwift's log four times a second: {error:?}"),
            );
            None
        }
    }
}

fn journal(folder: Option<&Path>, now: u64) -> Option<Journal> {
    let folder = folder.filter(|_| JOURNAL_ON)?;
    Journal::open(folder, now, local_offset(now))
        .inspect_err(|error| {
            log::event(
                "journal",
                format_args!("riding without a journal: {error:?}"),
            );
        })
        .ok()
}

// why: the saved settings go into the overlay's first state, as its placement does, so the first frame already rides at the rider's FTP and zones and sits where they chose; nothing has to move it after.
pub fn opening(settings: Settings, now: u64) -> Overlay {
    let mut overlay = Overlay::new(settings.config, now);
    overlay.set_spot(settings.spot);
    overlay
}

// why: only a launch that puts the panel up reads the real screen; tests and stories keep the stage.
fn on_screen(mut overlay: Overlay) -> Overlay {
    overlay.set_screen(screen());
    overlay
}

fn live_state(
    now: u64,
    running: bool,
    settings: Settings,
    journal_folder: Option<&Path>,
) -> Overlay {
    let mut overlay = opening(settings, now);
    if let Some(journal) = journal(journal_folder, now) {
        overlay = overlay.with_journal(journal);
    }
    if running {
        overlay.apply(Event::ZwiftConnected { at_ms: now });
    }
    match log_folder() {
        Some(folder) => {
            let source = LogSource::open(&folder, running, now, local_offset(now));
            overlay.with_log(source, false).awaiting_workouts(now)
        }
        None => overlay,
    }
}

// why: puts the panel up and starts what feeds it; a replay feeds it from its script alone, on the real clock. The bench has no panel: it draws the overlay in its own window. Only a live launch asks whether Zwift is running. `settings` are the saved ones; `journal_folder` is where a live ride's journal goes.
pub fn install<S: 'static>(
    app: &mut App<S>,
    launch: Launch<'_>,
    settings: Settings,
    journal_folder: Option<&Path>,
) -> Option<(Handle, Sources)> {
    let now = now_ms();
    let live = launch.starts_sources();
    let running = live && is_running(ZWIFT);
    let state = match launch {
        Launch::Live => on_screen(live_state(now, running, settings, journal_folder)),
        Launch::Replay(script) => {
            let start = now.saturating_sub(now % 1_000);
            on_screen(opening(settings, now).with_replay(Replay::new(script, start)))
        }
        Launch::Spur | Launch::UnknownReplay(_) | Launch::Bench => return None,
    };
    // why: the panel is made down. The overlay raises it itself, a beat after launch, so the pill is seen arriving (`presence.rs` in `overlay/`).
    let handle = app.overlay(configured(settings.spot, state.screen()), state);
    if live {
        super::window::attach(&handle, settings.read_window);
    }
    let sensors = live
        .then(|| live::start_sensors(&handle, running))
        .flatten();
    let sources = Sources {
        _log: live.then(|| follow_log(&handle)).flatten(),
        _zwift: live
            .then(|| follow_zwift(&handle, sensors.clone(), running))
            .flatten(),
        _screen: follow_screen(&handle),
        sensors,
    };
    Some((handle, sources))
}
