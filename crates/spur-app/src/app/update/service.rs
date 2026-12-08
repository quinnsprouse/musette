use super::{Failure, Release};
use crate::log;
use serde::Deserialize;
use spur_core::Version;
pub use spur_platform::update::MAX_RESPONSE;

pub trait Transport: Send + Sync {
    fn get(&self, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, Failure>;
    fn open(&self, url: &str) -> Result<(), Failure>;
}

pub struct Live(pub &'static str);
impl Transport for Live {
    fn get(&self, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, Failure> {
        spur_platform::update::get(self.0, cancelled).map_err(Failure::from)
    }
    fn open(&self, url: &str) -> Result<(), Failure> {
        spur_platform::update::open(url).map_err(Failure::from)
    }
}

// why: older apps must accept future feed fields, including installation checksums.
#[derive(Deserialize)]
struct Feed {
    version: String,
    url: String,
    #[serde(default)]
    notes: String,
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
    let mut notes: String = feed.notes.chars().take(MAX_NOTES).collect();
    if feed.notes.chars().count() > MAX_NOTES {
        notes.push('…');
    }
    Ok(Release {
        version,
        url: feed.url,
        notes,
    })
}
