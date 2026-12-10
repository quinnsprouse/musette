mod confirm;
mod remote;

use crate::audit::assert_controls_are_named_and_wired;
use crate::support::{State, choose, focused, is_disabled, settle, type_into};
use rune::{Env, Key, KeyEvent, Runtime};
use spur::app::{APPEARANCE, Appearance, Storage};
use spur::tokens::PLAYGROUND_WINDOW as WINDOW;
use spur::tokens::{Contrast, Palette, RADIUS_SCALE, SPACE_SCALE, Scheme, TYPE_SCALE};
use std::collections::BTreeMap;

fn open(story: &str) -> Runtime<State> {
    let mut rt = spur::app(Storage::memory()).headless_runtime(WINDOW, Env::new(false, 1.0));
    rt.frame(0.0);
    settle(&mut rt);
    rt.open_playground(story, None);
    settle(&mut rt);
    rt
}

fn click(rt: &mut Runtime<State>, key: &str) {
    let element = rt.playground_element(key);
    assert!(element.is_some(), "nothing keyed {key} on the stage");
    let r = element.map_or([0.0; 4], |element| element.rect);
    let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn press(rt: &mut Runtime<State>, key: Key) {
    rt.key(KeyEvent::from(key));
    settle(rt);
}

fn act(rt: &mut Runtime<State>, key: &str) {
    assert!(
        rt.accessibility_action(key, accesskit::Action::Click, None),
        "{key} refused its click"
    );
    settle(rt);
}

fn shown(rt: &Runtime<State>, key: &str) -> bool {
    rt.playground_element(key).is_some()
}

fn value(rt: &Runtime<State>, key: &str) -> Option<String> {
    let tree = rt.accessibility_tree();
    let mut nodes = tree.nodes.iter().map(|(_, node)| node);
    let node = nodes.find(|node| node.author_id() == Some(key));
    node.and_then(|node| node.value().map(str::to_string))
}

#[test]
fn every_story_opens_and_names_its_controls() {
    let stories: Vec<_> = spur::story_names().collect();
    assert!(stories.contains(&"Design/Tokens") && stories.len() > 1);
    for story in stories {
        let rt = open(story);
        let chrome = |node: &accesskit::Node| {
            node.author_id()
                .is_some_and(|key| key.starts_with("playground"))
        };
        assert_controls_are_named_and_wired(&rt, story, |node| !chrome(node));
    }
}

#[test]
fn the_tokens_page_draws_the_gallery() {
    let rt = open("Design/Tokens");
    let gallery = rt.playground_element("token-gallery");
    assert!(gallery.is_some());
    let within = gallery.map_or(String::new(), |gallery| format!("{}/", gallery.path));
    let mut drawn: BTreeMap<String, usize> = BTreeMap::new();
    for element in rt.elements() {
        if element.path.starts_with(&within)
            && let Some(text) = element.text
        {
            *drawn.entry(text).or_default() += 1;
        }
    }
    let p = Palette::new(Scheme::Light, Contrast::Standard);
    let colors = p.swatches().map(|(name, _)| name.to_string());
    let steps = TYPE_SCALE.iter().map(|(name, _)| name.to_string());
    let step = |&(name, _): &(&'static str, f32)| {
        name.split_once('_')
            .map_or(name, |(_, step)| step)
            .to_string()
    };
    let spaces = SPACE_SCALE.iter().chain(RADIUS_SCALE).map(step);
    let mut wanted: BTreeMap<String, usize> = BTreeMap::new();
    for name in colors.into_iter().chain(steps).chain(spaces) {
        *wanted.entry(name).or_default() += 1;
    }
    // why: space and radius share step names, so each name must be drawn as often as the scales list it.
    for (name, times) in wanted {
        let count = drawn.get(&name).copied().unwrap_or_default();
        assert!(
            count >= times,
            "the gallery draws {name} {times} times, not {count}"
        );
    }
}

#[test]
fn the_tokens_page_draws_with_the_apps_palette_rule() {
    let mut rt = spur::app(Storage::memory()).headless_runtime(WINDOW, Env::new(false, 1.0));
    rt.update(|s, _| {
        s.preferences.set(APPEARANCE, Appearance::Light);
        s.increase_contrast = true;
    });
    rt.frame(0.0);
    settle(&mut rt);
    rt.open_playground("Design/Tokens", None);
    settle(&mut rt);
    let label = rt
        .elements()
        .into_iter()
        .find(|element| element.text.as_deref() == Some("secondary"))
        .and_then(|element| element.text_color);
    let increased = Palette::new(Scheme::Light, Contrast::Increased);
    assert_eq!(
        label,
        Some(increased.secondary),
        "swatch names follow Increase Contrast"
    );
}

fn selected(rt: &Runtime<State>, prefix: &str) -> Option<String> {
    let keyed = rt.elements().into_iter().filter_map(|item| {
        let key = item.key.filter(|key| key.starts_with(prefix))?;
        Some((key, item.item_selected))
    });
    keyed
        .into_iter()
        .find(|(_, selected)| *selected)
        .map(|(key, _)| key)
}

#[test]
fn the_list_selects_by_pointer_and_moves_by_key() {
    let mut rt = open("Recipes/List");
    assert_eq!(
        selected(&rt, "item-").as_deref(),
        Some("item-2"),
        "R selects the third item"
    );
    click(&mut rt, "item-5");
    assert_eq!(selected(&rt, "item-").as_deref(), Some("item-5"));
    press(&mut rt, Key::Down);
    assert_eq!(selected(&rt, "item-").as_deref(), Some("item-6"));
    press(&mut rt, Key::End);
    assert_eq!(
        selected(&rt, "item-").as_deref(),
        Some("item-499"),
        "End scrolls the last row in"
    );
    press(&mut rt, Key::Escape);
    assert!(shown(&rt, "item-499"));
    assert_eq!(selected(&rt, "item-"), None);
}

#[test]
fn the_playground_follows_the_appearance_preference() {
    let mut rt = open("Recipes/Form");
    rt.update(|s, _| s.preferences.set(APPEARANCE, Appearance::Dark));
    settle(&mut rt);
    let fill = rt.playground_element("name").map(|e| e.fill);
    assert_eq!(
        fill,
        Some(Palette::new(Scheme::Dark, Contrast::Standard).control)
    );
    assert!(is_disabled(&rt, "create"));
    type_into(&mut rt, "name", "Juniper");
    settle(&mut rt);
    assert!(!is_disabled(&rt, "create"));
}

fn has_text(rt: &Runtime<State>, text: &str) -> bool {
    rt.elements()
        .iter()
        .any(|element| element.text.as_deref() == Some(text))
}

#[test]
fn the_form_validates_and_submits_only_when_valid() {
    use spur::recipes::form::Plan;
    let mut rt = open("Recipes/Form");
    let created = "Created Juniper on Business.";
    assert!(is_disabled(&rt, "create"));
    type_into(&mut rt, "name", &"x".repeat(40));
    settle(&mut rt);
    assert!(is_disabled(&rt, "create"));
    assert!(has_text(&rt, "Use 32 characters or fewer."));
    type_into(&mut rt, "name", "Juniper");
    settle(&mut rt);
    choose(&mut rt, "plan", &Plan::ALL, Plan::Business);
    assert_eq!(value(&rt, "plan").as_deref(), Some("Business"));
    assert!(!has_text(&rt, created), "nothing is created before Create");
    act(&mut rt, "create");
    assert!(has_text(&rt, created));
}

fn asking(rt: &Runtime<State>) -> bool {
    let tree = rt.accessibility_tree();
    let mut nodes = tree.nodes.iter().map(|(_, node)| node);
    nodes.any(|node| node.role() == accesskit::Role::Dialog)
}

#[test]
fn the_dialog_confirms_cancels_and_closes_on_escape() {
    let mut rt = open("Recipes/Dialog");
    let open = asking;
    let archived = |rt: &Runtime<State>| has_text(rt, "The draft is in the archive.");
    assert!(open(&rt), "R opens it");
    act(&mut rt, "cancel");
    assert!(!open(&rt) && !archived(&rt), "Cancel closes it");
    click(&mut rt, "archive");
    assert!(open(&rt));
    press(&mut rt, Key::Escape);
    assert!(!open(&rt) && !archived(&rt), "Escape closes it");
    click(&mut rt, "archive");
    act(&mut rt, "confirm");
    assert!(!open(&rt) && archived(&rt), "Archive confirms");
    assert!(is_disabled(&rt, "archive"));
    click(&mut rt, "archive");
    assert!(!open(&rt), "the disabled button ignores the pointer");
}

#[test]
fn the_popup_menu_picks_from_options_in_state() {
    let mut rt = open("Recipes/Popup menu");
    act(&mut rt, "folder");
    assert!(rt.resolve_popup(Some("Desktop")).is_ok());
    settle(&mut rt);
    assert_eq!(value(&rt, "folder").as_deref(), Some("Desktop"));
    rt.playground_trigger('a');
    act(&mut rt, "folder");
    assert!(rt.resolve_popup(Some("Folder 4")).is_ok());
    settle(&mut rt);
    assert_eq!(value(&rt, "folder").as_deref(), Some("Folder 4"));
}

#[test]
fn focus_is_requested_through_text_edits_and_read_in_handlers() {
    let mut rt = open("Recipes/Focus");
    let field =
        |rt: &Runtime<State>| focused(rt).filter(|key| ["name", "email"].contains(&key.as_str()));
    assert_eq!(field(&rt).as_deref(), Some("name"), "Name asks for focus");
    press(&mut rt, Key::Tab);
    assert_eq!(field(&rt).as_deref(), Some("email"), "Tab follows the page");
    rt.key(KeyEvent {
        key: Key::Tab,
        mods: rune::Mods {
            shift: true,
            ..rune::Mods::default()
        },
    });
    settle(&mut rt);
    assert_eq!(field(&rt).as_deref(), Some("name"), "Shift-Tab goes back");
    press(&mut rt, Key::Enter);
    assert_eq!(field(&rt).as_deref(), Some("email"), "Return moves on");
    assert!(!has_text(&rt, "Return came from email."));
    press(&mut rt, Key::Enter);
    assert_eq!(field(&rt), None, "Return submits and blurs");
    assert!(has_text(&rt, "Return came from email."));
    click(&mut rt, "edit-email");
    assert_eq!(
        field(&rt).as_deref(),
        Some("email"),
        "a button requests focus"
    );
}
