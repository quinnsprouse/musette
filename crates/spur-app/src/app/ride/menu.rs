use super::panel::{SPOTS, Spot};
use super::pill::words;
use spur_core::Version;
use spur_core::ride::{Phase, RiderAction, Snapshot, Trim, WorkoutView};
use spur_core::workout::Plan;
use spur_platform::status_item::{MenuEntry, MenuItem, Modifier, SubEntry};

mod sources;
mod status;
pub use status::{Status, card, status};

// why: what the rider can do mid-ride without opening a window, which would pull macOS off the film's Space. Each has a menu row and a global shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Overlay,
    Bar,
    Start,
    Next,
    Previous,
    Ahead,
    Back,
    Confirm,
}

// why: the one table of chords: the control, Rune's accelerator, and the key AppKit shows in the menu (arrows and return as AppKit's own characters). Control-option keeps clear of the film's and Zwift's own keys.
pub const CHORDS: [(Control, &str, &str); 8] = [
    (Control::Bar, "ctrl+alt+b", "b"),
    (Control::Overlay, "ctrl+alt+h", "h"),
    (Control::Start, "ctrl+alt+s", "s"),
    (Control::Next, "ctrl+alt+n", "n"),
    (Control::Previous, "ctrl+alt+p", "p"),
    (Control::Ahead, "ctrl+alt+right", "\u{F703}"),
    (Control::Back, "ctrl+alt+left", "\u{F702}"),
    (Control::Confirm, "ctrl+alt+enter", "\r"),
];

