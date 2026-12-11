use super::menu::{Case, T0, input, text};
use spur::app::ride::{
    CHORDS, Choice, Control, MenuInput, SPOTS, SensorsState, Spot, choice, describe,
};
use spur_core::ride::{Event, OverlayRequest, RiderAction};
use spur_core::workout::Plan;
use spur_platform::status_item::{MenuEntry, SubEntry, check_menu};

fn titles(entries: &[MenuEntry]) -> Vec<String> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            MenuEntry::Item(item) => Some(item.title.clone()),
            MenuEntry::Submenu { title, .. } => Some(title.clone()),
            MenuEntry::Header(_) | MenuEntry::Separator => None,
        })
        .collect()
}

#[test]
fn the_whole_menu_for_a_hidden_overlay_mid_workout() {
    let case = Case::new(3)
        .zwift()
        .chosen()
        .press(RiderAction::Start, T0)
        .apply(Event::Overlay {
            request: OverlayRequest::Hide,
            at_ms: T0,
        });
    let snapshot = case.snapshot();
    let plan = case.ride.plan().clone();
    let entries = describe(&input(&snapshot, &plan));
    assert!(check_menu(&entries).is_ok());
    assert_eq!(
        titles(&entries),
        vec![
            "Show overlay",
            "Open bar",
            "Next block",
            "Move clock forward 1 second",
            "Move clock back 1 second",
            "Confirm countdown",
            "Position",
            "Scan for sensors · after Zwift has paired",
            "Check for updates…",
            "Settings…",
            "Quit Musette",
        ]
    );
    let version = format!("{} {}", spur::TITLE, spur::VERSION);
    assert!(
        entries
            .iter()
            .any(|entry| matches!(entry, MenuEntry::Header(line) if *line == version)),
        "the menu says which version is running"
    );
    let bar = entries.iter().find_map(|entry| match entry {
        MenuEntry::Item(item) if item.id == "bar" => Some(item.enabled),
        MenuEntry::Item(_)
        | MenuEntry::Header(_)
        | MenuEntry::Separator
        | MenuEntry::Submenu { .. } => None,
    });
    assert_eq!(
        bar,
        Some(false),
        "the bar cannot open while the overlay is hidden"
    );
}

#[test]
fn every_row_resolves_to_what_it_does_and_the_spot_is_ticked() {
    let case = Case::new(3).zwift().chosen().press(RiderAction::Start, T0);
    let snapshot = case.snapshot();
    let plan = case.ride.plan().clone();
    let entries = describe(&input(&snapshot, &plan));
    let mut ids = Vec::new();
    for entry in &entries {
        match entry {
            MenuEntry::Item(item) => ids.push(item.id.clone()),
            MenuEntry::Submenu { entries, .. } => {
                for sub in entries {
                    if let SubEntry::Item(item) = sub {
                        assert_eq!(item.checked, item.id == "spot-top-centre", "{}", item.id);
                        ids.push(item.id.clone());
                    }
                }
            }
            MenuEntry::Header(_) | MenuEntry::Separator => {}
        }
    }
    for id in &ids {
        assert!(choice(id).is_some(), "{id}");
    }
    assert_eq!(choice("next"), Some(Choice::Control(Control::Next)));
    assert_eq!(choice("check-updates"), Some(Choice::Check));
    assert_eq!(choice("nothing"), None);
}

#[test]
fn the_position_rows_offer_the_top_centre_and_every_corner() {
    assert_eq!(SPOTS.len(), 5);
    for (id, spot) in [
        ("spot-top-left", Spot::TopLeft),
        ("spot-top-centre", Spot::TopCentre),
        ("spot-top-right", Spot::TopRight),
        ("spot-bottom-left", Spot::BottomLeft),
        ("spot-bottom-right", Spot::BottomRight),
    ] {
        assert!(SPOTS.contains(&spot));
        assert_eq!(choice(id), Some(Choice::Spot(spot)));
    }
}

#[test]
fn the_scan_row_carries_its_warning_and_follows_the_sensors() {
    let snapshot = Case::new(3).zwift().snapshot();
    let plan = Plan::None;
    let scan = |sensors| {
        let entries = describe(&MenuInput {
            sensors,
            ..input(&snapshot, &plan)
        });
        entries.into_iter().find_map(|entry| match entry {
            MenuEntry::Item(item) if item.id.contains("scan") => Some((item.id, item.enabled)),
            MenuEntry::Item(_)
            | MenuEntry::Header(_)
            | MenuEntry::Separator
            | MenuEntry::Submenu { .. } => None,
        })
    };
    assert_eq!(scan(SensorsState::Joined), Some((text("scan"), true)));
    assert_eq!(
        scan(SensorsState::Scanning),
        Some((text("stop-scan"), true))
    );
    assert_eq!(scan(SensorsState::Released), Some((text("scan"), false)));
    assert_eq!(scan(SensorsState::Unavailable), Some((text("scan"), false)));
}

#[test]
fn every_chord_parses_is_distinct_and_needs_control_and_option() {
    for (control, chord, key) in CHORDS {
        assert!(chord.parse::<rune::Shortcut>().is_ok(), "{chord}");
        assert!(chord.starts_with("ctrl+alt+"), "{chord}");
        assert!(!key.is_empty(), "{control:?}");
    }
    for (n, (control, chord, _)) in CHORDS.iter().enumerate() {
        let again = CHORDS.iter().skip(n.saturating_add(1));
        assert!(
            again.clone().all(|(other, ..)| other != control),
            "{control:?}"
        );
        assert!(again.clone().all(|(_, other, _)| other != chord), "{chord}");
    }
    assert_eq!(CHORDS.len(), 8);
}

#[test]
fn a_known_version_takes_the_place_of_the_check_for_one() {
    let snapshot = Case::new(3).zwift().snapshot();
    let plan = Plan::None;
    let rows = |update| {
        titles(&describe(&MenuInput {
            update,
            ..input(&snapshot, &plan)
        }))
    };
    let check = text("Check for updates…");
    assert!(rows(None).contains(&check));
    let known = rows(Some(spur_core::Version(9, 0, 0)));
    assert!(!known.contains(&check));
    assert!(known.iter().any(|title| title.contains("9.0.0")));
}
