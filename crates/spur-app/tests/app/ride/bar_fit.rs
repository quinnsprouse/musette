use super::pill::{face, open, rect};
use crate::support::State;
use rune::{ElementInfo, Runtime};
use spur::app::ride::{Fixture, STORIES, Tail, Words, tail_width, words};
use spur::tokens::{
    BAR_GAP, BAR_RULE, BAR_RULE_GAP, BAR_WIDTH, PROFILE_BAR_MAX, PROFILE_HEIGHT, PROFILE_WIDTH,
    TAIL_WIDTH, TEXT_BAR_TAIL, WEIGHT_REGULAR,
};
use spur_core::clock_text::HOURS_FROM_SECONDS;

// why: layout lands on fractions of a point; half a point is less than any gap the eye can see.
const SLACK: f32 = 0.5;
const GROUPS: [&str; 6] = [
    "bar-lead",
    "bar-caption",
    "bar-power",
    "bar-heart",
    "bar-cadence",
    "bar-tail",
];

fn bar_stories() -> impl Iterator<Item = &'static Fixture> {
    STORIES.iter().filter(|story| face(story).bar.is_some())
}

fn within(inner: [f32; 4], outer: [f32; 4]) -> bool {
    let [x, y, w, h] = inner;
    let [ox, oy, ow, oh] = outer;
    x >= ox - SLACK && y >= oy - SLACK && x + w <= ox + ow + SLACK && y + h <= oy + oh + SLACK
}

// why: what an element draws, found by its place under a keyed element.
fn under(rt: &Runtime<State>, key: &str) -> Vec<ElementInfo> {
    let elements = rt.elements();
    let Some(path) = elements
        .iter()
        .find(|element| element.key.as_deref() == Some(key) && !element.exiting)
        .map(|element| format!("{}/", element.path))
    else {
        return Vec::new();
    };
    elements
        .into_iter()
        .filter(|element| element.path.starts_with(&path))
        .collect()
}

// why: the heart rate's zone ran into the cadence icon and the finish's "avg" into its neighbours; each group must keep to its own room, one gap from the next.
#[test]
fn every_bar_is_one_width_its_groups_keep_one_gap_and_nothing_spills_out_of_its_own() {
    for story in bar_stories() {
        let rt = open(story.name);
        let bar = rect(&rt, "bar");
        assert!(
            bar.is_some_and(|[_, _, w, _]| (w - BAR_WIDTH).abs() <= SLACK),
            "{} is not the one width every bar has",
            story.name
        );
        let groups: Vec<(&str, [f32; 4])> = GROUPS
            .iter()
            .filter_map(|key| rect(&rt, key).map(|found| (*key, found)))
            .collect();
        assert!(groups.len() >= 5, "{} draws its groups", story.name);
        for pair in groups.windows(2) {
            let (Some((left, [x, _, w, _])), Some((right, [next, _, _, _]))) =
                (pair.first(), pair.last())
            else {
                continue;
            };
            // why: a hairline stands in the middle of the gap before the readings and before the tail.
            let ruled = matches!(*right, "bar-power" | "bar-tail");
            let room = if ruled {
                BAR_RULE_GAP + BAR_RULE.0 + BAR_RULE_GAP
            } else {
                BAR_GAP
            };
            let gap = next - (x + w);
            assert!(
                (gap - room).abs() <= SLACK,
                "{}: {left} to {right} is {gap}",
                story.name
            );
        }
        for (key, room) in &groups {
            assert!(
                bar.is_some_and(|bar| within(*room, bar)),
                "{}: {key} leaves the bar",
                story.name
            );
            for drawn in under(&rt, key) {
                assert!(
                    within(drawn.rect, *room),
                    "{}: {} spills out of {key}",
                    story.name,
                    drawn.path
                );
            }
        }
    }
}

// why: "Estimated · 2:00…" hid the next block's target; every line in the bar is drawn whole, at least as wide as its words set in the bar's smallest type.
#[test]
fn nothing_in_the_bar_is_cut_short() {
    for story in bar_stories() {
        let rt = open(story.name);
        for drawn in under(&rt, "bar") {
            let Some(words) = drawn.text.as_deref() else {
                continue;
            };
            let (least, _) =
                rune::text::measure(words, &[], TEXT_BAR_TAIL.style(WEIGHT_REGULAR), None);
            let [_, _, width, _] = drawn.rect;
            assert!(
                width + SLACK >= least,
                "{} cuts {words:?} to {width}",
                story.name
            );
        }
    }
}

// why: a ramp rose out of the chart and a single long block drew as a slab; the profile is a small chart of one size, its tallest block exactly as tall, none wider than a few blocks' worth.
#[test]
fn the_profile_stays_a_small_chart_inside_its_box() {
    for story in bar_stories() {
        let rt = open(story.name);
        let Some(chart) = rect(&rt, "bar-profile") else {
            continue;
        };
        let [_, _, width, height] = chart;
        assert_eq!(
            (width, height),
            (PROFILE_WIDTH, PROFILE_HEIGHT),
            "{}",
            story.name
        );
        let bars = under(&rt, "bar-profile");
        assert!(!bars.is_empty(), "{} draws its blocks", story.name);
        let mut tallest: f32 = 0.0;
        for bar in &bars {
            let [_, _, w, h] = bar.rect;
            assert!(
                within(bar.rect, chart),
                "{}: {} leaves the profile",
                story.name,
                bar.path
            );
            assert!(
                w <= PROFILE_BAR_MAX + SLACK,
                "{}: a block {w} wide is a slab",
                story.name
            );
            tallest = tallest.max(h);
        }
        assert!(
            (tallest - PROFILE_HEIGHT).abs() <= SLACK,
            "{}: the tallest block is {tallest}",
            story.name
        );
    }
}

// why: the end time's hour has one digit or two by the Mac's time zone, and the time left changes form past 99:59. The line once grew with both and took its room from the caption, which spilled only in some zones. Its widest minutes form and its widest hours form must each fit under the profile.
#[test]
fn the_line_under_the_profile_is_never_wider_than_the_profile() {
    for left in [HOURS_FROM_SECONDS - 1, 10 * HOURS_FROM_SECONDS - 1] {
        let line = vec![
            Words {
                text: words::left(left),
                strong: false,
            },
            Words {
                text: "12:59".to_owned(),
                strong: true,
            },
        ];
        let drawn: String = line.iter().map(|words| words.text.as_str()).collect();
        let tail = Tail {
            cells: Vec::new(),
            line,
        };
        assert!(
            tail_width(&tail) <= TAIL_WIDTH + SLACK,
            "{drawn} is {} wide",
            tail_width(&tail)
        );
    }
}
