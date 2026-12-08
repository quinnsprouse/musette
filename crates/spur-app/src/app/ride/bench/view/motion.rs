use super::super::state::Bench;
use super::super::{Act, Tune};
use super::deck::{act, controls, line, segments};
use crate::app::ride::overlay::Overlay;
use crate::app::ride::{Knob, Slow, Turn};
use crate::tokens::{self, Palette};
use crate::ui;
use rune::{El, col, row};

fn tune(change: Tune) -> ui::Press {
    act(Act::Motion(change))
}

fn stepper(index: usize, knob: Knob, o: &Overlay, p: Palette) -> El {
    let value = knob.shown(o.tuning().value(knob));
    let name = knob.label();
    let lower = ui::secondary_button(
        format!("bench-knob-{index}-down"),
        "−",
        tune(Tune::Turn(knob, Turn::Down)),
        p,
    )
    .label(format!("Lower {name}"));
    let raise = ui::secondary_button(
        format!("bench-knob-{index}-up"),
        "+",
        tune(Tune::Turn(knob, Turn::Up)),
        p,
    )
    .label(format!("Raise {name}"));
    row()
        .items_center()
        .gap(tokens::SPACE_S)
        .child(
            ui::label(name, tokens::TEXT_M, tokens::WEIGHT_REGULAR, p.text)
                .w(tokens::BENCH_KNOB_COLUMN),
        )
        .child(
            ui::label(value, tokens::TEXT_M, tokens::WEIGHT_MEDIUM, p.secondary)
                .w(tokens::BENCH_VALUE_COLUMN),
        )
        .child(lower)
        .child(raise)
}

// why: the copy goes to the clipboard as token lines to paste into tokens/overlay/morph.rs.
fn copy() -> ui::Press {
    ui::press_tx(|o: &mut Overlay, tx| tx.copy(o.tuning().text()))
}

// why: the steppers in a few columns, filled down then across, so they read as short lists.
fn steppers(o: &Overlay, p: Palette) -> El {
    let knobs: Vec<(usize, Knob)> = Knob::ALL.into_iter().enumerate().collect();
    let per = knobs.len().div_ceil(tokens::BENCH_KNOB_COLUMNS.max(1));
    let columns = knobs.chunks(per.max(1)).map(|column| {
        col().gap(tokens::SPACE_XS).children(
            column
                .iter()
                .map(|(index, knob)| stepper(*index, *knob, o, p)),
        )
    });
    row().gap(tokens::SPACE_4XL).items_start().children(columns)
}

fn tuning(o: &Overlay, bench: &Bench, p: Palette) -> El {
    let looping = if bench.looping() {
        "Stop the loop"
    } else {
        "Loop the bar"
    };
    let actions = controls([
        ui::secondary_button(
            "bench-motion-defaults",
            "Back to the defaults",
            tune(Tune::Defaults),
            p,
        ),
        ui::secondary_button("bench-motion-copy", "Copy these values", copy(), p),
        ui::secondary_button("bench-motion-loop", looping, tune(Tune::Loop), p),
    ]);
    col()
        .gap(tokens::SPACE_L)
        .child(steppers(o, p))
        .child(actions)
}

pub(super) fn motion(o: &Overlay, bench: &Bench, p: Palette) -> El {
    let slows = Slow::ALL
        .into_iter()
        .map(|slow| {
            (
                slow.label(),
                o.tuning().slow == slow,
                Act::Motion(Tune::Slow(slow)),
            )
        })
        .collect();
    let open = bench.tuning_open();
    let disclose =
        ui::secondary_button("bench-tune", "Tune", act(Act::ShowTuning), p).expanded(open);
    let top = controls([segments("bench-slow", slows, p), disclose]);
    let content = col()
        .gap(tokens::SPACE_L)
        .child(top)
        .children(open.then(|| tuning(o, bench, p)));
    line("Motion", content, p)
}
