mod install;

use crate::support::{self, act, settle};
use spur::{
    app::{
        Storage,
        update::{
            Failure, Load,
            service::{self, Transport},
        },
    },
    tokens::WINDOW,
};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

struct Fake {
    replies: Mutex<VecDeque<Result<Vec<u8>, Failure>>>,
    opened: Mutex<Vec<String>>,
    browser_fails: AtomicBool,
    // why: how each install ends, in order, and what each was asked to install.
    installs: Mutex<VecDeque<Result<(), Failure>>>,
    installed: Mutex<Vec<(String, spur_core::Version)>>,
}
impl Fake {
    fn new(replies: impl IntoIterator<Item = Result<Vec<u8>, Failure>>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into_iter().collect()),
            opened: Mutex::default(),
            browser_fails: AtomicBool::new(false),
            installs: Mutex::default(),
            installed: Mutex::default(),
        })
    }
}
impl Transport for Fake {
    fn get(&self, _: &dyn Fn() -> bool) -> Result<Vec<u8>, Failure> {
        self.replies
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .pop_front()
            .unwrap_or(Err(Failure::Interrupted))
    }
    fn open(&self, url: &str) -> Result<(), Failure> {
        if self.browser_fails.load(Ordering::Relaxed) {
            return Err(Failure::Refused);
        }
        self.opened
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push(url.into());
        Ok(())
    }
    fn install(
        &self,
        archive: &str,
        version: spur_core::Version,
        _: &dyn Fn() -> bool,
    ) -> Result<(), Failure> {
        self.installed
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push((archive.into(), version));
        self.installs
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .pop_front()
            .unwrap_or(Err(Failure::Uninstalled))
    }
}
fn feed(version: &str) -> Result<Vec<u8>, Failure> {
    Ok(format!(r#"{{"version":"{version}","url":"https://example.com/app.zip","notes":"Notes","checksum":"future"}}"#).into_bytes())
}
fn start(fake: Arc<Fake>, requested: bool) -> rune::Runtime<support::State> {
    let mut rt = support::launch(Storage::memory(), WINDOW);
    rt.update(move |s, _| {
        s.update.source(fake);
        s.update.check(requested);
    });
    settle(&mut rt);
    rt
}
#[test]
fn available_row_dialog_later_and_download() {
    let fake = Fake::new([feed("999.0.0")]);
    let mut rt = start(fake.clone(), false);
    assert!(!rt.state.update.open);
    assert!(support::rect(&rt, "update-available").is_some());
    act(&mut rt, "update-available");
    assert!(rt.state.update.open);
    assert!(support::rect(&rt, "update-card").is_some());
    assert!(
        !rt.state.is_modal(),
        "the card is part of Settings, so nothing is held behind it"
    );
    act(&mut rt, "update-later");
    assert!(!rt.state.update.open);
    assert!(support::rect(&rt, "update-card").is_none());
    assert!(support::rect(&rt, "update-available").is_some());
    act(&mut rt, "update-available");
    act(&mut rt, "update-install");
    assert!(!rt.state.update.open);
    assert_eq!(
        *fake
            .opened
            .lock()
            .unwrap_or_else(|error| error.into_inner()),
        ["https://example.com/app.zip"]
    );
}
#[test]
fn current_and_older_are_quiet_unless_requested() {
    for version in [spur::VERSION, "0.0.0"] {
        for requested in [false, true] {
            let rt = start(Fake::new([feed(version)]), requested);
            assert_eq!(rt.state.update.load, Load::Current);
            assert_eq!(rt.state.update.open, requested);
            assert!(support::rect(&rt, "update-available").is_none());
        }
    }
}
#[test]
fn failure_retry_and_silent_automatic_failure() {
    let mut rt = start(Fake::new([Err(Failure::Offline), feed("999.0.0")]), true);
    assert_eq!(rt.state.update.load, Load::Failed(Failure::Offline));
    act(&mut rt, "update-retry");
    assert_eq!(rt.state.update.load, Load::Available);
    let rt = start(Fake::new([Err(Failure::TimedOut)]), false);
    assert!(!rt.state.update.open);
    assert_eq!(
        rt.state.update.load,
        Load::Idle,
        "nobody asked, so nothing shows"
    );
}
#[test]
fn a_check_nobody_asked_for_leaves_an_open_dialog_alone() {
    let fake = Fake::new([feed("999.0.0"), Err(Failure::Offline)]);
    let mut rt = start(fake, false);
    act(&mut rt, "update-available");
    rt.update(|s, _| s.update.check(false));
    settle(&mut rt);
    assert_eq!(rt.state.update.load, Load::Available);
    assert!(rt.state.update.open);
}

#[test]
fn a_browser_that_does_not_open_says_so_and_can_be_tried_again() {
    let fake = Fake::new([feed("999.0.0")]);
    fake.browser_fails.store(true, Ordering::Relaxed);
    let mut rt = start(fake.clone(), false);
    act(&mut rt, "update-available");
    act(&mut rt, "update-install");
    assert_eq!(rt.state.update.load, Load::Failed(Failure::Unopened));
    assert!(
        rt.state.update.open,
        "the dialog comes back with the failure"
    );
    fake.browser_fails.store(false, Ordering::Relaxed);
    act(&mut rt, "update-retry");
    assert!(!rt.state.update.open, "the retry opens the browser itself");
    let opened = fake.opened.lock();
    assert_eq!(opened.map(|urls| urls.len()).ok(), Some(1));
}

#[test]
fn bad_feeds_fail_cleanly() {
    for (bytes, error) in [
        (vec![0; service::MAX_RESPONSE + 1], Failure::TooLarge),
        (b"not json".to_vec(), Failure::Unreadable),
        (
            br#"{"version":"1.0.0","url":"http://example.com","notes":""}"#.to_vec(),
            Failure::Unreadable,
        ),
    ] {
        let rt = start(Fake::new([Ok(bytes)]), true);
        assert_eq!(rt.state.update.load, Load::Failed(error));
    }
}
#[test]
fn modal_gates_keys_and_actions() {
    let mut rt = start(Fake::new([feed("999.0.0")]), false);
    rt.update(|s, _| s.update.reveal());
    settle(&mut rt);
    support::command(&mut rt, ',');
    assert_eq!(rt.state.route, spur::app::Route::Settings);
    for action in spur::app::actions() {
        rt.update(move |s, tx| (action.run)(s, tx));
    }
    assert_eq!(rt.state.route, spur::app::Route::Settings);
    support::press(&mut rt, rune::Key::Escape);
    assert!(!rt.state.update.open);
    assert_eq!(rt.state.route, spur::app::Route::Settings);
}

#[test]
fn notes_are_bounded_and_future_fields_are_accepted() {
    let notes = "é".repeat(service::MAX_NOTES + 1);
    let bytes = format!(
        r#"{{"version":"v1.2.3","url":"https://example.com/app.zip","notes":"{notes}","checksum":"future"}}"#
    );
    let release = service::decode(bytes.as_bytes());
    assert!(release.is_ok());
    if let Ok(release) = release {
        assert_eq!(release.notes.chars().count(), service::MAX_NOTES + 1);
        assert!(release.notes.ends_with('…'));
    }
}

// why: the pill offers a version each time the checker reports it, so every check that answers is handed on once and a check that failed is not.
#[test]
fn each_check_that_answers_is_reported_once_for_the_pill() {
    let fake = Fake::new([
        feed("999.0.0"),
        feed("999.0.0"),
        Err(Failure::Offline),
        feed(spur::VERSION),
    ]);
    let mut rt = start(fake, false);
    let newer = Some(spur_core::Version(999, 0, 0));
    assert_eq!(rt.state.update.report(), Some(newer));
    assert_eq!(rt.state.update.report(), None, "handed on once");
    for (found, check) in [
        (Some(newer), "the same version, found again"),
        (None, "a check that failed says nothing"),
        (Some(None), "nothing newer any more"),
    ] {
        rt.update(|s, _| s.update.check(false));
        settle(&mut rt);
        assert_eq!(rt.state.update.report(), found, "{check}");
    }
}

// why: the pill and the menu row ask for the download with no dialog open, and a browser that fails to open then raises the dialog as it does for the dialog's own button.
#[test]
fn a_download_asked_for_outside_the_dialog_opens_the_browser() {
    let fake = Fake::new([feed("999.0.0")]);
    let mut rt = start(fake.clone(), false);
    rt.update(|s, _| s.update.download());
    settle(&mut rt);
    assert!(!rt.state.update.open);
    let opened = fake.opened.lock().map(|urls| urls.clone()).ok();
    assert_eq!(
        opened.as_deref(),
        Some(&["https://example.com/app.zip".to_owned()][..])
    );
    fake.browser_fails.store(true, Ordering::Relaxed);
    rt.update(|s, _| s.update.download());
    settle(&mut rt);
    assert_eq!(rt.state.update.load, Load::Failed(Failure::Unopened));
    assert!(rt.state.update.open);
}
