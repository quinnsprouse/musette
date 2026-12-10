use super::panel::{SPOTS, Spot};
use spur_core::clock_text::{clock, clock_of_day};
use spur_core::ride::{NumbersOnly, Phase, RiderAction, Snapshot, Trim, WorkoutView};
use spur_core::workout::{NumbersOnlyReason, Plan};
use spur_core::zwift_log::SECONDS_PER_DAY;
use spur_platform::status_item::{MenuEntry, MenuItem, Modifier, SubEntry};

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
    Settings,
    Quit,
}

fn spot_row(spot: Spot) -> (&'static str, &'static str) {
    match spot {
        Spot::TopLeft => ("spot-top-left", "Top left"),
        Spot::TopCentre => ("spot-top-centre", "Top centre"),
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
        "settings" => Some(Choice::Settings),
        "quit" => Some(Choice::Quit),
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
        Control::Start => input.plan.workout().is_some() && view.is_none(),
        Control::Next | Control::Ahead | Control::Back => view.is_some(),
        Control::Previous => view.is_some_and(|view| view.block > 0),
        Control::Confirm => {
            view.is_some_and(|view| view.certainty == spur_core::ride::Certainty::Estimated)
        }
    }
}

fn plan_name(plan: &Plan) -> Option<String> {
    match plan {
        Plan::None => None,
        Plan::Timed(workout) => Some(workout.name().to_string()),
        Plan::NumbersOnly { name, .. } => Some(name.to_string()),
    }
}

fn ends_at(ends_at_ms: u64, offset_s: i32) -> String {
    let local = i64::try_from(ends_at_ms / 1_000)
        .unwrap_or(0)
        .saturating_add(i64::from(offset_s));
    let minutes = local.rem_euclid(i64::from(SECONDS_PER_DAY)) / 60;
    clock_of_day(u16::try_from(minutes).unwrap_or(0))
}

// why: two lines that say only what Musette knows, never more.
pub fn status(input: &MenuInput<'_>) -> (String, String) {
    let name = plan_name(input.plan);
    let chosen = || {
        name.clone()
            .unwrap_or_else(|| "No workout chosen".to_owned())
    };
    let text = |line: &str| line.to_owned();
    match &input.snapshot.phase {
        Phase::WaitingForZwift => (text("Waiting for Zwift"), chosen()),
        Phase::Reconnecting => (
            text("Zwift has closed"),
            text("Waiting for it to open again"),
        ),
        Phase::Connected => (text("Zwift connected"), chosen()),
        Phase::NumbersOnly(NumbersOnly::NoPlan) => (chosen(), text("Live numbers only")),
        Phase::NumbersOnly(NumbersOnly::NotStarted) => (chosen(), text("Not started")),
        Phase::NumbersOnly(NumbersOnly::CannotFollow { name, reason }) => {
            let why = match reason {
                NumbersOnlyReason::DistanceBlock => "Numbers only: it has distance blocks",
                NumbersOnlyReason::RouteBased => "Numbers only: it follows a route",
                NumbersOnlyReason::NotFound => "Numbers only: Musette can't find it",
                NumbersOnlyReason::Unsupported => {
                    "Numbers only: Musette can't read this workout yet"
                }
            };
            (name.to_string(), text(why))
        }
        Phase::Workout(view) => {
            let estimated = match view.certainty {
                spur_core::ride::Certainty::Estimated => " · estimated",
                spur_core::ride::Certainty::Known | spur_core::ride::Certainty::Unknown => "",
            };
            let block = format!(
                "Block {} of {} · ends {}{estimated}",
                view.block.saturating_add(1),
                view.blocks(),
                ends_at(view.ends_at_ms, input.offset_s)
            );
            (view.workout.name().to_string(), block)
        }
        Phase::Paused(view) => {
            let block = format!(
                "Paused · block {} of {}",
                view.block.saturating_add(1),
                view.blocks()
            );
            (view.workout.name().to_string(), block)
        }
        Phase::Finished(_) => (chosen(), text("Finished")),
        Phase::FreeRide(ride) => (
            text("Free ride"),
            format!("{} ridden", clock(ride.ridden_shown_s)),
        ),
    }
}

fn scan_row(sensors: SensorsState) -> MenuItem {
    match sensors {
        SensorsState::Scanning => MenuItem::new("stop-scan", "Stop scanning"),
        SensorsState::Joined => {
            MenuItem::new("scan", "Scan for sensors · only once Zwift is riding")
        }
        SensorsState::Released => {
            MenuItem::new("scan", "Scan for sensors · once Zwift is riding").enabled(false)
        }
        SensorsState::Unavailable => {
            MenuItem::new("scan", "Scan for sensors · needs the signed app").enabled(false)
        }
    }
}

fn floor(input: &MenuInput<'_>) -> Vec<MenuEntry> {
    [
        (Control::Start, "Start workout now"),
        (Control::Next, "Next block"),
        (Control::Previous, "Previous block"),
        (Control::Ahead, "Clock one second ahead"),
        (Control::Back, "Clock one second back"),
        (Control::Confirm, "The countdown is right"),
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
        MenuEntry::Item(scan_row(input.sensors)),
        MenuEntry::Separator,
        MenuEntry::Item(MenuItem::new("settings", "Settings…").key(",", &[Modifier::Command])),
        MenuEntry::Item(MenuItem::new("quit", "Quit Musette").key("q", &[Modifier::Command])),
    ]);
    entries
}
