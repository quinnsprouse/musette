mod numbered;

use crate::support::Folder;
use rune::Tx;
use spur::app::ride::{
    Finder, LogSource, Names, Overlay, Picked, WORKOUTS_WAIT_MS, name_key, now_ms, words,
};
use spur_core::ride::{Config, Event, NumbersOnly, Phase, Sensor};
use spur_core::workout::{Block, NumbersOnlyReason, Plan, Workout};
use spur_core::zwift_log::CivilDate;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Arc;

// why: the two lines are from a live ride with Zwift 1.126.
const NAMED: &str = "Short Endurance with Beginner Cadence Intervals";
const NAME_LINE: &str = "INFO LEVEL: [Workouts] WorkoutDatabase::SetActiveWorkout(Short Endurance with Beginner Cadence Intervals)";
const START_LINE: &str = "INFO LEVEL: [GameState] Starting Workout. {workoutID: 2325055092, workoutUniqueID: \"f8cab111-bece-4334-969e-f650239e4b80\"}";
const SOURCE: &str = "test";

fn stamped(at_s: u64, line: &str) -> String {
    let of_day = at_s % 86_400;
    format!(
        "[{}:{:02}:{:02}] {line}\n",
        of_day / 3_600,
        of_day % 3_600 / 60,
        of_day % 60
    )
}

// why: a made-up log in Zwift's format, dated and stamped in UTC from `from_s`. The reader stamps each line's arrival with the real clock, so the lines are written as old as the test needs them against that clock.
fn log(from_s: u64, lines: &[(u64, &str)]) -> String {
    let days = i64::try_from(from_s / 86_400).unwrap_or_default();
    let date = CivilDate::from_days_since_epoch(days);
    assert!(date.is_some());
    let (year, month, day) = date.map_or((0, 0, 0), |date| (date.year(), date.month(), date.day()));
    let opened = format!("Log Time: 0:00:00 {year:04}-{month:02}-{day:02}");
    let mut text = stamped(from_s, &opened);
    for (after_s, line) in lines {
        text.push_str(&stamped(from_s.saturating_add(*after_s), line));
    }
    text
}

fn append(folder: &Folder, at_s: u64, line: &str) {
    let file = OpenOptions::new().append(true).open(folder.file("Log.txt"));
    assert!(file.is_ok());
    if let Ok(mut file) = file {
        assert!(file.write_all(stamped(at_s, line).as_bytes()).is_ok());
    }
}

fn ago(seconds: u64) -> u64 {
    (now_ms() / 1_000).saturating_sub(seconds)
}

// why: no stop rule, so a ride with no power readings still counts as riding, not stopped. Zwift was found a minute ago, as on a live launch with Zwift running, so the pill is past saying so.
fn reading(folder: &Folder) -> Overlay {
    let config = Config {
        stop: None,
        ..Config::default()
    };
    let source = LogSource::open(folder.path(), true, 0, 0);
    let mut overlay = Overlay::new(config, now_ms()).with_log(source, false);
    overlay.apply(Event::ZwiftConnected {
        at_ms: now_ms().saturating_sub(60_000),
    });
    overlay
}

fn timed(name: &str) -> Plan {
    let workout = Workout::new(name, vec![Block::steady(300, 600), Block::steady(600, 900)]);
    assert!(workout.is_ok());
    workout.map_or(Plan::None, |workout| Plan::Timed(Arc::new(workout)))
}

fn listed(workouts: &[(&str, &Plan)]) -> Arc<dyn Finder> {
    Arc::new(Names::new(
        workouts.iter().map(|(name, plan)| (*name, (*plan).clone())),
    ))
}

fn block_and_left(overlay: &Overlay) -> Option<(usize, u64)> {
    let view = overlay.snapshot().workout()?;
    Some((view.block, view.block_left_shown_s))
}

fn cannot_find(name: &str) -> Phase {
    Phase::NumbersOnly(NumbersOnly::CannotFollow {
        name: Arc::from(name),
        reason: NumbersOnlyReason::NotFound,
    })
}

