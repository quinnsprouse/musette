#![forbid(unsafe_code)]

use spur_core::numeric_text::{Cell, Glyph, Rolling, Turn};

fn shown(cells: &[Cell]) -> String {
    cells
        .iter()
        .map(|cell| cell.now.map_or('_', |glyph| glyph.c))
        .collect()
}

fn left(cells: &[Cell]) -> String {
    cells
        .iter()
        .map(|cell| cell.was.map_or('_', |glyph| glyph.c))
        .collect()
}

fn pairs(turns: impl Iterator<Item = Option<Turn>>) -> Vec<Option<(u16, u16)>> {
    turns
        .map(|turn| turn.map(|Turn { rank, of }| (rank, of)))
        .collect()
}

fn came(cells: &[Cell]) -> Vec<Option<(u16, u16)>> {
    pairs(
        cells
            .iter()
            .map(|cell| cell.now.and_then(|glyph| glyph.came)),
    )
}

fn went(cells: &[Cell]) -> Vec<Option<(u16, u16)>> {
    pairs(
        cells
            .iter()
            .map(|cell| cell.was.and_then(|glyph| glyph.went)),
    )
}

fn simply_there(glyph: Glyph) -> bool {
    glyph.came.is_none() && glyph.went.is_none()
}

#[test]
fn a_number_that_is_simply_there_has_nothing_arriving_or_leaving() {
    let rolling = Rolling::of("12:34");
    let cells = rolling.cells();
    assert_eq!(shown(&cells), "12:34");
    assert_eq!(left(&cells), "_____");
    assert!(cells.iter().all(|cell| cell.now.is_some_and(simply_there)));
}

#[test]
fn the_same_text_changes_nothing() {
    let mut rolling = Rolling::of("12:34");
    let before = rolling.clone();
    assert!(!rolling.turn("12:34"));
    assert_eq!(rolling, before);
}

#[test]
fn one_changed_digit_rolls_alone_and_the_rest_keep_their_names() {
    let mut rolling = Rolling::of("12:34");
    let before = rolling.cells();
    assert!(rolling.turn("12:33"));
    let cells = rolling.cells();
    assert_eq!(shown(&cells), "12:33");
    assert_eq!(left(&cells), "____4");
    let kept = |cells: &[Cell]| -> Vec<u32> {
        cells
            .iter()
            .take(4)
            .filter_map(|cell| cell.now)
            .map(|glyph| glyph.id)
            .collect()
    };
    assert_eq!(kept(&cells), kept(&before));
    assert_eq!(came(&cells), [None, None, None, None, Some((0, 1))]);
    assert_eq!(went(&cells), [None, None, None, None, Some((0, 1))]);
    let old = before
        .last()
        .and_then(|cell| cell.now)
        .map(|glyph| glyph.id);
    assert_eq!(
        cells.last().and_then(|cell| cell.was).map(|glyph| glyph.id),
        old
    );
    assert_ne!(
        cells.last().and_then(|cell| cell.now).map(|glyph| glyph.id),
        old
    );
}

#[test]
fn everything_between_the_shared_start_and_the_shared_end_rolls() {
    let mut rolling = Rolling::of("111");
    assert!(rolling.turn("212"));
    let cells = rolling.cells();
    assert_eq!(left(&cells), "111");
    assert_eq!(came(&cells), [Some((0, 3)), Some((1, 3)), Some((2, 3))]);
    assert_eq!(went(&cells), [Some((0, 3)), Some((1, 3)), Some((2, 3))]);
    let mut rolling = Rolling::of("12:09");
    assert!(rolling.turn("11:59"));
    let cells = rolling.cells();
    assert_eq!(left(&cells), "_2:0_");
    assert_eq!(
        came(&cells),
        [None, Some((0, 3)), Some((1, 3)), Some((2, 3)), None]
    );
}

#[test]
fn a_number_that_loses_a_digit_keeps_its_units_in_place() {
    let mut rolling = Rolling::of("10:00");
    assert!(rolling.turn("9:59"));
    let cells = rolling.cells();
    assert_eq!(shown(&cells), "_9:59");
    assert_eq!(left(&cells), "10:00");
    assert_eq!(went(&cells).last(), Some(&Some((4, 5))));
    assert_eq!(came(&cells).last(), Some(&Some((3, 4))));
}

#[test]
fn the_next_change_forgets_what_left_before_it() {
    let mut rolling = Rolling::of("0:10");
    assert!(rolling.turn("0:09"));
    assert!(rolling.turn("0:08"));
    let cells = rolling.cells();
    assert_eq!(shown(&cells), "0:08");
    assert_eq!(left(&cells), "___9");
    assert_eq!(came(&cells), [None, None, Some((0, 2)), Some((0, 1))]);
    assert_eq!(went(&cells), [None, None, None, Some((0, 1))]);
}

#[test]
fn a_number_shown_somewhere_new_is_simply_there_under_new_names() {
    let mut rolling = Rolling::of("0:10");
    assert!(rolling.turn("0:09"));
    let before: Vec<u32> = rolling
        .cells()
        .iter()
        .flat_map(|cell| [cell.now, cell.was])
        .flatten()
        .map(|glyph| glyph.id)
        .collect();
    rolling.put("0:09");
    assert_eq!(rolling.text(), "0:09");
    let cells = rolling.cells();
    assert!(
        cells
            .iter()
            .all(|cell| cell.was.is_none() && cell.now.is_some_and(simply_there))
    );
    assert!(
        cells
            .iter()
            .filter_map(|cell| cell.now)
            .all(|glyph| !before.contains(&glyph.id))
    );
}

#[test]
fn a_kept_digit_that_changes_place_is_simply_there() {
    let mut rolling = Rolling::of("59");
    assert!(rolling.turn("19"));
    assert!(rolling.turn("199"));
    let cells = rolling.cells();
    assert_eq!(shown(&cells), "199");
    assert_eq!(came(&cells), [None, None, Some((0, 1))]);
}

#[test]
fn a_digit_that_leaves_keeps_how_it_arrived() {
    let mut rolling = Rolling::of("0:10");
    assert!(rolling.turn("0:09"));
    assert!(rolling.turn("0:08"));
    let left = rolling.cells().last().and_then(|cell| cell.was);
    assert_eq!(left.map(|glyph| glyph.c), Some('9'));
    assert_eq!(
        left.and_then(|glyph| glyph.came),
        Some(Turn { rank: 1, of: 2 })
    );
    assert_eq!(
        left.and_then(|glyph| glyph.went),
        Some(Turn { rank: 0, of: 1 })
    );
}
