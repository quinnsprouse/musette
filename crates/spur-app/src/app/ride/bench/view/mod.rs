mod deck;
mod motion;
mod track;

use super::run::key;
use super::state::Bench;
use crate::app::ride::overlay::Overlay;
use crate::app::ride::pill;
use crate::tokens::{self, Contrast, Palette, Scheme};
use rune::{Cx, El, KeyEvent, ScrollSpec, Tx, col, el};
use spur_core::ride::{Phase, Snapshot};

// why: what is on the stage, in plain words: the phase and the shape the glass has.
pub fn status(snapshot: &Snapshot) -> String {
    if snapshot.hidden {
        return "Hidden".to_owned();
    }
    let phase = match &snapshot.phase {
        Phase::Workout(_) => "Workout",
        Phase::FreeRide(_) => "Free ride",
        Phase::Finished(_) => "Finished",
        Phase::NumbersOnly(_) => "Numbers only",
        Phase::Paused(_) => return "Paused".to_owned(),
        Phase::WaitingForZwift => return "Waiting for Zwift".to_owned(),
        Phase::Reconnecting => return "Reconnecting".to_owned(),
        Phase::Connected => return "Zwift connected".to_owned(),
    };
    let shape = if snapshot.bar.is_open() {
        "bar open"
    } else {
        "pill"
    };
    format!("{phase} · {shape}")
}

// why: the top of a screen, with the overlay's own view where a ride puts it: at the chosen spot, inset from the side as on a screen.
fn stage(o: &Overlay, cx: &mut Cx<Overlay>, p: Palette) -> El {
    let view = pill::view(o, cx);
    let line = deck::quiet(status(o.snapshot()), p).absolute(
        tokens::BENCH_PAD,
        tokens::BENCH_STAGE_HEIGHT - tokens::BENCH_PAD - tokens::TEXT_S.line,
    );
    el().key("bench-stage")
        .w_full()
        .h(tokens::BENCH_STAGE_HEIGHT)
        .fill(tokens::bench_stage())
        .clip_rounded(0.0)
        .child(col().absolute(0.0, 0.0).w_full().h_full().child(view))
        .child(line)
}

fn keys(p: Palette) -> El {
    deck::quiet(
        "Space plays and pauses · ← and → step a second, with Shift ten · B opens and closes the bar · H hides and shows",
        p,
    )
    .key("bench-keys")
}

fn deck(o: &Overlay, bench: &Bench, cx: &Cx<Overlay>, p: Palette) -> El {
    col()
        .key("bench-deck")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(
            col()
                .w_full()
                .padding(tokens::BENCH_PAD)
                .gap(tokens::SPACE_XL)
                .child(deck::timeline(o, bench, cx, p))
                .child(deck::moments(o, bench, p))
                .child(deck::workout(bench, p))
                .child(deck::overlay(o, p))
                .child(deck::zwift_row(o, p))
                .child(deck::sensors(bench, p))
                .child(motion::motion(o, bench, p))
                .child(keys(p)),
        )
}

fn on_key(o: &mut Overlay, event: &KeyEvent, tx: &mut Tx) -> bool {
    key(o, event, tx)
}

// why: the stage and the deck read as one tool, so the deck is always in the dark palette, whatever the Mac's appearance.
pub fn view(o: &Overlay, cx: &mut Cx<Overlay>) -> El {
    let p = Palette::new(Scheme::Dark, Contrast::Standard);
    let root = col()
        .key("test-bench")
        .w_full()
        .h_full()
        .fill(p.background)
        .on_key(on_key);
    let Some(bench) = o.bench() else {
        return root;
    };
    let stage = stage(o, cx, p);
    root.child(stage).child(deck(o, bench, cx, p))
}
