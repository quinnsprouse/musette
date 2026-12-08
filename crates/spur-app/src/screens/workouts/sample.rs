use super::{Entry, Kind, Place, source::sort};
use spur_core::workout::{Block, NumbersOnlyReason, Workout};
use std::sync::Arc;

fn timed(place: Place, file: &str, name: &str, blocks: Vec<Block>) -> Option<Entry> {
    let workout = Workout::new(name, blocks).ok()?;
    Some(Entry::new(
        place,
        file,
        Some(name),
        Kind::Timed(Arc::new(workout)),
    ))
}

fn intervals(seconds: u32, permille: u32, rest: u32, count: u32) -> Vec<Block> {
    (1..=count)
        .flat_map(|index| {
            [
                Block::steady(seconds, permille).in_set(index, count),
                Block::steady(rest, 500),
            ]
        })
        .collect()
}

fn workout(blocks: impl IntoIterator<Item = Block>) -> Vec<Block> {
    let mut all = vec![Block::warm_up(600, 450, 750)];
    all.extend(blocks);
    all.push(Block::cool_down(300, 650, 400));
    all
}

// why: what a scene shows in place of Zwift's folder: made-up workouts in the shapes the folder holds.
pub(super) fn timed_entries() -> Vec<Entry> {
    [
        timed(
            Place::Custom,
            "threshold-5x4.zwo",
            "Threshold 5 × 4",
            workout(intervals(240, 1_000, 120, 5)),
        ),
        timed(
            Place::Custom,
            "sweet-spot.zwo",
            "Sweet spot 3 × 10",
            workout(intervals(600, 900, 300, 3)),
        ),
        timed(
            Place::Custom,
            "easy-hour.zwo",
            "Easy hour",
            vec![Block::steady(3_600, 600)],
        ),
        timed(
            Place::Downloaded,
            "over-unders.zwo",
            "Over-unders",
            workout(intervals(60, 1_100, 60, 8)),
        ),
        timed(
            Place::Custom,
            "ramp-test.zwo",
            "Ramp test",
            vec![Block::ramp(1_200, 500, 1_300), Block::free_ride(300)],
        ),
        timed(
            Place::Downloaded,
            "tempo-blocks.zwo",
            "Tempo blocks",
            workout(intervals(900, 820, 300, 2)),
        ),
        timed(
            Place::Custom,
            "vo2-short.zwo",
            "VO2 max shorts",
            workout(intervals(30, 1_200, 30, 10)),
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub(super) fn awkward_entries() -> Vec<Entry> {
    vec![
        Entry::new(
            Place::Downloaded,
            "harbour-loop.zwo",
            Some("Harbour loop"),
            Kind::NumbersOnly(NumbersOnlyReason::RouteBased),
        ),
        Entry::new(
            Place::Custom,
            "ten-k.zwo",
            Some("Ten kilometres steady"),
            Kind::NumbersOnly(NumbersOnlyReason::DistanceBlock),
        ),
        Entry::new(
            Place::Custom,
            "half-saved.zwo",
            None,
            Kind::Unreadable("This isn't a Zwift workout file.".into()),
        ),
        Entry::new(
            Place::Custom,
            "tempo-run.zwo",
            Some("Tempo run"),
            Kind::Unreadable("It's a running workout.".into()),
        ),
    ]
}

pub(super) fn sorted(mut entries: Vec<Entry>) -> Arc<[Entry]> {
    sort(&mut entries);
    Arc::from(entries)
}

pub(super) fn entries() -> Arc<[Entry]> {
    sorted(timed_entries())
}

// why: the list at its bound, for the heaviest scene and the performance check.
pub(super) fn full(count: usize) -> Arc<[Entry]> {
    let shapes = timed_entries();
    let entries = (0..count).filter_map(|index| {
        let shape = shapes.get(index.checked_rem(shapes.len()).unwrap_or(0))?;
        let file = format!("workout-{index:03}.zwo");
        let name = format!("{} {}", shape.name, index.saturating_add(1));
        Some(Entry::new(
            Place::Custom,
            &file,
            Some(&name),
            shape.kind.clone(),
        ))
    });
    sorted(entries.collect())
}
