use super::{Entry, Kind, list, metrics, service, source::reason};
use crate::{
    app,
    tokens::{self, Palette},
    ui::{self, Track, label},
};
use rune::{Align, El, col, row};
use spur_core::{
    clock_text,
    workout::{Block, BlockKind, Workout},
    zone::{Ftp, PowerZone},
};
use std::borrow::Cow;

pub const BLOCKS: &str = "blocks-table";
const TRACKS: [Track; 4] = [
    Track::GrowFrom(metrics::COLUMN_BLOCK_MIN),
    Track::Fixed(metrics::COLUMN_BLOCK_LENGTH),
    Track::Fixed(metrics::COLUMN_SHARE),
    Track::Fixed(metrics::COLUMN_WATTS),
];

fn kind(block: &Block) -> String {
    let name = match (block.kind, block.target) {
        (BlockKind::WarmUp, _) => "Warm-up",
        (BlockKind::CoolDown, _) => "Cool-down",
        (BlockKind::FreeRide, _) => "Free ride",
        (BlockKind::Ramp, _) => "Ramp",
        (BlockKind::Steady, Some(target)) => PowerZone::for_permille(target.start_permille).name(),
        (BlockKind::Steady, None) => "Steady",
    };
    match block.set {
        Some(set) => format!("{name}, {} of {}", set.index, set.count),
        None => name.into(),
    }
}

fn percent(permille: u32) -> u32 {
    permille.saturating_add(5) / 10
}

// why: one value for a flat block, start to end for one that moves.
fn span(block: &Block, show: impl Fn(u32) -> String) -> Option<String> {
    let target = block.target?;
    if target.start_permille == target.end_permille {
        return Some(show(target.start_permille));
    }
    Some(format!(
        "{} to {}",
        show(target.start_permille),
        show(target.end_permille)
    ))
}

fn block_row(workout: &Workout, index: usize, ftp: Ftp, p: Palette) -> El {
    let Some(block) = workout.block(index) else {
        return row();
    };
    let share = span(block, |permille| format!("{}%", percent(permille)));
    let watts = span(block, |permille| format!("{} W", ftp.watts_at(permille)));
    let name = format!("Block {}, {}", index.saturating_add(1), kind(block));
    let cells = [
        ui::text_cell(kind(block), p.text),
        ui::text_cell(clock_text::clock(u64::from(block.seconds)), p.secondary),
        list::optional(share, p).align(Align::End),
        list::optional(watts, p).align(Align::End),
    ];
    ui::table_row(name, &TRACKS, cells, None, p)
}

fn labels(p: Palette) -> El {
    let end = |key: &str, name: &str| {
        row()
            .justify_end()
            .child(ui::column_header(key, name, None, p))
    };
    ui::header_row(
        &TRACKS,
        [
            ui::column_header("column-block", "Block", None, p),
            ui::column_header("column-block-length", "Length", None, p),
            end("column-share", "Of FTP"),
            end("column-watts", "Watts"),
        ],
        p,
    )
}

fn blocks(workout: &Workout, p: Palette) -> El {
    let keys = ui::RowKeys::own(workout.len(), |_: &app::State, index| {
        Cow::Owned(format!("block-{index}"))
    });
    let rows = ui::table_rows(BLOCKS, keys, tokens::ROW, move |s: &app::State, index| {
        let workout = s.screens.workouts.chosen_entry().map(|entry| &entry.kind);
        match workout {
            Some(Kind::Timed(workout)) => block_row(workout, index, app::ftp(&s.preferences), p),
            Some(Kind::NumbersOnly(_) | Kind::Unreadable(_)) | None => row(),
        }
    });
    ui::data_table(BLOCKS, "Blocks", None, Some(labels(p)), rows, p)
}

fn text(value: impl Into<String>, p: Palette) -> El {
    label(value, tokens::TEXT_M, tokens::WEIGHT_REGULAR, p.secondary)
        .w_full()
        .px(tokens::SPACE_3XL)
        .wrap()
}

fn heading(entry: &Entry, p: Palette) -> El {
    let clear = ui::press(service::clear);
    row()
        .w_full()
        .px(tokens::SPACE_3XL)
        .items_center()
        .gap(tokens::SPACE_XL)
        .child(
            label(
                entry.name.to_string(),
                tokens::TEXT_L,
                tokens::WEIGHT_SEMIBOLD,
                p.text,
            )
            .key("workout-name")
            .role("heading")
            .grow(1.0)
            .min_w(0.0)
            .wrap(),
        )
        .child(ui::secondary_button(
            "clear-workout",
            "Clear choice",
            clear,
            p,
        ))
}

fn chosen(entry: &Entry, ftp: Ftp, p: Palette) -> Vec<El> {
    let about = match &entry.kind {
        Kind::Timed(workout) => {
            let length = list::length(entry).unwrap_or_default();
            let summary = format!(
                "{length}, {} blocks, at an FTP of {} W",
                workout.len(),
                ftp.watts()
            );
            return vec![heading(entry, p), text(summary, p), blocks(workout, p)];
        }
        Kind::NumbersOnly(why) => format!(
            "The overlay shows your numbers but can't count this one down. {}.",
            reason(*why)
        ),
        Kind::Unreadable(problem) => format!("Musette can't use {}. {problem}", entry.id),
    };
    vec![heading(entry, p), text(about, p)]
}

pub(super) fn view(s: &app::State, p: Palette) -> El {
    let children = match s.screens.workouts.chosen_entry() {
        Some(entry) => chosen(entry, app::ftp(&s.preferences), p),
        None => vec![
            label(
                "Following Zwift",
                tokens::TEXT_L,
                tokens::WEIGHT_SEMIBOLD,
                p.text,
            )
            .role("heading")
            .px(tokens::SPACE_3XL),
            text(
                "The overlay follows the workout you start in Zwift. Choose one here only to follow a different one.",
                p,
            ),
        ],
    };
    col()
        .key("workout-detail")
        .role("complementary")
        .label("Chosen workout")
        .w(metrics::DETAIL_WIDTH)
        .h_full()
        .pt(tokens::SPACE_XXL)
        .gap(tokens::SPACE_XL)
        .box_shadow(p.leading_hairline(p.line))
        .children(children)
}
