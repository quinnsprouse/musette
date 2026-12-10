mod drawn;

use super::playing;
use spur::app::ride::{
    Choice, Notice, Overlay, REPLAY_EPOCH_MS, STORY_VERSION, UPDATE_ROW, choice, fixture, script,
};
use spur_platform::status_item::MenuEntry;

fn at(name: &str, second: u32) -> Overlay {
    let script = script(name);
    assert!(script.is_some(), "a script named {name}");
    script.map_or_else(|| playing(name), |script| fixture(script, second))
}

fn ms(second: u64) -> u64 {
    REPLAY_EPOCH_MS.saturating_add(second.saturating_mul(1_000))
}

fn menu_row(overlay: &Overlay) -> Option<String> {
    overlay.menu(0).into_iter().find_map(|entry| match entry {
        MenuEntry::Item(item) if item.id == UPDATE_ROW => Some(item.title),
        MenuEntry::Item(_)
        | MenuEntry::Header(_)
        | MenuEntry::Separator
        | MenuEntry::Submenu { .. } => None,
    })
}

#[test]
fn a_newer_version_is_offered_in_the_pill_while_no_workout_is_running() {
    for (name, second) in [
        ("waiting", 0),
        ("found", 4),
        ("numbers", 20),
        ("floor", 2),
        ("finish", 600),
        ("finish", 640),
        ("demo", 432),
    ] {
        let mut overlay = at(name, second);
        assert_eq!(overlay.notice(), None, "{name} at {second}: nothing yet");
        assert!(overlay.offer(Some(STORY_VERSION)), "{name} at {second}");
        assert_eq!(
            overlay.notice(),
            Some(Notice::Ready(STORY_VERSION)),
            "{name} at {second}"
        );
    }
}

#[test]
fn nothing_is_offered_during_a_workout_a_pause_or_one_musette_cannot_time() {
    for (name, second) in [("efforts", 450), ("demo", 110), ("route", 30)] {
        let mut overlay = at(name, second);
        assert!(
            !overlay.offer(Some(STORY_VERSION)),
            "{name} at {second}: the pill does not change"
        );
        assert_eq!(overlay.notice(), None, "{name} at {second}");
        assert_eq!(
            overlay.offered(),
            Some(STORY_VERSION),
            "{name}: the version is still known"
        );
    }
}

#[test]
fn the_notice_steps_aside_when_a_workout_starts_and_returns_when_it_ends() {
    let mut overlay = playing("finish");
    overlay.tick(ms(1));
    overlay.offer(Some(STORY_VERSION));
    assert_eq!(
        overlay.notice(),
        Some(Notice::Ready(STORY_VERSION)),
        "before the start"
    );
    overlay.tick(ms(300));
    assert_eq!(overlay.notice(), None, "in the workout");
    overlay.tick(ms(600));
    assert_eq!(
        overlay.notice(),
        Some(Notice::Ready(STORY_VERSION)),
        "after the finish"
    );
    overlay.tick(ms(640));
    assert_eq!(
        overlay.notice(),
        Some(Notice::Ready(STORY_VERSION)),
        "riding on past it"
    );
}

#[test]
fn a_hidden_pill_offers_nothing() {
    let mut overlay = at("numbers", 20);
    overlay.offer(Some(STORY_VERSION));
    let mut tx = rune::Tx::default();
    overlay.press(spur::app::ride::Control::Overlay, &mut tx);
    assert!(overlay.snapshot().hidden);
    assert_eq!(overlay.notice(), None);
}

#[test]
fn later_holds_until_the_checker_reports_the_version_again() {
    let mut overlay = at("numbers", 20);
    overlay.offer(Some(STORY_VERSION));
    assert!(overlay.put_away());
    assert_eq!(overlay.notice(), None);
    assert!(
        menu_row(&overlay).is_some(),
        "the menu still offers the update"
    );
    assert!(!overlay.put_away(), "putting it away twice changes nothing");
    assert!(
        overlay.offer(Some(STORY_VERSION)),
        "the next check's report"
    );
    assert_eq!(overlay.notice(), Some(Notice::Ready(STORY_VERSION)));
    assert!(overlay.offer(None), "a check that finds nothing newer");
    assert_eq!((overlay.notice(), overlay.offered()), (None, None));
}

#[test]
fn update_keeps_the_menu_row_and_can_be_chosen_again_from_it() {
    let mut overlay = at("numbers", 20);
    let mut tx = rune::Tx::default();
    assert!(
        !overlay.update_now(&mut tx),
        "with nothing offered it does nothing"
    );
    overlay.offer(Some(STORY_VERSION));
    assert!(overlay.update_now(&mut tx));
    assert_eq!(overlay.notice(), None);
    assert_eq!(overlay.offered(), Some(STORY_VERSION));
    assert!(
        !overlay.update_now(&mut tx),
        "from the menu, with the notice already away, the pill does not change"
    );
}

// why: the app answers Update by saying an install began; the pill says so in the notice's place, put away or not, and the same offer comes back if the install could not start for want of a connection.
#[test]
fn an_install_that_began_shows_in_the_notice_until_it_ends() {
    let mut overlay = at("numbers", 20);
    let mut tx = rune::Tx::default();
    assert!(!overlay.update_began(&mut tx), "with nothing offered");
    overlay.offer(Some(STORY_VERSION));
    overlay.put_away();
    assert!(overlay.update_began(&mut tx), "begun from the menu's row");
    assert_eq!(overlay.notice(), Some(Notice::Updating(STORY_VERSION)));
    assert!(menu_row(&overlay).is_some());
    assert!(overlay.offer(Some(STORY_VERSION)), "offline: offered again");
    assert_eq!(overlay.notice(), Some(Notice::Ready(STORY_VERSION)));
    overlay.update_began(&mut tx);
    assert!(overlay.put_away(), "handed to the browser");
    assert_eq!(overlay.notice(), None);
}

// why: only the two actions take a press of their own; the rest of the pill, the notice's words included, is still the pill, and a click there opens the bar as it always has.
#[test]
fn the_menu_has_a_row_for_as_long_as_a_newer_version_is_known() {
    let title = format!("Update {} to {STORY_VERSION}", spur::TITLE);
    assert_eq!(choice(UPDATE_ROW), Some(Choice::Update));
    for (name, second) in [("waiting", 0), ("efforts", 450), ("finish", 600)] {
        let mut overlay = at(name, second);
        assert_eq!(menu_row(&overlay), None, "{name}: nothing newer is known");
        overlay.offer(Some(STORY_VERSION));
        assert_eq!(menu_row(&overlay), Some(title.clone()), "{name}");
        overlay.put_away();
        assert_eq!(
            menu_row(&overlay),
            Some(title.clone()),
            "{name}, after Later"
        );
        overlay.offer(None);
        assert_eq!(menu_row(&overlay), None, "{name}: up to date again");
    }
}

#[test]
fn a_pill_that_offers_an_update_raises_no_line_about_its_own_click() {
    let mut overlay = at("numbers", 20);
    overlay.rest_on();
    assert!(overlay.hint().is_some(), "without an offer the line is up");
    overlay.offer(Some(STORY_VERSION));
    assert_eq!(overlay.hint(), None);
    overlay.put_away();
    assert!(overlay.hint().is_some(), "put away, the line is back");
}
