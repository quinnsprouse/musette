use super::{
    super::{
        buttons::{Pin, pin_toggle},
        controls::label,
        press::Press,
        selection::Item,
        table::{
            RowKeys, SortMark, Track, card, column_header, data_table, header_row, table_row,
            table_rows, text_cell, title_cell,
        },
    },
    idle, metrics, sorted,
};
use crate::tokens::{self, Palette};
use rune::{El, col, row};

const TRACKS: [Track; 3] = [
    Track::Grow,
    Track::Fixed(metrics::ZONE),
    Track::Fixed(metrics::LENGTH),
];

const WORKOUTS: [(&str, &str, &str); metrics::TABLE_ROWS] = [
    ("Threshold 5x4", "Threshold", "45 min"),
    ("Sweet Spot Ladder", "Sweet spot", "1 h 05"),
];

const TABLE: &str = "gallery-table";

// why: the first row's pin is pinned; the second's is unavailable, as an unpinned pin is once every pin is used.
fn pin<S: 'static>(index: usize, name: &str, p: Palette) -> El {
    let pinned = index == 0;
    let toggle = idle::<S>().when(pinned);
    let pin = Pin {
        pinned,
        row_selected: !pinned,
    };
    pin_toggle(format!("gallery-pin-{index}"), name, pin, toggle, p)
}

fn workout_row<S: 'static>(index: usize, p: Palette) -> El {
    let Some((name, zone, length)) = WORKOUTS.get(index).copied() else {
        return row();
    };
    let cells = [
        row()
            .items_center()
            .children([pin::<S>(index, name, p), title_cell(name, p)]),
        text_cell(zone, p.secondary),
        text_cell(length, p.secondary),
    ];
    table_row(name, &TRACKS, cells, None, p)
}

fn table<S: 'static>(p: Palette) -> El {
    let header = header_row(
        &TRACKS,
        [
            row().pl(tokens::PIN_SLOT).child(column_header(
                "gallery-column-name",
                "Workout",
                sorted::<S>(SortMark::Ascending),
                p,
            )),
            column_header(
                "gallery-column-zone",
                "Zone",
                sorted::<S>(SortMark::Sortable),
                p,
            ),
            column_header(
                "gallery-column-length",
                "Length",
                sorted::<S>(SortMark::Sortable),
                p,
            ),
        ],
        p,
    );
    let keys = RowKeys::own(WORKOUTS.len(), |_: &S, index| {
        format!("gallery-row-{index}").into()
    });
    let rows = table_rows(TABLE, keys, tokens::ROW, move |_: &S, index| {
        workout_row::<S>(index, p)
    });
    col()
        .w(metrics::PANEL)
        .h(metrics::TABLE)
        .radius(tokens::RADIUS_PANEL)
        .clip_rounded(tokens::RADIUS_PANEL)
        .fill(p.panel)
        .box_shadow(p.hairline(p.card_border))
        .child(data_table(TABLE, "Workouts", None, Some(header), rows, p))
}

fn workout_card(index: usize, selected: bool, p: Palette) -> El {
    let (name, zone, length) = WORKOUTS.get(index).copied().unwrap_or_default();
    let top = row().center().child(label(
        name.chars().take(1).collect::<String>(),
        tokens::TEXT_XS,
        tokens::WEIGHT_REGULAR,
        p.muted,
    ));
    let body = col().gap(tokens::SPACE_XXS).children([
        label(name, tokens::TEXT_L, tokens::WEIGHT_SEMIBOLD, p.text).truncate(),
        text_cell(zone, p.secondary),
        label(length, tokens::TEXT_S, tokens::WEIGHT_REGULAR, p.tertiary),
    ]);
    let item = Item {
        key: format!("gallery-card-{index}"),
        selected,
        press: Press::OFF,
    };
    card(name, item, top, body, p)
}

pub(super) fn tables<S: 'static>(p: Palette) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gaps(tokens::SPACE_XXL, tokens::SPACE_XXL)
        .items_start()
        .children([
            table::<S>(p),
            row()
                .w(metrics::PANEL)
                .gap(tokens::SPACE_XXL)
                .children([workout_card(0, true, p), workout_card(1, false, p)]),
        ])
}
