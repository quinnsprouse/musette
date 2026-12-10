use crate::support::{State, settle};
use crate::theme::{contrast, over};
use rune::motion_gate::Run;
use rune::motion_gate::check::paint::{C_BORDER, C_FILL, C_OUTLINE, C_TEXT, Paint};
use rune::{Color, Env, Runtime};
use spur::app::{APPEARANCE, Appearance, Storage};
use spur::tokens::{Contrast, PLAYGROUND_WINDOW, Palette, Scheme, WINDOW};
use spur::ui::GRAPHIC as GRAPHIC_ROLE;
use std::collections::BTreeSet;

// why: the bars live here, not beside the colours, and theme.rs holds rune-kit to the same ones: text needs 4.5:1 and icons and other graphics 3:1 against what is drawn behind them.
pub const TEXT: f32 = 4.5;
pub const GRAPHIC: f32 = 3.0;
const HZ: f64 = 2.0;
const STAGE: &str = "playground-stage-";

struct Look {
    dark: bool,
    contrast: Contrast,
}

struct Drawn {
    path: String,
    rank: u32,
    vis: [f32; 4],
    fill: Color,
    inks: Vec<(Color, f32)>,
    fading: bool,
}

// why: what an element draws that someone must read: its text, its icon, a graphic that is its fill (ui marks one with `ui::GRAPHIC`), and an edge that marks focus or selection, drawn in the accent role.
fn inks(paint: &Paint, glyph: f32, image: bool, p: Palette) -> Vec<(Color, f32)> {
    let color = |index: usize| {
        paint
            .colors
            .get(index)
            .copied()
            .unwrap_or(Color::TRANSPARENT)
    };
    let edge = color(C_BORDER);
    [
        (color(C_TEXT), glyph),
        (
            if image {
                color(C_FILL)
            } else {
                Color::TRANSPARENT
            },
            GRAPHIC,
        ),
        (
            if edge.alpha(1.0) == p.accent {
                edge
            } else {
                Color::TRANSPARENT
            },
            GRAPHIC,
        ),
        (color(C_OUTLINE), GRAPHIC),
    ]
    .into_iter()
    .filter(|(ink, _)| ink.a > 0.0)
    .collect()
}

fn drawn(run: &Run<State>, images: &BTreeSet<String>, p: Palette) -> Vec<Drawn> {
    let frame = run.rec.frames.saturating_sub(1);
    run.rec
        .tracks
        .iter()
        .filter_map(|track| {
            let (_, snap) = track.frames.iter().find(|(k, _)| *k == frame)?;
            let paint = track.paint_at(frame)?;
            let image = images.contains(&track.path);
            let fill = paint.colors.get(C_FILL).copied().filter(|_| !image);
            let seen = |color: Color| color.alpha(color.a * snap.op);
            let glyph = if track.text.is_some() { TEXT } else { GRAPHIC };
            let before = frame.checked_sub(1).and_then(|last| {
                let (_, then) = track.frames.iter().find(|(k, _)| *k == last)?;
                Some(then.op)
            });
            let inks = inks(paint, glyph, image, p);
            Some(Drawn {
                path: track.path.clone(),
                rank: paint.rank,
                vis: snap.vis,
                fill: seen(fill.unwrap_or(Color::TRANSPARENT)),
                inks: inks
                    .into_iter()
                    .map(|(ink, bar)| (seen(ink), bar))
                    .collect(),
                fading: before.is_some_and(|then| then > snap.op),
            })
        })
        .collect()
}

fn holds(rect: [f32; 4], (x, y): (f32, f32)) -> bool {
    let [left, top, width, height] = rect;
    x >= left && y >= top && x < left + width && y < top + height
}

// why: what shows behind an element at its centre, from the last opaque fill painted under it up; an element something covers draws nothing to read.
fn behind(all: &[Drawn], front: &Drawn) -> Option<Color> {
    let [x, y, w, h] = front.vis;
    let centre = (x + w / 2.0, y + h / 2.0);
    let mut under: Vec<&Drawn> = all
        .iter()
        .filter(|other| other.fill.a > 0.0 && holds(other.vis, centre))
        .collect();
    if under.iter().any(|other| other.rank > front.rank) {
        return None;
    }
    under.sort_by_key(|other| other.rank);
    let base = under.iter().rposition(|other| other.fill.a >= 1.0)?;
    let layers = under.iter().skip(base);
    Some(layers.fold(Color::TRANSPARENT, |below, other| over(other.fill, below)))
}

// why: the one place an ink is let off its bar, each case for its reason (docs/agents/TESTING.md lists them). Hidden: drawn at no opacity, as a row's pin is until the row is hovered. Fading: fainter than at the sample before, as a countdown's old digit is while it leaves; it is on its way out and is measured where it comes to rest. Unavailable: drawn in the disabled role, which WCAG sets no bar for. Held: the two known gaps on a `pressed` fill in light, left to the owner's palette decision (DESIGN-TOKENS.md): `faint` graphics at 2.80:1 and `muted` text at 4.40:1.
fn exempt(front: &Drawn, (ink, bar): (Color, f32), background: Color, p: Palette) -> bool {
    let role = ink.alpha(1.0);
    let hidden = ink.a <= 0.0;
    let unavailable = role == p.disabled;
    let gap = if bar < TEXT { p.faint } else { p.muted };
    let held = p.scheme == Scheme::Light && background == p.pressed && role == gap;
    hidden || front.fading || unavailable || held
}

