use super::{WALL, act, bench, second};
use rune::{Key, KeyEvent, Mods};
use spur::app::ride::bench::{
    Act, OFF_TARGET_WATTS, SHIFT_STEP_S, STEP_S, Speed, WORKOUTS, key_act,
};
use spur::app::ride::{Overlay, SCRIPTS, board_config};
use spur_core::ride::{Phase, Sensor, Shown};

fn playing(o: &Overlay) -> bool {
    o.bench().is_some_and(|bench| bench.clock().playing())
}

fn speed(o: &Overlay) -> Option<Speed> {
    o.bench().map(|bench| bench.clock().speed())
}

fn first_from(o: &Overlay) -> u64 {
    o.bench()
        .and_then(|bench| bench.moments().first())
        .map_or(0, |moment| u64::from(moment.from()))
}

#[test]
fn the_workout_row_offers_every_script_once() {
    for script in SCRIPTS {
        let offered = WORKOUTS
            .iter()
            .filter(|workout| workout.script.name == script.name)
            .count();
        assert_eq!(offered, 1, "{}", script.name);
    }
    assert_eq!(WORKOUTS.len(), SCRIPTS.len());
}

#[test]
fn a_launch_plays_the_block_change_into_its_first_moment() {
    let o = bench();
    assert_eq!(o.bench().map(|b| b.script().name), Some("change"));
    // why: the bench is made at wall 0 and holds there until the window first reads its clock.
    assert_eq!(second(&o, 0), 1097, "three seconds before 18:20");
    assert!(playing(&o));
    assert_eq!(speed(&o), Some(Speed::One));
    assert_eq!(*o.ride().config(), board_config());
}

#[test]
fn choosing_a_workout_plays_into_its_first_moment() {
    let mut o = bench();
    for (index, workout) in WORKOUTS.iter().enumerate() {
        act(&mut o, Act::Speed(Speed::Sixteen), WALL);
        act(&mut o, Act::Workout(index), WALL);
        let name = workout.script.name;
        assert_eq!(o.bench().map(|b| b.script().name), Some(name));
        assert_eq!(second(&o, WALL), first_from(&o), "{name}");
        assert!(playing(&o), "{name}");
        assert_eq!(speed(&o), Some(Speed::One), "{name}");
    }
}

fn key(text: &str, shift: bool) -> KeyEvent {
    let key = match text {
        "left" => Key::Left,
        "right" => Key::Right,
        typed => Key::Text(typed.to_owned()),
    };
    KeyEvent {
        key,
        mods: Mods {
            shift,
            ..Mods::default()
        },
    }
}

#[test]
fn each_key_names_its_act() {
    assert_eq!(key_act(&key(" ", false)), Some(Act::Play));
    assert_eq!(key_act(&key("b", false)), Some(Act::Bar));
    assert_eq!(key_act(&key("B", true)), Some(Act::Bar));
    assert_eq!(key_act(&key("h", false)), Some(Act::Hide));
    assert_eq!(key_act(&key("right", false)), Some(Act::Step(STEP_S)));
    assert_eq!(
        key_act(&key("left", false)),
        Some(Act::Step(STEP_S.saturating_neg()))
    );
    assert_eq!(key_act(&key("right", true)), Some(Act::Step(SHIFT_STEP_S)));
    assert_eq!(
        key_act(&key("left", true)),
        Some(Act::Step(SHIFT_STEP_S.saturating_neg()))
    );
    assert_eq!(key_act(&key("x", false)), None);
    let held = KeyEvent {
        key: Key::Text("b".to_owned()),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    };
    assert_eq!(key_act(&held), None, "a shortcut is not the bench's");
}

fn by_key(o: &mut Overlay, text: &str, shift: bool) {
    let found = key_act(&key(text, shift));
    assert!(found.is_some(), "{text} is a bench key");
    if let Some(found) = found {
        act(o, found, WALL);
    }
}

