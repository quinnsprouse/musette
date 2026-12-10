use super::{Fake, start};
use crate::support::{act, settle};
use spur::app::update::{Failure, Load, Step, service};
use spur_core::Version;
use std::sync::Arc;

const ARCHIVE: &str = "https://example.com/App-999.0.0.zip";
const PAGE: &str = "https://example.com/app.dmg";

fn feed_with_archive() -> Result<Vec<u8>, Failure> {
    Ok(
        format!(r#"{{"version":"999.0.0","url":"{PAGE}","notes":"Notes","archive":"{ARCHIVE}"}}"#)
            .into_bytes(),
    )
}

fn ends(results: impl IntoIterator<Item = Result<(), Failure>>) -> Arc<Fake> {
    let fake = Fake::new([feed_with_archive()]);
    if let Ok(mut installs) = fake.installs.lock() {
        installs.extend(results);
    }
    fake
}

fn opened(fake: &Fake) -> Vec<String> {
    fake.opened
        .lock()
        .map(|urls| urls.clone())
        .unwrap_or_default()
}

fn installed(fake: &Fake) -> Vec<(String, Version)> {
    fake.installed
        .lock()
        .map(|asked| asked.clone())
        .unwrap_or_default()
}

// why: Update installs the archive the feed names and never opens the browser; the last step tells the app to quit so the new version opens.
#[test]
fn update_installs_the_archive_and_ends_ready_to_quit() {
    let fake = ends([Ok(())]);
    let mut rt = start(fake.clone(), false);
    rt.update(|s, _| {
        s.update.install();
        assert_eq!(s.update.load, Load::Installing);
        assert_eq!(s.update.step(), Some(Step::Began));
        s.update.install();
        assert_eq!(s.update.step(), None, "a second press starts nothing");
    });
    settle(&mut rt);
    assert_eq!(installed(&fake), [(ARCHIVE.to_owned(), Version(999, 0, 0))]);
    assert_eq!(rt.state.update.step(), Some(Step::Installed));
    assert_eq!(rt.state.update.step(), None, "handed on once");
    assert!(opened(&fake).is_empty());
}

#[test]
fn the_dialogs_update_button_installs_and_says_so() {
    let fake = ends([Ok(())]);
    let mut rt = start(fake.clone(), false);
    act(&mut rt, "update-available");
    act(&mut rt, "update-install");
    assert_eq!(installed(&fake).len(), 1);
    assert_eq!(rt.state.update.step(), Some(Step::Installed));
}

// why: with no connection the browser could not fetch it either, so the offer comes back and an open dialog says why.
#[test]
fn an_install_with_no_connection_brings_the_offer_back() {
    let fake = ends([Err(Failure::Offline), Err(Failure::Offline)]);
    let mut rt = start(fake.clone(), false);
    rt.update(|s, _| s.update.install());
    settle(&mut rt);
    assert_eq!(rt.state.update.step(), Some(Step::Retry));
    assert_eq!(rt.state.update.load, Load::Available);
    assert!(!rt.state.update.open, "nothing opens that was not open");
    act(&mut rt, "update-available");
    act(&mut rt, "update-install");
    assert_eq!(rt.state.update.load, Load::Failed(Failure::Offline));
    assert!(rt.state.update.open);
    assert!(opened(&fake).is_empty());
}

// why: any other failure leaves the app as it was, and the download page still gets the person the new version.
#[test]
fn an_install_that_fails_opens_the_download_page() {
    let fake = ends([Err(Failure::Uninstalled)]);
    let mut rt = start(fake.clone(), false);
    rt.update(|s, _| s.update.install());
    settle(&mut rt);
    assert_eq!(opened(&fake), [PAGE]);
    assert_eq!(rt.state.update.step(), Some(Step::HandedOver));
    assert_eq!(rt.state.update.load, Load::Available);
}

// why: a feed written before archives, or one whose archive is not HTTPS, still updates the old way.
#[test]
fn a_feed_with_no_usable_archive_opens_the_download_page() {
    for archive in ["", r#","archive":"http://example.com/App.zip""#] {
        let bytes = format!(r#"{{"version":"999.0.0","url":"{PAGE}"{archive}}}"#).into_bytes();
        assert_eq!(
            service::decode(&bytes).map(|release| release.archive),
            Ok(None)
        );
        let fake = Fake::new([Ok(bytes)]);
        let mut rt = start(fake.clone(), false);
        rt.update(|s, _| s.update.install());
        settle(&mut rt);
        assert_eq!(opened(&fake), [PAGE]);
        assert!(installed(&fake).is_empty());
        assert_eq!(rt.state.update.step(), Some(Step::HandedOver));
    }
}
