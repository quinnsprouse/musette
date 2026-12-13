use rune::LocalTime;
use spur_core::Version;
use spur_core::clock_text::{ClockParts, clock, clock_of_day_short, clock_parts, time_left};
use spur_core::ride::{NextBlock, NumbersOnly, TargetView, WorkoutView};
use spur_core::workout::{BlockKind, NumbersOnlyReason};
use spur_core::zone::Effort;

// why: every word the pill and bar show that the core's clock text does not already give.
pub const NEXT: &str = "Next";
pub const WATTS: &str = "W";
pub const AVERAGE: &str = "avg";
pub const AVERAGE_WATTS: &str = "avg W";
// why: the widest words a ride puts after power and heart rate, a three-digit target and a zone; their slots are measured to hold them.
pub const POWER_ROOM: &str = "/ 000 W";
pub const HEART_ROOM: &str = "Z0";
pub const ESTIMATED: &str = "Estimated";
// why: the quiet mark beside a countdown Musette only estimates: read as "about".
pub const ABOUT: &str = "~";
pub const RIDING: &str = "Riding";
pub const FREE_RIDE: &str = "Free ride";
pub const SEPARATOR: &str = " · ";
// why: a thin space between a time's digits and its smaller "h" or "m", set at the unit's size so it stays small.
pub const UNIT_SPACE: &str = "\u{2009}";
// why: the update notice's two actions, named as they are drawn.
pub const UPDATE: &str = "Update";
pub const LATER: &str = "Later";

// why: what the pill says of a newer version, in the app's own name: "Musette 0.5.0 is ready".
pub fn update_ready(version: Version) -> String {
    format!("{} {version} is ready", crate::TITLE)
}

// why: the same place on the pill once Update is pressed, until the app closes to open the new version.
pub fn updating_to(version: Version) -> String {
    format!("Updating to {version}…")
}

// why: the menu's row for the same version, which says what choosing it does.
pub fn update_to(version: Version) -> String {
    format!("Update {} to {version}", crate::TITLE)
}

pub fn numbers_only(why: &NumbersOnly) -> &'static str {
    match why {
        NumbersOnly::NoPlan => "No workout running",
        NumbersOnly::NotStarted => "Workout not started",
        NumbersOnly::CannotFollow { reason, .. } => match reason {
            NumbersOnlyReason::DistanceBlock => "Can't time a distance workout",
            NumbersOnlyReason::RouteBased => "Can't time a route workout",
            NumbersOnlyReason::NotFound => "No local workout file",
            NumbersOnlyReason::Unsupported => "Can't read this workout yet",
        },
    }
}

pub fn interval_status(
    why: &NumbersOnly,
    state: spur_core::zwift_hud::WindowState,
) -> &'static str {
    use spur_core::zwift_hud::WindowState;
    if !matches!(
        why,
        NumbersOnly::CannotFollow {
            reason: NumbersOnlyReason::NotFound,
            ..
        }
    ) {
        return numbers_only(why);
    }
    match state {
        WindowState::Unavailable => numbers_only(why),
        WindowState::Off => "Enable intervals in menu",
        WindowState::On => "Reading Zwift…",
        WindowState::Permission => "Allow screen access",
        WindowState::NoWindow => "Open Zwift’s window",
        WindowState::NoInterval => "Show workout in Zwift",
        WindowState::Failed => "Retry in Musette’s menu",
    }
}

pub fn kind_name(kind: BlockKind, effort: Option<Effort>) -> &'static str {
    match kind {
        BlockKind::WarmUp => Effort::WarmUp.name(),
        BlockKind::CoolDown => Effort::CoolDown.name(),
        BlockKind::Ramp => "Ramp",
        BlockKind::FreeRide => FREE_RIDE,
        BlockKind::Steady => effort.map_or(FREE_RIDE, Effort::name),
    }
}

pub fn erg(watts: u32) -> String {
    format!("ERG {watts} {WATTS}")
}

pub fn per_target(watts: u32) -> String {
    format!("/ {watts} {WATTS}")
}

pub fn per_cadence(rpm: u32) -> String {
    format!("/ {rpm}")
}

// why: where the block sits: its place in a set, the span a moving target covers, or its place in the workout.
pub fn place(view: &WorkoutView) -> String {
    let moving = view
        .target
        .filter(|target| target.start_watts != target.end_watts);
    if let Some(set) = view.set {
        format!("{} of {}", set.index, set.count)
    } else if let Some(TargetView {
        start_watts,
        end_watts,
        ..
    }) = moving
    {
        format!("{start_watts} to {end_watts} {WATTS}")
    } else {
        format!(
            "Block {} of {}",
            view.block.saturating_add(1),
            view.blocks()
        )
    }
}

pub fn next_detail(next: &NextBlock) -> String {
    let length = clock(u64::from(next.seconds));
    next.target_watts.map_or(length.clone(), |watts| {
        format!("{length} at {watts} {WATTS}")
    })
}

pub fn ridden(ms: u64) -> String {
    format!("{} ridden", clock(ms / 1_000))
}

// why: past 99:59 the time left is hours and minutes, a wider line; it drops "left" there, so the line stays as short as the widest minutes form whatever hour the workout ends at, and the caption beside it keeps its room.
pub fn left(seconds: u64) -> String {
    let length = match clock_parts(seconds) {
        ClockParts::MinutesSeconds { .. } => time_left(seconds),
        ClockParts::HoursMinutes { .. } => clock(seconds),
    };
    format!("{length}{SEPARATOR}ends ")
}

// why: the clock time the workout ends, in the Mac's own time zone; a pure function of the instant, so it reads no clock. It carries no am or pm, so the line fits under the profile whatever the hour.
pub fn clock_time(at_ms: u64) -> String {
    let local = LocalTime::at(i64::try_from(at_ms).unwrap_or(i64::MAX));
    let minutes = local.hour.saturating_mul(60).saturating_add(local.minute);
    clock_of_day_short(u16::try_from(minutes).unwrap_or(0))
}

pub fn blocks_done(done: usize, blocks: usize) -> String {
    format!("{done} of {blocks} blocks{SEPARATOR}")
}

pub fn kilojoules(kj: u32) -> String {
    format!("{kj} kJ")
}

pub fn average_power(watts: u32) -> String {
    format!("{watts} {WATTS}")
}