// why: the pairs that fail, and how many were measured, so a walk that reads nothing can't pass.
fn check(run: &Run<State>, scope: &str, p: Palette) -> (usize, Vec<String>) {
    let images: BTreeSet<String> = run
        .rt
        .elements()
        .into_iter()
        .filter(|element| element.role == GRAPHIC_ROLE)
        .map(|element| element.path)
        .collect();
    let all = drawn(run, &images, p);
    let mut found = Vec::new();
    let mut measured: usize = 0;
    for front in all.iter().filter(|drawn| drawn.path.contains(scope)) {
        let Some(background) = behind(&all, front) else {
            continue;
        };
        for &(color, minimum) in &front.inks {
            if exempt(front, (color, minimum), background, p) {
                continue;
            }
            measured = measured.saturating_add(1);
            let ratio = contrast(over(color, background), background);
            if ratio < minimum {
                found.push(format!(
                    "{} draws {} on {}: {ratio:.2} under {minimum}",
                    front.path,
                    color.hex(),
                    background.hex()
                ));
            }
        }
    }
    (measured, found)
}

// why: one control of each kind is hovered and pressed in each selection state, since a selected tab or row is drawn unlike its neighbours; a kind is its key without the trailing number.
fn targets(rt: &Runtime<State>) -> Vec<(f32, f32)> {
    let mut kinds = BTreeSet::new();
    let mut points = Vec::new();
    for (_, node) in &rt.accessibility_tree().nodes {
        if node.supports_action(accesskit::Action::Click)
            && !node.is_disabled()
            && let Some(key) = node.author_id()
            && !key.starts_with("playground")
            && kinds.insert((
                key.trim_end_matches(char::is_numeric).to_string(),
                node.is_selected(),
            ))
            && let Some(point) = rt.find(key)
        {
            points.push(point);
        }
    }
    points
}

fn walk(rt: Runtime<State>, scope: &str, p: Palette) -> BTreeSet<String> {
    let points = targets(&rt);
    let mut run = Run::new(rt, HZ);
    run.step_n(2);
    let (measured, at_rest) = check(&run, scope, p);
    let mut found: BTreeSet<String> = at_rest.into_iter().collect();
    if measured == 0 {
        found.insert("nothing drawn was measured".into());
    }
    for (x, y) in points {
        run.rt.pointer_move(x, y);
        run.step_n(2);
        found.extend(check(&run, scope, p).1);
        run.rt.pointer_down(x, y);
        run.step_n(2);
        found.extend(check(&run, scope, p).1);
        run.rt.pointer_move(x, -PLAYGROUND_WINDOW.1);
        run.rt.pointer_up(x, -PLAYGROUND_WINDOW.1);
        run.rt.pointer_leave();
        run.step_n(2);
    }
    found
}

fn scene(name: &str, look: &Look) -> Runtime<State> {
    let mut rt = crate::support::runtime(name, look.dark, WINDOW);
    let increased = look.contrast == Contrast::Increased;
    rt.update(move |s, _| s.increase_contrast = increased);
    settle(&mut rt);
    rt
}

fn story(name: &str, look: &Look) -> Runtime<State> {
    let appearance = if look.dark {
        Appearance::Dark
    } else {
        Appearance::Light
    };
    let increased = look.contrast == Contrast::Increased;
    let storage = Storage::memory();
    let mut rt = spur::app(storage).headless_runtime(PLAYGROUND_WINDOW, Env::new(look.dark, 1.0));
    rt.update(move |s, _| {
        s.preferences.set(APPEARANCE, appearance);
        s.increase_contrast = increased;
    });
    rt.frame(0.0);
    settle(&mut rt);
    rt.open_playground(name, None);
    settle(&mut rt);
    rt
}

#[test]
fn every_drawn_pair_is_readable_in_every_scene_story_and_appearance() {
    let mut found = Vec::new();
    for dark in [false, true] {
        for contrast in [Contrast::Standard, Contrast::Increased] {
            let look = Look { dark, contrast };
            let p = Palette::new(Scheme::from_dark(dark), contrast);
            // why: a story draws with standard contrast whatever the look (RUNE.md, Known gaps); a page, Design/Tokens, draws with the app's palette, and the test bench always in the dark one.
            let story_palette = Palette::new(Scheme::from_dark(dark), Contrast::Standard);
            let bench_palette = Palette::new(Scheme::Dark, Contrast::Standard);
            let label = |name: &str| format!("{name} (dark {dark}, {contrast:?})");
            for (name, _) in spur::spec().scenes {
                let pairs = walk(scene(name, &look), "", p);
                found.extend(
                    pairs
                        .into_iter()
                        .map(|pair| format!("{}: {pair}", label(name))),
                );
            }
            for name in spur::story_names() {
                let drawn = if name == spur::recipes::TOKENS {
                    p
                } else if name == spur::app::ride::bench::BENCH_STORY {
                    bench_palette
                } else {
                    story_palette
                };
                let pairs = walk(story(name, &look), STAGE, drawn);
                found.extend(
                    pairs
                        .into_iter()
                        .map(|pair| format!("{}: {pair}", label(name))),
                );
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