impl Control {
    pub fn id(self) -> &'static str {
        match self {
            Control::Overlay => "overlay",
            Control::Bar => "bar",
            Control::Start => "start",
            Control::Next => "next",
            Control::Previous => "previous",
            Control::Ahead => "ahead",
            Control::Back => "back",
            Control::Confirm => "confirm",
        }
    }

    pub fn rider(self) -> Option<RiderAction> {
        match self {
            Control::Overlay | Control::Bar => None,
            Control::Start => Some(RiderAction::Start),
            Control::Next => Some(RiderAction::NextBlock),
            Control::Previous => Some(RiderAction::PreviousBlock),
            Control::Ahead => Some(RiderAction::Trim(Trim::Ahead)),
            Control::Back => Some(RiderAction::Trim(Trim::Behind)),
            Control::Confirm => Some(RiderAction::Confirm),
        }
    }

    fn row(self, title: &str) -> MenuItem {
        let item = MenuItem::new(self.id(), title);
        match CHORDS.iter().find(|(control, ..)| *control == self) {
            Some((_, _, key)) => item.key(key, &[Modifier::Control, Modifier::Option]),
            None => item,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorsState {
    // why: not a signed bundle, or not a live launch, so Bluetooth never starts.
    Unavailable,
    // why: Zwift is not running, so Musette holds nothing and may not scan.
    Released,
    Joined,
    Scanning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Control(Control),
    Spot(Spot),
    Scan,
    StopScan,
    ReloadWorkout,
    ReadWindow,
    StopWindow,
    Access(spur_platform::apps::Access),
    Update,
    Check,
    Settings,
    Quit,
}

pub const UPDATE_ROW: &str = "update";
const CHECK_ROW: &str = "check-updates";

fn spot_row(spot: Spot) -> (&'static str, &'static str) {
    match spot {
        Spot::TopLeft => ("spot-top-left", "Top left"),
        Spot::TopCentre => ("spot-top-centre", "Top center"),
        Spot::TopRight => ("spot-top-right", "Top right"),
        Spot::BottomLeft => ("spot-bottom-left", "Bottom left"),
        Spot::BottomRight => ("spot-bottom-right", "Bottom right"),
    }
}

pub fn choice(id: &str) -> Option<Choice> {
    let spot = || SPOTS.into_iter().find(|spot| spot_row(*spot).0 == id);
    let control = || {
        CHORDS
            .into_iter()
            .map(|(control, ..)| control)
            .find(|control| control.id() == id)
    };
    match id {
        "scan" => Some(Choice::Scan),
        "stop-scan" => Some(Choice::StopScan),
        UPDATE_ROW => Some(Choice::Update),
        CHECK_ROW => Some(Choice::Check),
        "settings" => Some(Choice::Settings),
        "quit" => Some(Choice::Quit),
        _ if let Some(action) = sources::choice(id) => Some(action),
        _ => spot()
            .map(Choice::Spot)
            .or_else(|| control().map(Choice::Control)),
    }
}

pub struct MenuInput<'a> {
    pub snapshot: &'a Snapshot,
    pub plan: &'a Plan,
    pub spot: Spot,
    pub sensors: SensorsState,
    pub radio: Option<spur_platform::sensors::Radio>,
    pub window: super::window::WindowState,
    // why: the newer version the update checker found, or none.
    pub update: Option<Version>,
    pub offset_s: i32,
}

fn riding(snapshot: &Snapshot) -> Option<&WorkoutView> {
    snapshot.workout()
}

fn quiet(phase: &Phase) -> bool {
    matches!(
        phase,
        Phase::WaitingForZwift | Phase::Reconnecting | Phase::Connected
    )
}

// why: the same rule hides a menu row and makes its shortcut do nothing, so a stray press mid-workout can never restart it.
pub fn available(control: Control, input: &MenuInput<'_>) -> bool {
    let snapshot = input.snapshot;
    let view = riding(snapshot);
    match control {
        Control::Overlay => true,
        Control::Bar => !snapshot.hidden && !quiet(&snapshot.phase),
        Control::Start => {
            snapshot.interval.is_none() && input.plan.workout().is_some() && view.is_none()
        }
        Control::Next | Control::Ahead | Control::Back => view.is_some(),
        Control::Previous => view.is_some_and(|view| view.block > 0),
        Control::Confirm => {
            view.is_some_and(|view| view.certainty == spur_core::ride::Certainty::Estimated)
        }
    }
}

fn scan_row(sensors: SensorsState) -> MenuItem {
    match sensors {
        SensorsState::Scanning => MenuItem::new("stop-scan", "Stop scanning"),
        SensorsState::Joined => MenuItem::new("scan", "Scan for sensors · after Zwift has paired"),
        SensorsState::Released => {
            MenuItem::new("scan", "Scan for sensors · open Zwift first").enabled(false)
        }
        SensorsState::Unavailable => {
            MenuItem::new("scan", "Scan for sensors · Bluetooth unavailable").enabled(false)
        }
    }
}

fn floor(input: &MenuInput<'_>) -> Vec<MenuEntry> {
    [
        (Control::Start, "Start workout"),
        (Control::Next, "Next block"),
        (Control::Previous, "Previous block"),
        (Control::Ahead, "Move clock forward 1 second"),
        (Control::Back, "Move clock back 1 second"),
        (Control::Confirm, "Confirm countdown"),
    ]
    .into_iter()
    .filter(|(control, _)| available(*control, input))
    .map(|(control, title)| MenuEntry::Item(control.row(title)))
    .collect()
}

pub fn describe(input: &MenuInput<'_>) -> Vec<MenuEntry> {
    let (first, second) = status(input);
    let hidden = input.snapshot.hidden;
    let open = input.snapshot.bar.is_open();
    let mut entries = vec![
        MenuEntry::Header(first),
        MenuEntry::Header(second),
        MenuEntry::Separator,
        MenuEntry::Item(Control::Overlay.row(if hidden {
            "Show overlay"
        } else {
            "Hide overlay"
        })),
        MenuEntry::Item(
            Control::Bar
                .row(if open { "Close bar" } else { "Open bar" })
                .enabled(available(Control::Bar, input)),
        ),
    ];
    let floor = floor(input);
    if !floor.is_empty() {
        entries.push(MenuEntry::Separator);
        entries.extend(floor);
    }
    let spots = SPOTS
        .iter()
        .map(|spot| {
            let (id, title) = spot_row(*spot);
            SubEntry::Item(MenuItem::new(id, title).checked(*spot == input.spot))
        })
        .collect();
    entries.extend([
        MenuEntry::Separator,
        MenuEntry::Submenu {
            title: "Position".to_owned(),
            entries: spots,
        },
    ]);
    sources::append(&mut entries, input);
    entries.push(MenuEntry::Separator);
    // why: the row stays for as long as a newer version is known, during a workout and after Later, so the pill's notice is never the only way to update. With none known, the same place offers to look for one, in a build that has somewhere to look.
    let update = match input.update {
        Some(version) => Some(MenuItem::new(UPDATE_ROW, &words::update_to(version))),
        None => crate::UPDATE_FEED.map(|_| MenuItem::new(CHECK_ROW, "Check for updates…")),
    };
    entries.extend(update.map(MenuEntry::Item));
    entries.extend([
        MenuEntry::Item(MenuItem::new("settings", "Settings…").key(",", &[Modifier::Command])),
        MenuEntry::Separator,
        MenuEntry::Header(format!("{} {}", crate::TITLE, crate::VERSION)),
        MenuEntry::Item(MenuItem::new("quit", "Quit Musette").key("q", &[Modifier::Command])),
    ]);
    entries
}
