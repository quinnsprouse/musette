use super::rules::{LEARN_GUARD_MS, LEARN_SETTLE_MS};
use super::{Ride, Stage};
use crate::zone::Ftp;

impl Ride {
    // why: the FTP every target and zone is worked out from: the rider's own when they set one, otherwise what Zwift has shown, and until it has, where the ride was told to start.
    pub fn ftp(&self) -> Ftp {
        self.learned_ftp().unwrap_or(self.config.ftp)
    }

    // why: None when the rider set their own FTP, and until Zwift has shown one.
    pub fn learned_ftp(&self) -> Option<Ftp> {
        self.learner.best().filter(|_| self.config.learn_ftp)
    }

    // why: the shares of FTP a target arriving now could be for. Zwift sets a block's target as the block begins, and Musette's clock can be a few seconds either side of Zwift's, so near a boundary the block before and the block after are offered too. Before the start it can only be the first block's.
    fn shares_near(&self, at: u64) -> Vec<u32> {
        let Some(workout) = self.plan.workout() else {
            return Vec::new();
        };
        let elapsed = match &self.stage {
            Stage::Before { .. } => {
                let first = workout.locate(0);
                return first
                    .and_then(|first| first.block.target_permille_at(0))
                    .into_iter()
                    .collect();
            }
            Stage::Workout(clock) => self.elapsed(clock, at),
            Stage::Done { .. } | Stage::Free => return Vec::new(),
        };
        let Some(here) = workout.locate(elapsed) else {
            return Vec::new();
        };
        let into = elapsed.saturating_sub(here.start_ms);
        let left = here.block.ms().saturating_sub(into);
        let next = workout
            .locate(elapsed.saturating_add(LEARN_GUARD_MS))
            .filter(|next| next.index != here.index && left <= LEARN_GUARD_MS)
            .and_then(|next| next.block.target_permille_at(0));
        let before = here
            .start_ms
            .checked_sub(1)
            .filter(|_| into <= LEARN_GUARD_MS)
            .and_then(|last| workout.locate(last))
            .and_then(|before| before.block.target_permille_at(before.block.ms()));
        // why: the block about to begin comes first, so with no FTP to judge by a target on a boundary is read as the new block's.
        next.into_iter()
            .chain(here.block.target_permille_at(into))
            .chain(before)
            .collect()
    }

    // why: of the shares a target could be for, the one that best fits the FTP already found; with none found yet, the first.
    pub(super) fn learn_target(&mut self, watts: u32, at: u64) {
        let shares = self.shares_near(at);
        let held = self.ftp();
        if self
            .plan
            .workout()
            .is_some_and(|workout| workout.whole_watts())
        {
            if let Some(share) = shares
                .into_iter()
                .min_by_key(|share| held.watts_at(*share).abs_diff(watts))
            {
                self.learner.whole_target(watts, share, held);
            }
            return;
        }
        let fit = |share: &u32| {
            self.learner
                .best()
                .map_or(0, |ftp| ftp.target_at(*share).abs_diff(watts))
        };
        if let Some(share) = shares.iter().copied().min_by_key(fit) {
            self.learner.add_target(watts, share, held);
        }
    }

    // why: the rider's power says something about the FTP only where the target has had time to be reached and the clock is running: past the first seconds of a block, short of its end, and not while paused or stopped.
    pub(super) fn learn_reading(&mut self, watts: u32, at: u64) {
        let Some(position) = self.position(at) else {
            return;
        };
        let settled = position.into_ms >= LEARN_SETTLE_MS && position.left_ms >= LEARN_GUARD_MS;
        if position.held
            || !settled
            || position
                .block
                .target
                .is_some_and(|target| target.whole_watts)
        {
            return;
        }
        let held = self.ftp();
        if let Some(share) = position.block.target_permille_at(position.into_ms) {
            self.learner.add_reading(watts, share, held);
        }
    }
}
