use crate::contrast::{GRAPHIC, TEXT};
use crate::support::{State, runtime, settle};
use rune::color::{srgb_decode, srgb_encode};
use rune::{Color, Env, Runtime};
use rune_kit::Kit;
use spur::app::{APPEARANCE, Appearance, Storage};
use spur::tokens::{Contrast, PLAYGROUND_WINDOW, Palette, Scheme, WINDOW, kit};

// why: Rune hardcodes this white sheen on its Contrast button.
const CONTRAST_SHEEN: f32 = 0.2;

fn luminance(color: Color) -> f32 {
    0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b
}

pub fn contrast(foreground: Color, background: Color) -> f32 {
    let (a, b) = (luminance(foreground), luminance(background));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

// why: Rune windows blend in sRGB-encoded space by default, so overlays must be measured that way.
pub fn over(overlay: Color, backdrop: Color) -> Color {
    let mix = |top: f32, bottom: f32| {
        let encoded = srgb_encode(top) * overlay.a + srgb_encode(bottom) * (1.0 - overlay.a);
        srgb_decode(encoded)
    };
    Color {
        r: mix(overlay.r, backdrop.r),
        g: mix(overlay.g, backdrop.g),
        b: mix(overlay.b, backdrop.b),
        a: 1.0,
    }
}

type Pair = (&'static str, Color, Color, f32);

fn text_pairs(kit: &Kit) -> [Pair; 6] {
    let c = &kit.c;
    [
        ("text on surface", c.text_base, c.layer_01, TEXT),
        ("muted text on surface", c.text_muted, c.layer_01, TEXT),
        ("accent button label", c.submit_fg, c.bg_accent, TEXT),
        (
            "danger button label",
            c.danger.fg,
            c.bg_button_neutral,
            TEXT,
        ),
        (
            "warning button label",
            c.warning.fg,
            c.bg_button_neutral,
            TEXT,
        ),
        ("success text", c.success.fg, c.layer_01, TEXT),
    ]
}

fn submit_pairs(kit: &Kit) -> [Pair; 5] {
    let c = &kit.c;
    let fill = c.bg_icon_button_contrast;
    [
        ("submit label", c.submit_fg, fill, TEXT),
        (
            "submit label under its sheen",
            c.submit_fg,
            over(kit.on(c.submit_highlight, fill), fill),
            TEXT,
        ),
        (
            "submit label hovered",
            c.submit_fg,
            over(kit.on(c.submit_hover, fill), fill),
            TEXT,
        ),
        (
            "submit label pressed",
            c.submit_fg,
            over(kit.on(c.contrast_pressed, fill), fill),
            TEXT,
        ),
        ("submit icon", c.icon_contrast, fill, GRAPHIC),
    ]
}

fn contrast_button_pairs(kit: &Kit) -> [Pair; 4] {
    let c = &kit.c;
    [
        (
            "contrast button label",
            c.text_contrast,
            c.bg_contrast,
            TEXT,
        ),
        (
            "contrast button label under its sheen",
            c.text_contrast,
            over(kit.light_on(CONTRAST_SHEEN, c.bg_contrast), c.bg_contrast),
            TEXT,
        ),
        (
            "contrast button label hovered",
            c.text_contrast,
            over(kit.on(c.contrast_hover, c.bg_contrast), c.bg_contrast),
            TEXT,
        ),
        (
            "contrast button label pressed",
            c.text_contrast,
            over(kit.on(c.contrast_pressed, c.bg_contrast), c.bg_contrast),
            TEXT,
        ),
    ]
}

#[test]
fn rune_kit_controls_stay_readable_on_the_theme() {
    let mut failures = Vec::new();
    for scheme in [Scheme::Light, Scheme::Dark] {
        for level in [Contrast::Standard, Contrast::Increased] {
            let kit = kit(Palette::new(scheme, level));
            let pairs = text_pairs(&kit)
                .into_iter()
                .chain(submit_pairs(&kit))
                .chain(contrast_button_pairs(&kit));
            for (name, foreground, background, minimum) in pairs {
                let ratio = contrast(foreground, background);
                if ratio < minimum {
                    failures.push(format!(
                        "{name} ({scheme:?}, {level:?} contrast): {ratio:.2} is under {minimum}"
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// why: checks every open dialog and says how many there were: its surface is the panel, and its title, which is its accessible name, is drawn in text.
fn dialogs(rt: &Runtime<State>, p: Palette, place: &str) -> usize {
    let tree = rt.accessibility_tree();
    let elements = rt.elements();
    let open = tree.nodes.iter().map(|(_, node)| node);
    let open: Vec<_> = open
        .filter(|node| node.role() == accesskit::Role::Dialog)
        .collect();
    for node in &open {
        let key = node.author_id().map(str::to_string);
        let title = node.label().map(str::to_string);
        let surface = elements.iter().find(|element| element.key == key);
        assert_eq!(
            surface.map(|surface| surface.fill),
            Some(p.panel),
            "{place}"
        );
        let within = surface.map_or(String::new(), |surface| format!("{}/", surface.path));
        let heading = elements
            .iter()
            .find(|element| element.path.starts_with(&within) && element.text == title);
        let ink = heading.and_then(|heading| heading.text_color);
        assert_eq!(ink, Some(p.text), "{place}'s title");
    }
    open.len()
}

fn dialog_story(scheme: Scheme) -> Runtime<State> {
    let dark = scheme == Scheme::Dark;
    let appearance = if dark {
        Appearance::Dark
    } else {
        Appearance::Light
    };
    let mut rt =
        spur::app(Storage::memory()).headless_runtime(PLAYGROUND_WINDOW, Env::new(dark, 1.0));
    rt.update(move |s, _| s.preferences.set(APPEARANCE, appearance));
    rt.frame(0.0);
    settle(&mut rt);
    rt.open_playground("Recipes/Dialog", None);
    settle(&mut rt);
    rt
}

#[test]
fn every_dialog_takes_its_surface_from_the_theme() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        for (scene, _) in spur::spec().scenes {
            let mut rt = runtime(scene, scheme == Scheme::Dark, WINDOW);
            settle(&mut rt);
            let p = Palette::new(scheme, Contrast::from_increased(rt.state.increase_contrast));
            let opened = dialogs(&rt, p, scene);
            assert!(
                opened == 0 || rt.state.is_modal(),
                "{scene} draws a dialog and the app isn't modal"
            );
        }
        let story = Palette::new(scheme, Contrast::Standard);
        let opened = dialogs(&dialog_story(scheme), story, "Recipes/Dialog");
        assert_eq!(opened, 1, "{scheme:?}: the dialog recipe opens its dialog");
    }
}
