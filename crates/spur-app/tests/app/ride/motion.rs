use super::pill::{drawn, face, open, rect};
use spur::app::ride::{Knob, Lead, Morph, STORIES, Shape, Slow, Tuning, Turn};
use spur::tokens;

#[test]
fn every_pair_of_shapes_is_one_kind_of_change() {
    let shapes = [Shape::Hidden, Shape::Pill, Shape::Bar];
    for from in shapes {
        for to in shapes {
            let expected = match (from, to) {
                (Shape::Pill, Shape::Bar) => Morph::Open,
                (Shape::Bar, Shape::Pill) => Morph::Close,
                (Shape::Hidden, Shape::Pill | Shape::Bar) => Morph::Show,
                (Shape::Pill | Shape::Bar, Shape::Hidden) => Morph::Hide,
                (Shape::Hidden, Shape::Hidden)
                | (Shape::Pill, Shape::Pill)
                | (Shape::Bar, Shape::Bar) => Morph::Within,
            };
            assert_eq!(Morph::between(from, to), expected, "{from:?} to {to:?}");
        }
    }
}

#[test]
fn each_story_face_has_the_shape_it_draws() {
    for story in STORIES {
        let face = face(story);
        let shape = Shape::of(&face);
        let expected = if face.hidden {
            Shape::Hidden
        } else if face.bar.is_some() {
            Shape::Bar
        } else {
            Shape::Pill
        };
        assert_eq!(shape, expected, "{}", story.name);
        assert_eq!(Morph::of(&face, &face), Morph::Within, "{}", story.name);
    }
}

#[test]
fn slow_motion_only_ever_slows_and_full_speed_is_untouched() {
    assert_eq!(Slow::Full.factor().to_bits(), 1.0_f32.to_bits());
    let factors: Vec<f32> = Slow::ALL.into_iter().map(Slow::factor).collect();
    assert!(factors.iter().all(|factor| *factor > 0.0 && *factor <= 1.0));
    assert!(
        factors.windows(2).all(|pair| match pair {
            [faster, slower] => slower < faster,
            _ => true,
        }),
        "{factors:?}"
    );
    assert_eq!(Tuning::default().slow, Slow::Full);
}

#[test]
fn the_tuning_starts_from_the_tokens() {
    let tuning = Tuning::default();
    assert_eq!(tuning.open, tokens::GLASS_OPEN);
    assert_eq!(tuning.close, tokens::GLASS_CLOSE);
    assert_eq!(tuning.within, tokens::GLASS_WITHIN);
    assert_eq!(tuning.fade.to_bits(), tokens::CONTENT_FADE.to_bits());
    assert_eq!(tuning.bar_digits.spring, tokens::BAR_DIGIT);
    assert_eq!(tuning.pill_digits.spring, tokens::PILL_DIGIT);
}

fn turned_many(knob: Knob, turn: Turn) -> f32 {
    let mut tuning = Tuning::default();
    for _ in 0..200 {
        tuning = tuning.turned(knob, turn);
    }
    tuning.value(knob)
}

// why: a stepper held down stops at its bound and never runs past it, and a step up then down comes back to where it was.
#[test]
fn stepping_stays_in_bounds_and_comes_back() {
    for knob in Knob::ALL {
        let start = Tuning::default();
        let lowest = turned_many(knob, Turn::Down);
        let highest = turned_many(knob, Turn::Up);
        assert!(lowest >= 0.0, "{knob:?} {lowest}");
        assert!(lowest < highest, "{knob:?}");
        assert!(
            lowest <= start.value(knob) && start.value(knob) <= highest,
            "{knob:?}"
        );
        let there_and_back = start.turned(knob, Turn::Up).turned(knob, Turn::Down);
        assert!(
            (there_and_back.value(knob) - start.value(knob)).abs() < 1e-4,
            "{knob:?}"
        );
        let others = Knob::ALL.into_iter().filter(|other| *other != knob);
        for other in others {
            assert_eq!(
                start.turned(knob, Turn::Up).value(other).to_bits(),
                start.value(other).to_bits(),
                "{knob:?} leaves {other:?} alone"
            );
        }
    }
}

#[test]
fn the_copied_values_name_the_tokens_they_replace() {
    let text = Tuning::default().text();
    for name in [
        "GLASS_OPEN",
        "GLASS_CLOSE",
        "GLASS_WITHIN",
        "CONTENT_FADE",
        "BAR_DIGIT_TRAVEL",
        "BAR_DIGIT",
        "PILL_DIGIT_TRAVEL",
        "PILL_DIGIT",
    ] {
        assert!(text.contains(&format!("pub const {name}:")), "{name}");
    }
    assert!(text.contains("Spring::new(0.50, 0.18)"), "{text}");
}

// why: the countdown is drawn one character at a time so a digit can roll, but it reads as one time and keeps its width.
#[test]
fn a_countdown_splits_into_keyed_characters_and_still_reads_as_one_time() {
    for name in ["Overlay/Quiet/Threshold", "Overlay/Change/4 Bar folds away"] {
        let story = STORIES.iter().find(|story| story.name == name);
        assert!(story.is_some(), "{name}");
        let Some(story) = story else { continue };
        let face = face(story);
        let lead = face.bar.as_ref().map_or(&face.lead, |sheet| &sheet.lead);
        assert!(
            matches!(lead, Lead::Clock(_)),
            "{name} leads with a countdown"
        );
        let Lead::Clock(time) = lead else { continue };
        let text = time.text();
        let rt = open(name);
        assert!(drawn(&rt, &text), "{name} is named {text}");
        let mut digit_widths = Vec::new();
        for (at, c) in text.chars().enumerate() {
            let cell = rect(&rt, &format!("digit-{at}"));
            assert!(cell.is_some(), "{name} has a cell for {c} at {at}");
            assert!(
                rect(&rt, &format!("{at}-{c}")).is_some(),
                "{name} keys {c} at {at}"
            );
            if c.is_ascii_digit() {
                digit_widths.extend(cell.map(|[_, _, width, _]| width));
            }
        }
        assert!(rect(&rt, &format!("digit-{}", text.chars().count())).is_none());
        assert!(
            digit_widths
                .windows(2)
                .all(|pair| pair.first() == pair.last()),
            "{name}: every digit gets the widest digit's room {digit_widths:?}"
        );
    }
}
