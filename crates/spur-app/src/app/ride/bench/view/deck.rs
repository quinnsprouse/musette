use super::super::poke::{Zwift, zwift};
use super::super::run::run;
use super::super::state::{Bench, SENSORS};
use super::super::workouts::{self, WORKOUTS};
use super::super::{Act, Speed};
use super::track::track;
use crate::app::ride::menu::{Control, available};
use crate::app::ride::overlay::Overlay;
use crate::app::ride::panel::SPOTS;
use crate::app::ride::panel::Spot;
use crate::tokens::{self, Palette};
use crate::ui::{self, Press};
use rune::{Cx, El, col, row, text};
use spur_core::clock_text::clock;
use spur_core::ride::Sensor;

pub(super) fn act(act: Act) -> Press {
    ui::press_tx(move |o: &mut Overlay, tx| run(o, act, tx))
}

// why: a row of the deck: its short label on one left edge, level with the first line of its controls.
pub(super) fn line(name: &str, controls: El, p: Palette) -> El {
    let label = row()
        .w(tokens::BENCH_LABEL_COLUMN)
        .h(tokens::CONTROL)
        .items_center()
        .child(ui::label(
            name,
            tokens::TEXT_M,
            tokens::WEIGHT_MEDIUM,
            p.secondary,
        ));
    row()
        .w_full()
        .items_start()
        .gap(tokens::SPACE_XL)
        .child(label)
        .child(controls.grow(1.0).min_w(0.0))
}

pub(super) fn controls(children: impl IntoIterator<Item = El>) -> El {
    row()
        .items_center()
        .flex_wrap()
        .gap(tokens::SPACE_S)
        .children(children)
}

pub(super) fn quiet(words: impl Into<String>, p: Palette) -> El {
    ui::label(words, tokens::TEXT_S, tokens::WEIGHT_REGULAR, p.tertiary)
}

fn chips(prefix: &str, names: Vec<(&str, bool, Act)>, p: Palette) -> El {
    let tabs = names
        .into_iter()
        .enumerate()
        .map(|(index, (name, selected, to))| {
            ui::tab(
                format!("{prefix}-{index}"),
                name,
                None,
                selected,
                act(to),
                p,
            )
        });
    ui::tablist(row().items_center().flex_wrap(), tabs)
}

// why: one choice of a few, in the kit's segmented control, so it never reads as a row of buttons.
pub(super) fn segments(prefix: &str, names: Vec<(&str, bool, Act)>, p: Palette) -> El {
    let cells = names
        .into_iter()
        .enumerate()
        .map(|(index, (name, selected, to))| {
            ui::text_segment(format!("{prefix}-{index}"), name, selected, act(to), p)
        });
    ui::segmented(cells, p)
}

fn speed(bench: &Bench, p: Palette) -> El {
    let speeds = Speed::ALL
        .into_iter()
        .map(|speed| {
            (
                speed.label(),
                bench.clock().speed() == speed,
                Act::Speed(speed),
            )
        })
        .collect();
    segments("bench-speed", speeds, p)
}

pub(super) fn timeline(o: &Overlay, bench: &Bench, cx: &Cx<Overlay>, p: Palette) -> El {
    let second = bench.second_of(o.taken_ms());
    let name = if bench.clock().playing() {
        "Pause"
    } else {
        "Play"
    };
    let play = row()
        .w(tokens::BENCH_LABEL_COLUMN)
        .child(ui::primary_button("bench-play", name, act(Act::Play), p));
    let time = format!(
        "{} / {}",
        clock(second),
        clock(u64::from(bench.timeline().length_s))
    );
    row()
        .w_full()
        .items_center()
        .gap(tokens::SPACE_XL)
        .child(play)
        .child(
            text(time)
                .font(tokens::TEXT_M.tabular(tokens::WEIGHT_MEDIUM))
                .color(p.text)
                .w(tokens::BENCH_TIME_COLUMN),
        )
        .child(track(bench, second, cx, p))
        .child(speed(bench, p))
}