#[test]
fn each_key_does_its_act() {
    let mut o = bench();
    by_key(&mut o, " ", false);
    assert!(!playing(&o), "Space pauses");
    let at = second(&o, WALL);
    by_key(&mut o, "right", false);
    assert_eq!(second(&o, WALL), at.saturating_add(1));
    by_key(&mut o, "right", true);
    assert_eq!(second(&o, WALL), at.saturating_add(11));
    by_key(&mut o, "left", false);
    assert_eq!(second(&o, WALL), at.saturating_add(10));
    by_key(&mut o, "left", true);
    assert_eq!(second(&o, WALL), at, "back is rebuilt");
    assert!(!playing(&o), "the arrows leave the clock as it was");
    by_key(&mut o, "b", false);
    assert!(o.snapshot().bar.is_open(), "B opens the bar");
    by_key(&mut o, "b", false);
    assert!(!o.snapshot().bar.is_open(), "and closes it");
    by_key(&mut o, "h", false);
    assert!(o.snapshot().hidden, "H hides");
    by_key(&mut o, "h", false);
    assert!(!o.snapshot().hidden, "and shows");
    by_key(&mut o, " ", false);
    assert!(playing(&o), "Space plays");
}

#[test]
fn a_hidden_pill_stays_hidden_across_a_jump() {
    let mut o = bench();
    act(&mut o, Act::Hide, WALL);
    act(&mut o, Act::Seek(600), WALL);
    assert!(o.snapshot().hidden);
    act(&mut o, Act::Moment(2), WALL);
    assert!(o.snapshot().hidden);
}

fn heart(o: &Overlay) -> Shown {
    o.snapshot().heart_rate
}

#[test]
fn a_muted_number_stays_muted_across_a_jump_and_comes_back_when_unmuted() {
    let mut o = bench();
    act(&mut o, Act::Play, WALL);
    assert!(matches!(heart(&o), Shown::Fresh(_)));
    act(&mut o, Act::Mute(Sensor::HeartRate), WALL);
    assert!(!matches!(heart(&o), Shown::Fresh(_)), "dropped at once");
    act(&mut o, Act::Seek(600), WALL);
    assert!(!matches!(heart(&o), Shown::Fresh(_)), "still dropped");
    assert!(
        matches!(o.snapshot().power, Shown::Fresh(_)),
        "power keeps coming"
    );
    act(&mut o, Act::Mute(Sensor::HeartRate), WALL);
    act(&mut o, Act::Step(10), WALL);
    assert!(
        matches!(heart(&o), Shown::Fresh(_)),
        "back with the next one"
    );
}

#[test]
fn zwift_pokes_pause_resume_quit_and_come_back() {
    let mut o = bench();
    act(&mut o, Act::Play, WALL);
    act(&mut o, Act::ZwiftMenu, WALL);
    assert!(matches!(o.snapshot().phase, Phase::Paused(_)));
    act(&mut o, Act::ZwiftMenu, WALL);
    assert!(matches!(o.snapshot().phase, Phase::Workout(_)));
    act(&mut o, Act::ZwiftQuits, WALL);
    assert!(matches!(o.snapshot().phase, Phase::Reconnecting));
    act(&mut o, Act::ZwiftQuits, WALL);
    assert!(!matches!(o.snapshot().phase, Phase::Reconnecting));
}

#[test]
fn skipping_moves_to_the_next_block_and_an_odd_target_makes_it_estimated() {
    let mut o = bench();
    act(&mut o, Act::Play, WALL);
    let block = |o: &Overlay| o.snapshot().workout().map(|view| view.block);
    let was = block(&o).unwrap_or(0);
    act(&mut o, Act::Skip, WALL);
    assert_eq!(block(&o), Some(was.saturating_add(1)));
    const { assert!(OFF_TARGET_WATTS > spur_core::ride::TARGET_NOTICE_TOLERANCE_WATTS) };
    act(&mut o, Act::OffTarget, WALL);
    let certainty = o.snapshot().workout().map(|view| view.certainty);
    assert_eq!(certainty, Some(spur_core::ride::Certainty::Estimated));
}
