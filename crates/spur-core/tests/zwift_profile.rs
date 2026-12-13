#![forbid(unsafe_code)]

use spur_core::zwift_hud::{Block, Label, Profile, read};

fn text(value: &str, x: f64, y: f64, h: f64) -> Label<'_> {
    Label {
        text: value,
        center_x: x,
        center_y: y,
        height: h,
    }
}

fn row(value: &str, y: f64) -> Label<'_> {
    text(value, 0.15, y, 0.019)
}

fn middle() -> Vec<Label<'static>> {
    vec![
        text("171W", 0.38, 0.17, 0.023),
        text("18 sec", 0.57, 0.13, 0.021),
        text("FOR 3 min", 0.38, 0.21, 0.020),
        row("3min @ 171w", 0.200),
        row("2min @ 76w", 0.223),
        row("4min @ 179w", 0.246),
        text("3 min @171w", 0.13, 0.282, 0.028),
        row("1min @ 167w", 0.319),
        row("4min @ 76w", 0.341),
        row("4min @ 179w", 0.364),
        row("3min @ 171w", 0.387),
        row("1min @ 167w", 0.410),
        row("4min @ 76w", 0.433),
        row("+16 more", 0.456),
        row("9/32", 0.479),
    ]
}

fn profile(words: Vec<Label<'_>>) -> Option<Profile> {
    let frame = read(words);
    assert!(
        frame.is_some(),
        "an unreadable chart must leave the timer alone"
    );
    frame.and_then(|interval| interval.profile)
}

#[test]
fn repeated_targets_use_the_highlighted_row_even_when_vision_reorders_lines() {
    let mut words = middle();
    words.reverse();
    let chart = profile(words);
    assert!(chart.is_some());
    let Some(chart) = chart else { return };
    assert_eq!(chart.current, 3);
    assert_eq!(chart.position, Some((10, 32)));
    assert_eq!(chart.blocks().count(), 10);
    assert_eq!(
        chart.blocks().nth(chart.current),
        Some(Block {
            seconds: 180,
            watts: 171
        })
    );
    assert_eq!(
        chart.blocks().nth(4),
        Some(Block {
            seconds: 60,
            watts: 167
        })
    );
}

#[test]
fn a_star_is_not_an_ordinal_and_an_unseen_row_is_not_a_block() {
    for footer in ["8/32", "9/31", "9/32000", "9/3", "9/٠", "9", "*"] {
        let mut words = middle();
        words.pop();
        words.push(row(footer, 0.479));
        assert!(profile(words).is_some_and(|chart| chart.position.is_none()));
    }
    let mut words = middle();
    words.retain(|word| !word.text.contains("more"));
    assert!(profile(words).is_some_and(|chart| chart.position.is_none()));
}

#[test]
fn missing_or_compound_rows_end_the_visible_run() {
    let mut words = middle();
    words.retain(|word| (word.center_y - 0.341).abs() > 0.001);
    words.push(row("3 x 4min @ 76w", 0.341));
    assert!(
        profile(words).is_some_and(|chart| chart.position.is_none() && chart.blocks().count() == 5)
    );
}

#[test]
fn no_competing_highlight_wrong_duration_or_different_target_can_move_the_chart() {
    for (old, new) in [
        ("171W", "167W"),
        ("FOR 3 min", "FOR 4 min"),
        ("18 sec", "3:01"),
        ("3 min @171w", "3 min @ 5171w"),
    ] {
        let mut words = middle();
        for label in &mut words {
            if label.text == old {
                label.text = new;
            }
        }
        assert!(profile(words).is_none());
    }
    let mut words = middle();
    words.push(text("3 min @171w", 0.13, 0.56, 0.028));
    assert!(profile(words).is_none());
}

#[test]
fn the_central_duration_can_recover_a_partially_legible_warmup() {
    let words = vec![
        text("WARM UP", 0.389, 0.185, 0.027),
        text("86w", 0.390, 0.222, 0.044),
        text("FOR 3 min", 0.391, 0.257, 0.025),
        text("1:08", 0.578, 0.161, 0.026),
        text("PAUSED", 0.529, 0.262, 0.041),
        text("Smin warmup", 0.137, 0.189, 0.036),
        row("3min @ 133w", 0.218),
        row("3min @ 171w", 0.243),
        row("2min @ 76w", 0.267),
        row("2min @ 86w", 0.291),
        row("2min @ 95w", 0.315),
        row("2min @ 105w", 0.338),
        row("2min @ 76w", 0.362),
        row("4min @ 179w", 0.385),
        row("+23 more", 0.407),
        row("*0/32", 0.430),
    ];
    let result = profile(words);
    assert!(result.is_some_and(|p| p.position == Some((1, 32))
        && p.current == 0
        && p.blocks().next()
            == Some(Block {
                seconds: 180,
                watts: 86
            })));
}

#[test]
fn a_short_list_needs_an_unambiguous_enlarged_row() {
    let mut labels = vec![
        text("210 W", 0.38, 0.17, 0.023),
        text("4 sec", 0.57, 0.13, 0.021),
        text("30sec @ 210W", 0.12, 0.14, 0.030),
        row("1:30 @145W", 0.177),
        row("0/2", 0.202),
    ];
    let chart = profile(labels.clone());
    assert!(chart.is_some_and(|p| p.position == Some((1, 2))
        && p.blocks().last()
            == Some(Block {
                seconds: 90,
                watts: 145
            })));
    for word in &mut labels {
        word.height = 0.019;
    }
    assert!(profile(labels).is_none());
}