pub(super) fn moments(o: &Overlay, bench: &Bench, p: Palette) -> El {
    let current = bench.current(bench.second_of(o.taken_ms()));
    let names = bench
        .moments()
        .iter()
        .enumerate()
        .map(|(index, moment)| (moment.name, current == Some(index), Act::Moment(index)))
        .collect();
    line("Moments", chips("bench-moment", names, p), p)
}

pub(super) fn workout(bench: &Bench, p: Palette) -> El {
    let chosen = workouts::of(bench.script());
    let names = WORKOUTS
        .iter()
        .enumerate()
        .map(|(index, workout)| {
            let selected = chosen.is_some_and(|(at, _)| at == index);
            (workout.chip, selected, Act::Workout(index))
        })
        .collect();
    let about = chosen.map_or("", |(_, workout)| workout.about);
    let both = col()
        .gap(tokens::SPACE_XS)
        .child(chips("bench-workout", names, p))
        .child(quiet(about, p).pl(tokens::SPACE_L));
    line("Workout", both, p)
}

fn spot_name(spot: Spot) -> &'static str {
    match spot {
        Spot::TopLeft => "Left",
        Spot::TopCentre => "Center",
        Spot::TopRight => "Right",
        Spot::BottomLeft => "Low left",
        Spot::BottomRight => "Low right",
    }
}

pub(super) fn overlay(o: &Overlay, p: Palette) -> El {
    let snapshot = o.snapshot();
    let bar = if snapshot.bar.is_open() {
        "Close the bar"
    } else {
        "Open the bar"
    };
    let can_open = available(Control::Bar, &o.menu_input(0));
    let hide = if snapshot.hidden { "Show" } else { "Hide" };
    let spots = SPOTS
        .into_iter()
        .map(|spot| (spot_name(spot), o.spot() == spot, Act::Spot(spot)))
        .collect();
    let buttons = [
        ui::secondary_button("bench-bar", bar, act(Act::Bar).when(can_open), p),
        ui::secondary_button("bench-hide", hide, act(Act::Hide), p),
        segments("bench-spot", spots, p),
    ];
    line("Overlay", controls(buttons), p)
}

pub(super) fn zwift_row(o: &Overlay, p: Palette) -> El {
    let zwift = zwift(&o.snapshot().phase);
    let here = zwift != Zwift::Gone;
    let (menu, quits) = match zwift {
        Zwift::Riding => ("Pause", "Quit Zwift"),
        Zwift::Paused => ("Resume", "Quit Zwift"),
        Zwift::Gone => ("Pause", "Start Zwift"),
    };
    let buttons = [
        ui::secondary_button("bench-zwift-menu", menu, act(Act::ZwiftMenu).when(here), p),
        ui::secondary_button("bench-skip", "Skip block", act(Act::Skip).when(here), p),
        ui::secondary_button("bench-zwift-quits", quits, act(Act::ZwiftQuits), p),
    ];
    line("Zwift", controls(buttons), p)
}

fn sensor_name(sensor: Sensor) -> &'static str {
    match sensor {
        Sensor::Power => "power",
        Sensor::HeartRate => "heart rate",
        Sensor::Cadence => "cadence",
    }
}

// why: each button says what a press does, as every button in these rows does: drop a number the script is sending, or let it come back.
pub(super) fn sensors(bench: &Bench, p: Palette) -> El {
    let drops = SENSORS.into_iter().enumerate().map(|(index, sensor)| {
        let verb = if bench.is_muted(sensor) {
            "Restore"
        } else {
            "Drop"
        };
        ui::secondary_button(
            format!("bench-sensor-{index}"),
            format!("{verb} {}", sensor_name(sensor)),
            act(Act::Mute(sensor)),
            p,
        )
    });
    let target = ui::secondary_button(
        "bench-off-target",
        "Target off plan",
        act(Act::OffTarget),
        p,
    );
    line("Sensors", controls(drops.chain([target])), p)
}
