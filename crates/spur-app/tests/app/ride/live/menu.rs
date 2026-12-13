use spur::app::ride::{CHORDS, Control, MenuInput, SensorsState, Spot, available, status};
use spur_core::clock_text::clock_of_day;
use spur_core::ride::{Config, Event, Ride, RiderAction, Snapshot};
use spur_core::workout::{Block, Plan, Workout};
use std::sync::Arc;

pub const T0: u64 = 1_800_000_000_000;

fn ride() -> Ride {
    // why: no stop rule, so a ride with no power readings still counts as riding, not stopped.
    Ride::new(Config {
        stop: None,
        ..Config::default()
    })
}

fn plan(blocks: u32) -> Plan {
    let workout = Workout::new(
        "Made-up 3 × 5",
        (0..blocks).map(|_| Block::steady(300, 900)).collect(),
    );
    assert!(workout.is_ok());
    workout.map_or(Plan::None, |workout| Plan::Timed(Arc::new(workout)))
}

pub struct Case {
    pub ride: Ride,
    pub plan: Plan,
}

impl Case {
    pub fn new(blocks: u32) -> Case {
        Case {
            ride: ride(),
            plan: plan(blocks),
        }
    }

    pub fn apply(mut self, event: Event) -> Case {
        if let Event::PlanChosen { plan, .. } = &event {
            self.plan = plan.clone();
        }
        self.ride.apply(event);
        self
    }

    pub fn zwift(self) -> Case {
        self.apply(Event::ZwiftConnected { at_ms: T0 })
    }

    pub fn chosen(self) -> Case {
        let plan = self.plan.clone();
        self.apply(Event::PlanChosen { plan, at_ms: T0 })
    }

    pub fn press(self, action: RiderAction, at_ms: u64) -> Case {
        self.apply(Event::Rider { action, at_ms })
    }

    pub fn snapshot(&self) -> Snapshot {
        self.ride.snapshot(T0.saturating_add(10_000))
    }
}

pub fn input<'a>(snapshot: &'a Snapshot, plan: &'a Plan) -> MenuInput<'a> {
    MenuInput {
        snapshot,
        plan,
        spot: Spot::TopCentre,
        sensors: SensorsState::Joined,
        radio: None,
        window: Default::default(),
        update: None,
        offset_s: 0,
    }
}

fn shown(case: &Case) -> (Vec<Control>, (String, String)) {
    let snapshot = case.snapshot();
    let plan = case.ride.plan().clone();
    let input = input(&snapshot, &plan);
    let controls = CHORDS
        .iter()
        .map(|(control, ..)| *control)
        .filter(|control| available(*control, &input))
        .collect();
    (controls, status(&input))
}

pub fn text(line: &str) -> String {
    line.to_owned()
}

#[test]
fn before_zwift_the_menu_says_it_is_waiting() {
    let (controls, lines) = shown(&Case::new(3));
    assert_eq!(
        lines,
        (text("Waiting for Zwift"), text("No workout running"))
    );
    assert_eq!(controls, vec![Control::Overlay]);
    let (controls, lines) = shown(&Case::new(3).chosen());
    assert_eq!(lines, (text("Waiting for Zwift"), text("Made-up 3 × 5")));
    assert!(controls.contains(&Control::Start));
}

#[test]
fn with_zwift_and_no_workout_it_shows_numbers_only() {
    let (controls, lines) = shown(&Case::new(3).zwift());
    assert_eq!(
        lines,
        (text("No workout running"), text("Live numbers only"))
    );
    assert_eq!(controls, vec![Control::Bar, Control::Overlay]);
}

#[test]
fn a_workout_not_yet_started_offers_start_only() {
    let (controls, lines) = shown(&Case::new(3).zwift().chosen());
    assert_eq!(lines, (text("Made-up 3 × 5"), text("Not started")));
    assert_eq!(
        controls,
        vec![Control::Bar, Control::Overlay, Control::Start]
    );
}

#[test]
fn a_started_workout_offers_the_floor_and_says_where_it_is() {
    let case = Case::new(3).zwift().chosen().press(RiderAction::Start, T0);
    let snapshot = case.snapshot();
    let ends = snapshot
        .workout()
        .map(|view| view.ends_at_ms)
        .unwrap_or_default();
    let minutes = u16::try_from(ends / 1_000 % 86_400 / 60).unwrap_or_default();
    let (controls, lines) = shown(&case);
    assert_eq!(
        lines,
        (
            text("Made-up 3 × 5"),
            format!("Block 1 of 3 · ends {} · estimated", clock_of_day(minutes))
        )
    );
    assert_eq!(
        controls,
        vec![
            Control::Bar,
            Control::Overlay,
            Control::Next,
            Control::Ahead,
            Control::Back,
            Control::Confirm
        ]
    );
}

#[test]
fn previous_shows_after_the_first_block_and_confirm_goes_once_confirmed() {
    let case = Case::new(3)
        .zwift()
        .chosen()
        .press(RiderAction::Start, T0)
        .press(RiderAction::NextBlock, T0.saturating_add(1_000))
        .press(RiderAction::Confirm, T0.saturating_add(2_000));
    let (controls, lines) = shown(&case);
    assert!(lines.1.starts_with("Block 2 of 3 · ends "), "{}", lines.1);
    assert!(!lines.1.ends_with("estimated"));
    assert!(controls.contains(&Control::Previous));
    assert!(!controls.contains(&Control::Confirm));
    assert!(!controls.contains(&Control::Start));
}

#[test]
fn a_finished_workout_offers_start_again() {
    let case = Case::new(1)
        .zwift()
        .chosen()
        .press(RiderAction::Start, T0)
        .press(RiderAction::NextBlock, T0.saturating_add(1_000));
    let (controls, lines) = shown(&case);
    assert_eq!(lines, (text("Made-up 3 × 5"), text("Finished")));
    assert!(controls.contains(&Control::Start));
    assert!(!controls.contains(&Control::Next));
}

#[test]
fn when_zwift_closes_the_bar_row_is_off() {
    let case = Case::new(3)
        .zwift()
        .apply(Event::ZwiftDisconnected { at_ms: T0 });
    let (controls, lines) = shown(&case);
    assert_eq!(
        lines,
        (text("Zwift closed"), text("Waiting for it to open again"))
    );
    assert!(!controls.contains(&Control::Bar));
}
