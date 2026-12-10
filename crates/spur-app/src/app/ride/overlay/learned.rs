use super::Overlay;
use crate::{app, log};

impl Overlay {
    // why: Zwift's targets showed an FTP, or a new one. The window's state saves it, as it saves the spot a dragged pill was dropped on, so the next launch starts from it. Stories, tests and the bench have no window, and there the ride alone keeps it.
    pub(super) fn tell_ftp(&mut self) {
        let Some(mover) = &self.mover else {
            return;
        };
        let learned = self.ride.learned_ftp();
        if learned == self.told_ftp {
            return;
        }
        self.told_ftp = learned;
        if let Some(ftp) = learned {
            log::event(
                "ride",
                format_args!("Zwift's targets show an FTP of {} W", ftp.watts()),
            );
            mover
                .window
                .update(move |s, _| app::save_learned_ftp(s, ftp));
        }
    }
}
