use super::show;
use crate::support::{Folder, State, click, launch, settle};
use rune::Runtime;
use spur::app::login::{Problem, Service, Status};
use spur::screens::settings::Tab;
use spur::tokens::WINDOW;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, MutexGuard},
};

const SWITCH: &str = "open-at-login";

// why: macOS's login items for a test: what it holds, what it will answer after each change it is asked for, and every change it was asked for.
struct Fake {
    held: Mutex<Status>,
    replies: Mutex<VecDeque<Status>>,
    asked: Mutex<Vec<bool>>,
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|error| error.into_inner())
}

impl Fake {
    fn holding(status: Status) -> Arc<Self> {
        Arc::new(Self {
            held: Mutex::new(status),
            replies: Mutex::default(),
            asked: Mutex::default(),
        })
    }

    // why: the next change ends with macOS holding this, whatever was asked.
    fn will_answer(&self, status: Status) {
        lock(&self.replies).push_back(status);
    }

    // why: the rider changing the list themselves, under Login Items in System Settings.
    fn hold(&self, status: Status) {
        *lock(&self.held) = status;
    }

    fn asked(&self) -> Vec<bool> {
        lock(&self.asked).clone()
    }
}

impl Service for Fake {
    fn status(&self) -> Status {
        *lock(&self.held)
    }
    fn set(&self, open: bool) {
        lock(&self.asked).push(open);
        let obeyed = if open { Status::On } else { Status::Off };
        let next = lock(&self.replies).pop_front().unwrap_or(obeyed);
        self.hold(next);
    }
}

// why: a live launch: the service is there, and is read as it is when the window first comes forward.
fn start(fake: &Arc<Fake>, folder: &Folder) -> Runtime<State> {
    let mut rt = launch(folder.storage(), WINDOW);
    let service = fake.clone();
    rt.update(move |s, _| {
        s.login.service(service);
        s.login.refresh();
    });
    settle(&mut rt);
    show(&mut rt, Tab::Overlay);
    rt
}

// why: the switch as assistive technology reads it: turned on, unavailable, and the note under its title.
fn switch(rt: &Runtime<State>) -> (bool, bool, String) {
    let tree = rt.accessibility_tree();
    let node = tree
        .nodes
        .iter()
        .find(|(_, node)| node.author_id() == Some(SWITCH))
        .map(|(_, node)| node);
    assert!(node.is_some(), "no switch keyed {SWITCH}");
    node.map_or_else(Default::default, |node| {
        (
            node.toggled() == Some(accesskit::Toggled::True),
            node.is_disabled(),
            node.description().unwrap_or_default().to_owned(),
        )
    })
}

fn come_forward(rt: &mut Runtime<State>) {
    rt.window_focus(false);
    rt.window_focus(true);
    settle(rt);
}

#[test]
fn nothing_is_added_to_the_login_items_until_the_switch_is_turned_on() {
    let fake = Fake::holding(Status::Off);
    let mut rt = start(&fake, &Folder::new("login-default"));
    come_forward(&mut rt);
    assert_eq!(fake.asked(), Vec::<bool>::new());
    assert_eq!(
        switch(&rt),
        (
            false,
            false,
            "Starts in the menu bar, ready for Zwift".to_owned()
        )
    );
}

#[test]
fn the_switch_asks_macos_shows_its_answer_and_saves_nothing() {
    let folder = Folder::new("login-switch");
    let fake = Fake::holding(Status::Off);
    let mut rt = start(&fake, &folder);
    click(&mut rt, SWITCH);
    assert_eq!(fake.asked(), [true]);
    assert_eq!(rt.state.login.status(), Status::On);
    assert!(switch(&rt).0);
    click(&mut rt, SWITCH);
    assert_eq!(fake.asked(), [true, false]);
    assert_eq!(rt.state.login.status(), Status::Off);
    assert!(!switch(&rt).0);
    assert!(
        !folder.file("prefs.json").exists(),
        "macOS keeps the answer, so the preferences hold nothing of it"
    );
}

#[test]
fn a_switch_macos_holds_back_stays_off_and_says_where_to_allow_it() {
    let fake = Fake::holding(Status::Off);
    let mut rt = start(&fake, &Folder::new("login-approval"));
    fake.will_answer(Status::NeedsApproval);
    click(&mut rt, SWITCH);
    assert_eq!(fake.asked(), [true]);
    assert_eq!(
        switch(&rt),
        (
            false,
            false,
            "Allow Musette under Login Items in System Settings".to_owned()
        )
    );
    fake.hold(Status::On);
    come_forward(&mut rt);
    assert!(switch(&rt).0, "allowed in System Settings, so it is on");
}

#[test]
fn a_change_macos_refuses_leaves_the_switch_as_it_was_and_says_what_to_do() {
    let fake = Fake::holding(Status::Off);
    let mut rt = start(&fake, &Folder::new("login-refused"));
    fake.will_answer(Status::Off);
    click(&mut rt, SWITCH);
    assert_eq!(rt.state.login.problem(), Some(Problem::NotAdded));
    let (on, unavailable, note) = switch(&rt);
    assert!(!on && !unavailable);
    assert!(note.contains("Add Musette under Login Items"), "{note}");

    click(&mut rt, SWITCH);
    assert_eq!(rt.state.login.problem(), None, "the second try held");
    assert!(switch(&rt).0);

    fake.will_answer(Status::On);
    click(&mut rt, SWITCH);
    assert_eq!(fake.asked(), [true, true, false]);
    assert_eq!(rt.state.login.problem(), Some(Problem::NotRemoved));
    let (on, _, note) = switch(&rt);
    assert!(on);
    assert!(note.contains("Remove Musette under Login Items"), "{note}");
}

// why: the rider can take Musette out of the list in System Settings, so the switch is read again each time the window comes forward.
#[test]
fn the_switch_shows_what_macos_holds_each_time_settings_comes_forward() {
    let fake = Fake::holding(Status::On);
    let mut rt = start(&fake, &Folder::new("login-forward"));
    assert!(switch(&rt).0);
    fake.hold(Status::Off);
    come_forward(&mut rt);
    assert!(!switch(&rt).0);
    assert_eq!(fake.asked(), Vec::<bool>::new(), "reading changes nothing");
}

#[test]
fn outside_the_signed_app_the_switch_is_unavailable_and_says_why() {
    let unavailable = (false, true, "Needs the signed app".to_owned());
    let mut rt = launch(Folder::new("login-no-service").storage(), WINDOW);
    show(&mut rt, Tab::Overlay);
    come_forward(&mut rt);
    assert_eq!(
        switch(&rt),
        unavailable,
        "a replay or a test has no service"
    );

    let fake = Fake::holding(Status::Unavailable);
    let mut rt = start(&fake, &Folder::new("login-unsigned"));
    assert_eq!(
        switch(&rt),
        unavailable,
        "an unsigned run has one that can't"
    );
    click(&mut rt, SWITCH);
    rt.update(|s, _| s.login.set(true));
    settle(&mut rt);
    assert_eq!(fake.asked(), Vec::<bool>::new());
    assert_eq!(switch(&rt), unavailable);
}
