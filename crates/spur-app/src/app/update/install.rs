use super::{Failure, Load, State};
use crate::log;

// why: what an install just did, for `app::poll` to act on once: tell the pill it began, bring the offer back, put it away because the browser has the download, or quit so the new version opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Began,
    Retry,
    HandedOver,
    Installed,
}

impl State {
    // why: Update, wherever it is pressed. With an archive in the feed the app replaces itself; without one, as from a feed written before archives, it opens the download page.
    pub fn install(&mut self) {
        let (Some(release), Some(source)) = (&self.available, self.source.clone()) else {
            return;
        };
        if self.installs.is_busy() {
            return;
        }
        let version = release.version;
        let Some(archive) = release.archive.clone() else {
            log::event("update", "the feed names no archive; opening the download");
            return self.hand_over();
        };
        log::event("update", format_args!("installing {version}"));
        self.load = Load::Installing;
        self.step = Some(Step::Began);
        self.installs.start((), move |cancel| {
            Some(source.install(&archive, version, &|| cancel.is_cancelled()))
        });
    }

    fn hand_over(&mut self) {
        self.load = Load::Available;
        self.download();
        self.step = Some(Step::HandedOver);
    }

    pub(super) fn installed(&mut self, result: Result<(), Failure>) {
        match result {
            Ok(()) => self.step = Some(Step::Installed),
            // why: the browser couldn't fetch it either, so the offer comes back for when there is a connection. An open dialog says why.
            Err(Failure::Offline) => {
                self.load = if self.open {
                    Load::Failed(Failure::Offline)
                } else {
                    Load::Available
                };
                self.step = Some(Step::Retry);
            }
            // why: any other failure leaves the app as it was, and the download page still gets the person the new version.
            Err(error) => {
                log::event("update", format_args!("install failed: {error:?}"));
                self.hand_over();
            }
        }
    }

    pub fn step(&mut self) -> Option<Step> {
        self.step.take()
    }

    pub fn newer(&self) -> Option<spur_core::Version> {
        self.available.as_ref().map(|release| release.version)
    }
}
