use super::{Choice, MenuInput, SensorsState};
use crate::app::ride::window::WindowState;
use spur_platform::apps::Access;
use spur_platform::sensors::Radio;
use spur_platform::status_item::{MenuEntry, MenuItem};

pub(super) fn choice(id: &str) -> Option<Choice> {
    match id {
        "reload-workout" => Some(Choice::ReloadWorkout),
        "read-window" => Some(Choice::ReadWindow),
        "stop-window" => Some(Choice::StopWindow),
        "screen-access" => Some(Choice::Access(Access::ScreenRecording)),
        "bluetooth-access" => Some(Choice::Access(Access::BluetoothPrivacy)),
        "bluetooth-settings" => Some(Choice::Access(Access::Bluetooth)),
        _ => None,
    }
}

fn sensors(input: &MenuInput<'_>) -> MenuItem {
    use spur_core::ride::{NumbersOnly, Phase};
    // why: a workout in the live log can arrive even if the game launched without a workspace event. Keep the rider's explicit scan available in that case.
    let active = matches!(
        input.snapshot.phase,
        Phase::Workout(_) | Phase::Paused(_) | Phase::NumbersOnly(NumbersOnly::CannotFollow { .. })
    ) || input.snapshot.interval.is_some();
    let state = if active && input.sensors == SensorsState::Released {
        SensorsState::Joined
    } else {
        input.sensors
    };
    match (state, input.radio) {
        (SensorsState::Unavailable | SensorsState::Released, _) => super::scan_row(state),
        (_, Some(Radio::Unauthorized)) => {
            MenuItem::new("bluetooth-access", "Allow Bluetooth in System Settings…")
        }
        (_, Some(Radio::PoweredOff)) => MenuItem::new(
            "bluetooth-settings",
            "Turn on Bluetooth in System Settings…",
        ),
        (_, Some(Radio::Unsupported)) => super::scan_row(SensorsState::Unavailable),
        (_, Some(Radio::Resetting | Radio::Unknown)) => {
            MenuItem::new("scan", "Waiting for Bluetooth…").enabled(false)
        }
        _ => super::scan_row(state),
    }
}

pub(super) fn append(entries: &mut Vec<MenuEntry>, input: &MenuInput<'_>) {
    use spur_core::workout::{NumbersOnlyReason, Plan};
    entries.push(MenuEntry::Item(sensors(input)));
    let action = |id, label| MenuEntry::Item(MenuItem::new(id, label));
    if matches!(
        input.plan,
        Plan::NumbersOnly {
            reason: NumbersOnlyReason::NotFound,
            ..
        }
    ) {
        entries.push(action("reload-workout", "Reload workout library"));
    }
    match input.window {
        WindowState::Unavailable => return,
        WindowState::Off => {
            entries.push(action(
                "read-window",
                "Read Zwift window for missing intervals and watts…",
            ));
            return;
        }
        WindowState::Permission => {
            entries.push(action(
                "screen-access",
                "Allow Screen Recording in System Settings…",
            ));
            entries.push(action("read-window", "Retry reading Zwift window"));
        }
        WindowState::NoWindow => entries.push(MenuEntry::Header(
            "Waiting for Zwift’s game window".to_owned(),
        )),
        WindowState::NoInterval => entries.push(MenuEntry::Header(
            "Keep Zwift’s workout display visible".to_owned(),
        )),
        WindowState::Failed => entries.push(action("read-window", "Retry reading Zwift window")),
        WindowState::On if input.snapshot.window_power => {
            entries.push(MenuEntry::Header("Power from Zwift’s display".to_owned()))
        }
        WindowState::On => {}
    }
    entries.push(action("stop-window", "Stop reading Zwift window"));
}
