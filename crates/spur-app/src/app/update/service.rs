use super::{Failure, Release};
use crate::log;
use serde::Deserialize;
use spur_core::Version;
pub use spur_platform::update::MAX_RESPONSE;

pub trait Transport: Send + Sync {
    fn get(&self, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, Failure>;
    fn open(&self, url: &str) -> Result<(), Failure>;
    // why: puts the version in the archive where the running app is and arranges for it to open once this one quits. A transport that can't says so, and the caller falls back to the download page.
    fn install(
        &self,
        _archive: &str,
        _version: Version,
        _cancelled: &dyn Fn() -> bool,
    ) -> Result<(), Failure> {
        Err(Failure::Uninstalled)
    }
}

pub struct Live(pub &'static str);
impl Transport for Live {
    fn get(&self, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, Failure> {
        spur_platform::update::get(self.0, cancelled).map_err(Failure::from)
    }
    fn open(&self, url: &str) -> Result<(), Failure> {
        spur_platform::update::open(url).map_err(Failure::from)
    }
    fn install(
        &self,
        archive: &str,
        version: Version,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), Failure> {
        use spur_platform::update::install::{App, Stop, install, relaunch};
        let failed = |stop: Stop| {
            log::event("update", format_args!("install stopped: {stop:?}"));
            match stop {
                Stop::Download(spur_platform::update::Refusal::Offline) => Failure::Offline,
                Stop::Unsupported
                | Stop::Download(_)
                | Stop::Unpacked
                | Stop::Untrusted
                | Stop::WrongVersion
                | Stop::Unmoved
                | Stop::Interrupted => Failure::Uninstalled,
            }
        };
        let app = App::running().map_err(failed)?;
        let installed = install(&app, archive, &version.to_string(), cancelled).map_err(failed)?;
        log::event("update", format_args!("installed {version}"));
        // why: the new version is in place either way, so a helper that didn't start is logged and the app still quits; opening Musette again runs the new one.
        if let Err(stop) = relaunch(&installed) {
            log::event("update", format_args!("relaunch stopped: {stop:?}"));
        }
        Ok(())
    }
}

// why: older apps must accept future feed fields, including installation checksums.
#[derive(Deserialize)]
struct Feed {
    version: String,
    url: String,
    #[serde(default)]
    notes: String,
    // why: the zip the app installs by itself; a feed without one still offers its download page.
    #[serde(default)]
    archive: Option<String>,
}
pub const MAX_NOTES: usize = 2000;
pub const MAX_URL: usize = 2048;

pub fn decode(bytes: &[u8]) -> Result<Release, Failure> {
    if bytes.len() > MAX_RESPONSE {
        return Err(Failure::TooLarge);
    }
    let feed: Feed = serde_json::from_slice(bytes).map_err(|error| {
        log::event("update", format_args!("unreadable feed: {error}"));
        Failure::Unreadable
    })?;
    let version: Version = feed.version.parse().map_err(|_error| Failure::Unreadable)?;
    if feed.url.len() > MAX_URL || !spur_platform::update::https(&feed.url) {
        return Err(Failure::Unreadable);
    }
    let archive = feed
        .archive
        .filter(|url| url.len() <= MAX_URL && spur_platform::update::https(url));
    let mut notes: String = feed.notes.chars().take(MAX_NOTES).collect();
    if feed.notes.chars().count() > MAX_NOTES {
        notes.push('…');
    }
    Ok(Release {
        version,
        url: feed.url,
        notes,
        archive,
    })
}
