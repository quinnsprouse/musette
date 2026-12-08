use super::{Entry, Kind, keys, metrics, source::reason};
use crate::{
    app,
    tokens::{self, Palette},
    ui::{self, Track},
};
use rune::{Align, El, row};
use spur_core::clock_text::{self, MISSING};

pub const TABLE: &str = "workouts-table";
const TRACKS: [Track; 4] = [
    Track::GrowFrom(metrics::COLUMN_NAME_MIN),
    Track::Fixed(metrics::COLUMN_LENGTH),
    Track::Fixed(metrics::COLUMN_BLOCKS),
    Track::GrowFrom(metrics::COLUMN_FOLLOW),
];

pub(super) fn length(entry: &Entry) -> Option<String> {
    match &entry.kind {
        Kind::Timed(workout) => Some(clock_text::clock(workout.total_ms() / 1_000)),
        Kind::NumbersOnly(_) | Kind::Unreadable(_) => None,
    }
}

pub(super) fn follows(entry: &Entry) -> String {
    match &entry.kind {
        Kind::Timed(_) => "Counts down".into(),
        Kind::NumbersOnly(why) => format!("Numbers only. {}.", reason(*why)),
        Kind::Unreadable(problem) => format!("Can't use it. {problem}"),
    }
}

fn blocks(entry: &Entry) -> Option<String> {
    match &entry.kind {
        Kind::Timed(workout) => Some(workout.len().to_string()),
        Kind::NumbersOnly(_) | Kind::Unreadable(_) => None,
    }
}

pub(super) fn optional(value: Option<String>, p: Palette) -> El {
    match value {
        Some(value) => ui::text_cell(value, p.secondary),
        None => ui::text_cell(MISSING, p.tertiary),
    }
}

fn cells(entry: &Entry, p: Palette) -> [El; 4] {
    [
        ui::title_cell(entry.name.to_string(), p),
        optional(length(entry), p),
        optional(blocks(entry), p).align(Align::End),
        ui::text_cell(follows(entry), p.secondary).pl(tokens::SPACE_4XL),
    ]
}

fn labels(p: Palette) -> El {
    ui::header_row(
        &TRACKS,
        [
            ui::column_header("column-name", "Workout", None, p),
            ui::column_header("column-length", "Length", None, p),
            row()
                .justify_end()
                .child(ui::column_header("column-blocks", "Blocks", None, p)),
            row().pl(tokens::SPACE_4XL).child(ui::column_header(
                "column-overlay",
                "Overlay",
                None,
                p,
            )),
        ],
        p,
    )
}

fn entry_row(s: &app::State, index: usize, p: Palette) -> El {
    let Some(entry) = s.screens.workouts.entry(index) else {
        return row();
    };
    let name = format!("{}, {}", entry.name, follows(entry));
    let item = ui::item(s, index, keys::within);
    ui::table_row(name, &TRACKS, cells(entry, p), Some(item), p)
}

pub(super) fn view(s: &app::State, p: Palette) -> El {
    let rows = ui::table_rows(
        TABLE,
        ui::RowKeys::of(s, keys::within_ref),
        tokens::ROW,
        move |s: &app::State, index| entry_row(s, index, p),
    );
    ui::data_table(TABLE, "Workouts", Some(s), Some(labels(p)), rows, p)
        .tab_index(1)
        .on_key(|s: &mut app::State, event, tx| keys::key(s, event, tx))
}
