use super::{
    NAME_LINE, NAMED, SOURCE, START_LINE, ago, append, block_and_left, log, reading, timed,
};
use crate::support::Folder;
use rune::Tx;
use spur::app::ride::{Finder, Names, Picked, now_ms};
use spur_core::workout::Plan;
use std::sync::Arc;

// why: a source that also knows one workout by the number Zwift's log prints, as the workouts Zwift ships do.
struct Numbered {
    names: Names,
    id: &'static str,
    plan: Plan,
}

impl Finder for Numbered {
    fn find(&self, name: &str) -> Option<Plan> {
        self.names.find(name)
    }

    fn find_id(&self, id: &str) -> Option<Plan> {
        (id == self.id).then(|| self.plan.clone())
    }
}

const STARTED_ID: &str = "2325055092";

// why: several of Zwift's own workouts share a name, so the name alone can pick the wrong one; the number on the start line is exact.
#[test]
fn the_number_on_the_start_line_finds_the_workout_over_one_that_shares_its_name() {
    let folder = Folder::new("ride-follow-numbered");
    let from_s = ago(60);
    folder.write("Log.txt", &log(from_s, &[]));
    let mut overlay = reading(&folder);
    let mut tx = Tx::default();
    let (shared, exact, second) = (timed("Shared"), timed("Exact"), timed("Second"));
    let source = Numbered {
        names: Names::new([(NAMED, shared.clone()), ("Second", second.clone())]),
        id: STARTED_ID,
        plan: exact.clone(),
    };
    overlay.offer_workouts(SOURCE, Arc::new(source), &mut tx);

    append(&folder, from_s.saturating_add(20), NAME_LINE);
    overlay.read_log(&mut tx);
    assert_eq!(overlay.ride().plan(), &shared, "only the name is known");

    append(&folder, from_s.saturating_add(29), START_LINE);
    overlay.read_log(&mut tx);
    assert_eq!(overlay.logged().hash.as_deref(), Some(STARTED_ID));
    assert_eq!(overlay.ride().plan(), &exact);
    let at = block_and_left(&overlay);
    assert!(
        matches!(at, Some((0, left)) if (255..=270).contains(&left)),
        "31 seconds into the first block of 300, got {at:?}"
    );

    append(&folder, from_s.saturating_add(40), NAME_LINE);
    overlay.read_log(&mut tx);
    assert_eq!(overlay.ride().plan(), &exact, "named again, the same one");

    let next = "WorkoutDatabase::SetActiveWorkout(Second)";
    append(&folder, from_s.saturating_add(50), next);
    overlay.read_log(&mut tx);
    assert_eq!(
        overlay.ride().plan(),
        &second,
        "the number belonged to the workout before"
    );
}

// why: opened in the middle of a ride of one of Zwift's own workouts, with a file of another name chosen earlier.
#[test]
fn a_ride_joined_part_way_is_found_by_number_when_no_name_matches() {
    let folder = Folder::new("ride-follow-numbered-joined");
    let lines = [(0, NAME_LINE), (9, START_LINE)];
    folder.write("Log.txt", &log(ago(100), &lines));
    let mut overlay = reading(&folder).awaiting_workouts(now_ms());
    let mut tx = Tx::default();
    let (saved, exact) = (timed("Saved"), timed("Exact"));
    overlay.choose(saved, Picked::Earlier, &mut tx);
    let source = Numbered {
        names: Names::default(),
        id: STARTED_ID,
        plan: exact.clone(),
    };
    overlay.offer_workouts(SOURCE, Arc::new(source), &mut tx);
    assert_eq!(overlay.ride().plan(), &exact);
    let at = block_and_left(&overlay);
    assert!(
        matches!(at, Some((0, left)) if (195..=215).contains(&left)),
        "91 seconds into the first block of 300, got {at:?}"
    );
}
