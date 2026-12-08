use super::{WALL, act, bench, later, second};
use spur::app::ride::bench::{
    Act, Kind, LEAD_S, Moment, Speed, TURN_WINDOW_S, WORKOUTS, chip_name, moments,
};
use spur::app::ride::{Face, Overlay, Script, board_config, fixture_with, script};

fn named(name: &str) -> Option<&'static Script> {
    let found = script(name);
    assert!(found.is_some(), "no script {name}");
    found
}

fn kind(script: &Script, second: u32) -> Kind {
    let overlay = fixture_with(script, second, board_config());
    Kind::of(&Face::with_plan(overlay.snapshot(), overlay.ride().plan()))
}

fn changes_at(script: &Script, second: u32) -> bool {
    second > 0 && kind(script, second) != kind(script, second.saturating_sub(1))
}

// why: a turn is a second where the kind of face changes, or, when nothing changed in the window before the story's second, that second itself.
fn assert_turns(script: &Script, found: &[Moment]) {
    for moment in found {
        if moment.turn == moment.second && !changes_at(script, moment.turn) {
            let earliest = moment.second.saturating_sub(TURN_WINDOW_S);
            let quiet = (earliest..=moment.second).all(|at| !changes_at(script, at));
            assert!(quiet, "{} has a change it missed", moment.name);
        } else {
            assert!(
                changes_at(script, moment.turn),
                "{} turns at {} with no change",
                moment.name,
                moment.turn
            );
            let after = moment.turn.saturating_add(1)..=moment.second;
            assert!(
                after.clone().all(|at| !changes_at(script, at)),
                "{} has a later change in {after:?}",
                moment.name
            );
        }
    }
}

#[test]
fn the_block_change_moments_turn_where_the_overlay_changes_in_kind() {
    let Some(change) = named("change") else {
        return;
    };
    let found = moments(change);
    let names: Vec<&str> = found.iter().map(|moment| moment.name).collect();
    assert_eq!(
        names,
        [
            "Recovering",
            "Bar opens",
            "Next block starts",
            "Bar folds away",
            "Nudge up"
        ]
    );
    let turns: Vec<u32> = found.iter().map(|moment| moment.turn).collect();
    assert_eq!(turns, [1100, 1130, 1140, 1148, 1203]);
    assert_turns(change, &found);
}

#[test]
fn the_finish_moments_turn_where_the_overlay_changes_in_kind() {
    let Some(finish) = named("finish") else {
        return;
    };
    let found = moments(finish);
    let turns: Vec<(&str, u32)> = found
        .iter()
        .map(|moment| (moment.name, moment.turn))
        .collect();
    assert_eq!(
        turns,
        [
            ("Last seconds", 560),
            ("Tally", 570),
            ("Finish bar", 570),
            ("Done", 590),
            ("After the finish", 630),
        ]
    );
    assert_turns(finish, &found);
}

#[test]
fn every_workouts_moments_are_in_time_order_and_turn_at_or_before_their_second() {
    for workout in &WORKOUTS {
        let found = moments(workout.script);
        assert!(!found.is_empty(), "{} has no moment", workout.chip);
        assert!(found.is_sorted_by_key(|moment| moment.second));
        for moment in &found {
            assert!(moment.turn <= moment.second, "{}", moment.name);
            assert!(moment.second.saturating_sub(moment.turn) <= TURN_WINDOW_S);
        }
    }
}

#[test]
fn a_chip_reads_the_story_names_last_part_without_its_number() {
    assert_eq!(chip_name("Overlay/Change/2 Bar opens"), "Bar opens");
    assert_eq!(
        chip_name("Overlay/Free ride/After the finish"),
        "After the finish"
    );
    assert_eq!(chip_name("Overlay/Quiet/VO2 max"), "VO2 max");
}

fn bar_open(o: &Overlay) -> bool {
    o.snapshot().bar.is_open()
}

#[test]
fn playing_into_a_moment_starts_three_seconds_before_its_turn_at_1x_and_plays() {
    let mut o = bench();
    act(&mut o, Act::Speed(Speed::Sixteen), WALL);
    act(&mut o, Act::Play, WALL);
    act(&mut o, Act::Moment(1), WALL);
    assert_eq!(second(&o, WALL), u64::from(1130 - LEAD_S));
    let clock = o.bench().map(|bench| *bench.clock());
    assert_eq!(clock.map(|clock| clock.speed()), Some(Speed::One));
    assert_eq!(clock.map(|clock| clock.playing()), Some(true));
    assert!(!bar_open(&o), "the pill, before its change");
    later(&mut o, WALL.saturating_add(2_000));
    assert!(!bar_open(&o));
    later(&mut o, WALL.saturating_add(3_000));
    assert!(bar_open(&o), "the bar opens three seconds in");
    let current = o
        .bench()
        .and_then(|bench| bench.current(second(&o, WALL.saturating_add(3_000))));
    assert_eq!(current, Some(1), "its chip is marked");
}

#[test]
fn a_moment_at_the_start_plays_from_the_start() {
    let mut o = bench();
    let waiting = WORKOUTS
        .iter()
        .position(|workout| workout.script.name == "waiting");
    act(&mut o, Act::Workout(waiting.unwrap_or(0)), WALL);
    act(&mut o, Act::Moment(0), WALL);
    assert_eq!(second(&o, WALL), 0);
}
