use super::{WALL, act, bench, later, second};
use spur::app::ride::bench::{Act, MIN_LENGTH_S, Speed, Timeline};
use spur::app::ride::script;

fn timeline(name: &str) -> Option<Timeline> {
    let found = script(name);
    assert!(found.is_some(), "no script {name}");
    found.map(|script| Timeline::of(script, 0))
}

#[test]
fn a_point_on_the_track_is_the_whole_second_under_it() {
    let Some(change) = timeline("change") else {
        return;
    };
    let length = change.length_s;
    assert_eq!(length, 1860, "the blocks run to 31:00");
    let width = 900.0;
    assert_eq!(change.second_at(0.0, width), 0);
    assert_eq!(change.second_at(width, width), length);
    assert_eq!(change.second_at(width / 2.0, width), length / 2);
    assert_eq!(change.second_at(-40.0, width), 0, "left of the track");
    assert_eq!(change.second_at(width + 40.0, width), length, "right of it");
    assert_eq!(change.second_at(10.0, 0.0), 0, "before any layout");
}

#[test]
fn the_track_draws_each_block_and_one_with_none_draws_a_plain_track() {
    let Some(change) = timeline("change") else {
        return;
    };
    assert_eq!(change.bars.len(), 11);
    assert_eq!(
        change.offset_s, 0,
        "Zwift's start line is stamped at second 0"
    );
    let Some(floor) = timeline("floor") else {
        return;
    };
    assert_eq!(floor.offset_s, 3, "the rider pressed start at second 3");
    let Some(waiting) = timeline("waiting") else {
        return;
    };
    assert!(waiting.bars.is_empty());
    assert_eq!(waiting.length_s, MIN_LENGTH_S);
}

#[test]
fn a_scrub_lands_on_its_second_and_keeps_the_clock_as_it_was() {
    let mut o = bench();
    act(&mut o, Act::Play, WALL);
    act(&mut o, Act::Seek(600), WALL);
    assert_eq!(second(&o, WALL), 600);
    assert_eq!(
        o.bench().map(|bench| bench.clock().playing()),
        Some(false),
        "paused before, paused after"
    );
}

#[test]
fn the_clock_pauses_at_the_timelines_end_and_play_starts_over() {
    let mut o = bench();
    let end = o.bench().map_or(0, |bench| bench.timeline().length_s);
    act(&mut o, Act::Seek(end.saturating_sub(2)), WALL);
    act(&mut o, Act::Speed(Speed::Sixteen), WALL);
    let playing = |o: &spur::app::ride::Overlay| o.bench().is_some_and(|b| b.clock().playing());
    assert!(playing(&o));
    let after = WALL.saturating_add(60_000);
    later(&mut o, after);
    assert!(!playing(&o), "paused at the end");
    assert_eq!(second(&o, after), u64::from(end));
    assert_eq!(second(&o, after.saturating_add(60_000)), u64::from(end));
    act(&mut o, Act::Play, after);
    assert!(playing(&o));
    assert_eq!(second(&o, after), 0, "from the start again");
}
