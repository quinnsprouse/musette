use super::{
    controls::label,
    icons,
    press::Press,
    selection::{Item, Selection},
    shell::framed,
};
use crate::tokens::{self, Palette};
use rune::{Color, El, GrowthSpec, ScrollSpec, Tx, col, icon, row};
use std::borrow::Cow;

const ROW_LEADING: f32 = tokens::SPACE_3XL;

#[derive(Clone, Copy)]
pub enum Track {
    Fixed(f32),
    Grow,
    GrowFrom(f32),
}

impl Track {
    const fn least(self) -> f32 {
        match self {
            Track::Fixed(width) | Track::GrowFrom(width) => width,
            Track::Grow => 0.0,
        }
    }
}

// why: the narrowest a row of these tracks can be before a column gives up its width, padding included.
pub const fn row_width(tracks: &[Track]) -> f32 {
    match tracks {
        [] => ROW_LEADING + tokens::ROW_TRAILING,
        [first, rest @ ..] => first.least() + row_width(rest),
    }
}

fn tracked<const N: usize>(tracks: &[Track; N], cells: [El; N]) -> El {
    row()
        .w_full()
        .pl(ROW_LEADING)
        .pr(tokens::ROW_TRAILING)
        .items_center()
        .children(tracks.iter().zip(cells).map(|(track, cell)| match track {
            Track::Fixed(width) => cell.w(*width),
            Track::Grow => cell.grow(1.0).min_w(0.0),
            Track::GrowFrom(least) => cell.grow(1.0).min_w(*least),
        }))
}

fn part(table: &str, name: &str) -> String {
    format!("{table}-{name}")
}

pub fn table_labels(table: &str) -> String {
    part(table, "labels")
}

pub fn scroll_to_top(tx: &mut Tx, table: &str) {
    tx.scroll_to_instant(part(table, "viewport"), 0.0, 0.0);
}

// why: a row of a list that selects is given its `Item`, which draws it selected and selects it on a press; a read-only list's rows have none.
pub fn table_row<const N: usize>(
    name: impl Into<String>,
    tracks: &[Track; N],
    cells: [El; N],
    item: Option<Item>,
    p: Palette,
) -> El {
    let row = tracked(tracks, cells.map(|cell| cell.role("cell")))
        .role("row")
        .label(name)
        .h(tokens::ROW)
        .box_shadow(p.hairline(p.row_line));
    let Some(item) = item else {
        return row;
    };
    let row = row.hover_group().focus_selected(item.selected);
    let row = if item.selected {
        row.fill(p.selected).hover(p.selected)
    } else {
        row.hover(p.hover)
    };
    item.press.wire(row)
}

pub fn title_cell(value: impl Into<String>, p: Palette) -> El {
    label(value, tokens::TEXT_L, tokens::WEIGHT_MEDIUM, p.text).truncate()
}

pub fn text_cell(value: impl Into<String>, color: Color) -> El {
    label(value, tokens::TEXT_CELL, tokens::WEIGHT_REGULAR, color).truncate()
}