#[test]
fn the_workout_zwift_names_is_followed_from_its_start_line_with_nothing_chosen() {
    let folder = Folder::new("ride-follow-live");
    let from_s = ago(60);
    folder.write("Log.txt", &log(from_s, &[]));
    let mut overlay = reading(&folder);
    let mut tx = Tx::default();
    let plan = timed("Made up");
    let spelled = "  short ENDURANCE with beginner   cadence intervals ";
    overlay.offer_workouts(SOURCE, listed(&[(spelled, &plan)]), &mut tx);
    assert_eq!(overlay.ride().plan(), &Plan::None);

    append(&folder, from_s.saturating_add(20), NAME_LINE);
    overlay.read_log(&mut tx);
    assert_eq!(overlay.logged().name.as_deref(), Some(NAMED));
    assert_eq!(overlay.ride().plan(), &plan);
    assert_eq!(
        overlay.snapshot().phase,
        Phase::NumbersOnly(NumbersOnly::NotStarted)
    );

    append(&folder, from_s.saturating_add(29), START_LINE);
    overlay.read_log(&mut tx);
    let at = block_and_left(&overlay);
    assert!(
        matches!(at, Some((0, left)) if (255..=270).contains(&left)),
        "31 seconds into the first block of 300, got {at:?}"
    );
}

// why: opened in the middle of a ride, the log is read from the top. The workout has to be in place before the start and pause lines, which a ride with no workout drops.
#[test]
fn a_ride_joined_part_way_finds_its_workout_before_its_start_and_pause_lines() {
    let folder = Folder::new("ride-follow-joined");
    let lines = [
        (0, NAME_LINE),
        (9, START_LINE),
        (109, "PAUSE WORKOUT REQUEST"),
        (159, "RESUME WORKOUT REQUEST"),
    ];
    folder.write("Log.txt", &log(ago(500), &lines));
    let mut overlay = reading(&folder).awaiting_workouts(now_ms());
    let mut tx = Tx::default();
    overlay.read_log(&mut tx);
    assert_eq!(overlay.logged().name, None, "the log waits for the list");

    let plan = timed("Made up");
    overlay.offer_workouts(SOURCE, listed(&[(NAMED, &plan)]), &mut tx);
    assert_eq!(overlay.ride().plan(), &plan);
    let at = block_and_left(&overlay);
    assert!(
        matches!(at, Some((1, left)) if (440..=462).contains(&left)),
        "491 seconds since the start less 50 paused is 141 into the second block of 600, got {at:?}"
    );
}

#[test]
fn the_log_is_read_once_the_wait_is_over_even_if_no_list_came() {
    let folder = Folder::new("ride-follow-wait");
    folder.write("Log.txt", &log(ago(30), &[(0, NAME_LINE)]));
    let now = now_ms();
    let mut overlay = reading(&folder).awaiting_workouts(now);
    overlay.tick(now);
    assert_eq!(overlay.logged().name, None);
    overlay.tick(now.saturating_add(WORKOUTS_WAIT_MS));
    assert_eq!(overlay.logged().name.as_deref(), Some(NAMED));
    assert_eq!(overlay.snapshot().phase, cannot_find(NAMED));
}

#[test]
fn a_named_workout_nothing_has_keeps_the_numbers_and_says_it_cannot_be_found() {
    let folder = Folder::new("ride-follow-unknown");
    folder.write("Log.txt", &log(ago(40), &[(0, NAME_LINE), (9, START_LINE)]));
    let mut overlay = reading(&folder);
    let mut tx = Tx::default();
    let plan = timed("Made up");
    overlay.offer_workouts(SOURCE, listed(&[("Another workout", &plan)]), &mut tx);
    assert_eq!(overlay.snapshot().phase, cannot_find(NAMED));
    let said = match &overlay.snapshot().phase {
        Phase::NumbersOnly(why) => words::numbers_only(why),
        Phase::WaitingForZwift
        | Phase::Reconnecting
        | Phase::Connected
        | Phase::Workout(_)
        | Phase::Paused(_)
        | Phase::Finished(_)
        | Phase::FreeRide(_) => "",
    };
    assert_eq!(said, "Can't find this workout");
    let power = Event::Reading {
        sensor: Sensor::Power,
        value: 180,
        at_ms: now_ms(),
    };
    overlay.take(power, &mut tx);
    assert_eq!(overlay.snapshot().power.value(), Some(180));

    overlay.offer_workouts(SOURCE, listed(&[(NAMED, &plan)]), &mut tx);
    let at = block_and_left(&overlay);
    assert!(
        matches!(at, Some((0, left)) if (255..=270).contains(&left)),
        "a workout that appears later is followed from the start line, got {at:?}"
    );
}