pub fn header_row<const N: usize>(tracks: &[Track; N], cells: [El; N], p: Palette) -> El {
    tracked(tracks, cells)
        .role("row")
        .h(tokens::COLUMN_LABELS)
        .box_shadow(p.hairline(p.line))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortMark {
    Sortable,
    Ascending,
    Descending,
}

// why: a column that sorts shows its mark and says what pressing it does; one that doesn't has neither.
pub struct Sorting {
    pub mark: SortMark,
    pub press: Press,
}

pub fn column_header(key: impl Into<String>, name: &str, sort: Option<Sorting>, p: Palette) -> El {
    let header = row()
        .key(key)
        .role("columnheader")
        .label(name)
        .h(tokens::COLUMN_LABELS)
        .items_center()
        .gap(tokens::SPACE_XS);
    let Some(Sorting { mark, press }) = sort else {
        return header.child(label(name, tokens::TEXT_S, tokens::WEIGHT_MEDIUM, p.column));
    };
    let (glyph, active, rotation, sorted) = match mark {
        SortMark::Sortable => (&icons::SORTABLE, false, 0.0, None),
        SortMark::Ascending => (&icons::ASCENDING, true, 0.0, Some(true)),
        SortMark::Descending => (&icons::ASCENDING, true, std::f32::consts::PI, Some(false)),
    };
    let header = header
        .sorted(sorted)
        .focusable(true)
        .focus_ring(tokens::FOCUS_WIDTH, tokens::FOCUS_OFFSET, p.accent)
        .child(label(
            name,
            tokens::TEXT_S,
            tokens::WEIGHT_MEDIUM,
            press.ink(if active { p.text } else { p.column }, p),
        ))
        .child(
            icon(glyph, tokens::ICON_XS)
                .color(press.ink(if active { p.text } else { p.muted }, p))
                .icon_rotation(rotation),
        );
    press.wire(header)
}

type Key<S> = Box<dyn for<'a> Fn(&'a S, usize) -> Cow<'a, str>>;

// why: how many rows a table has and each one's key. A list that selects takes both from its `Selection`, found in the state by `within`, so the active row and the row a key reveals are rows it draws; a read-only list gives its own.
pub struct RowKeys<S> {
    count: usize,
    key: Key<S>,
}

impl<S: 'static> RowKeys<S> {
    pub fn of<T: Selection + 'static>(list: &T, within: fn(&S) -> &T) -> RowKeys<S> {
        let shape = list.shape();
        RowKeys {
            count: shape.rows.div_ceil(shape.columns.max(1)),
            key: Box::new(move |s, row| Cow::Owned(within(s).row_key(row))),
        }
    }

    pub fn own(
        count: usize,
        key: impl for<'a> Fn(&'a S, usize) -> Cow<'a, str> + 'static,
    ) -> RowKeys<S> {
        RowKeys {
            count,
            key: Box::new(key),
        }
    }
}

pub fn table_rows<S: 'static>(
    table: &str,
    keys: RowKeys<S>,
    height: f32,
    build: impl Fn(&S, usize) -> El + 'static,
) -> El {
    col()
        .key(part(table, "rows"))
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(keys.count, height, keys.key, build)
}

// why: a table with a selection is one Tab stop that names its selected item as the active row; a read-only one takes no focus.
pub fn data_table(
    table: &str,
    name: &str,
    selection: Option<&dyn Selection>,
    header: Option<El>,
    rows: El,
    p: Palette,
) -> El {
    let viewport = col()
        .key(part(table, "viewport"))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(rows);
    let grid = col()
        .key(table)
        .role("grid")
        .label(name)
        .w_full()
        .grow(1.0)
        .min_h(0.0);
    let grid = match selection {
        Some(list) => {
            let grid =
                grid.focusable(true)
                    .focus_ring(tokens::BORDER_S, -tokens::BORDER_S, p.accent);
            match list.selected_index() {
                Some(index) => grid.active_descendant(list.item_key(index)),
                None => grid,
            }
        }
        None => grid,
    };
    grid.children(header.map(|header| header.key(table_labels(table))))
        .child(viewport)
}

pub fn card(name: impl Into<String>, item: Item, top: El, body: El, p: Palette) -> El {
    let edge = if item.selected {
        p.accent
    } else {
        p.card_border
    };
    let card = framed(col(), edge)
        .key(item.key)
        .role("row")
        .label(name)
        .focus_selected(item.selected)
        .grow(1.0)
        .min_w(0.0)
        .h(tokens::CARD_HEIGHT)
        .hover_group()
        .fill(p.panel)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .clip_rounded(tokens::RADIUS_CARD_INNER)
                .children([
                    top.w_full()
                        .h(tokens::CARD_TOP)
                        .fill(p.card_top)
                        .box_shadow(p.hairline(p.line)),
                    body.px(tokens::SPACE_XXL)
                        .pt(tokens::SPACE_L)
                        .pb(tokens::SPACE_XL),
                ]),
        );
    item.press.wire(card)
}