#[test]
fn a_choice_made_by_hand_after_the_name_wins_until_zwift_names_another() {
    let folder = Folder::new("ride-follow-override");
    let from_s = ago(40);
    folder.write("Log.txt", &log(from_s, &[(0, NAME_LINE), (9, START_LINE)]));
    let mut overlay = reading(&folder);
    let mut tx = Tx::default();
    let (named, second, hand) = (timed("Named"), timed("Second"), timed("By hand"));
    let list = listed(&[(NAMED, &named), ("Second", &second)]);
    overlay.offer_workouts(SOURCE, Arc::clone(&list), &mut tx);
    assert_eq!(overlay.ride().plan(), &named);

    overlay.choose(hand.clone(), Picked::Now, &mut tx);
    assert_eq!(overlay.ride().plan(), &hand);
    let at = block_and_left(&overlay);
    assert!(
        matches!(at, Some((0, _))),
        "Zwift's start is kept, got {at:?}"
    );
    overlay.offer_workouts(SOURCE, list, &mut tx);
    assert_eq!(overlay.ride().plan(), &hand, "a reload leaves the choice");

    overlay.choose(Plan::None, Picked::Now, &mut tx);
    assert_eq!(
        overlay.ride().plan(),
        &named,
        "clearing follows Zwift again"
    );

    overlay.choose(hand.clone(), Picked::Now, &mut tx);
    overlay.choose(Plan::None, Picked::Earlier, &mut tx);
    assert_eq!(overlay.ride().plan(), &named, "so does its file going");

    overlay.choose(hand.clone(), Picked::Now, &mut tx);
    let next = "WorkoutDatabase::SetActiveWorkout(Second)";
    append(&folder, from_s.saturating_add(30), next);
    overlay.read_log(&mut tx);
    assert_eq!(overlay.ride().plan(), &second);
}

#[test]
fn an_earlier_choice_gives_way_to_the_workout_zwift_names_found_or_not() {
    let folder = Folder::new("ride-follow-earlier");
    let from_s = ago(40);
    folder.write("Log.txt", &log(from_s, &[]));
    let mut overlay = reading(&folder);
    let mut tx = Tx::default();
    let (named, saved) = (timed("Named"), timed("Saved"));
    overlay.choose(saved.clone(), Picked::Earlier, &mut tx);
    overlay.offer_workouts(SOURCE, listed(&[(NAMED, &named)]), &mut tx);
    assert_eq!(overlay.ride().plan(), &saved, "nothing named yet");

    append(&folder, from_s.saturating_add(10), NAME_LINE);
    overlay.read_log(&mut tx);
    assert_eq!(overlay.ride().plan(), &named);
    overlay.choose(saved.clone(), Picked::Earlier, &mut tx);
    assert_eq!(overlay.ride().plan(), &named, "the list loading again");

    let unknown = "WorkoutDatabase::SetActiveWorkout(Nothing has this name)";
    append(&folder, from_s.saturating_add(20), unknown);
    overlay.read_log(&mut tx);
    let unfound = Plan::NumbersOnly {
        name: Arc::from("Nothing has this name"),
        reason: NumbersOnlyReason::NotFound,
    };
    assert_eq!(
        overlay.ride().plan(),
        &unfound,
        "a choice made for an earlier ride is not followed for another workout"
    );
    overlay.choose(saved.clone(), Picked::Now, &mut tx);
    assert_eq!(overlay.ride().plan(), &saved, "one made now is");
}

#[test]
fn names_match_whatever_their_case_and_spacing_and_the_first_of_two_is_kept() {
    assert_eq!(name_key("  Made\tUp   RIDE \r"), "made up ride");
    let (first, second) = (timed("First"), timed("Second"));
    let names = Names::new([("Made Up Ride", first.clone()), ("made  up ride", second)]);
    assert_eq!(names.len(), 1);
    assert_eq!(names.find(" MADE UP  ride"), Some(first));
    assert_eq!(names.find("Made Up"), None);
    assert!(Names::default().is_empty());
}
