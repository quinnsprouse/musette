use super::power::{Ftp, MAX_FTP, MIN_FTP, TARGET_STEP_WATTS};
use std::collections::VecDeque;

// why: how many targets are kept: a few rides of the one a block that Zwift sets.
pub const MAX_FTP_TARGETS: usize = 96;

// why: how much of one block's power is kept, ten minutes at a reading a second, and how much there must be before it says what the block's target was.
pub const MAX_BLOCK_READINGS: usize = 600;
pub const MIN_BLOCK_READINGS: usize = 45;

// why: below this share of FTP a watt of rounding is several watts of FTP, so the target says too little.
pub const MIN_SAMPLE_PERMILLE: u32 = 300;

// why: Zwift sets targets in steps of `TARGET_STEP_WATTS`, so a target sits up to half a step from the exact share of FTP. In tenths of a watt.
pub const SAMPLE_SLACK_TENTHS: u32 = 25;

// why: once this many targets agree on an FTP, one that fits no FTP within `OUTLIER_PERMILLE` of it is taken as a sign the ride is in another block than thought, not as news about the rider.
pub const TRUSTED_SAMPLES: usize = 4;
pub const OUTLIER_PERMILLE: u32 = 150;

// why: one odd target is not a nudged trainer; a nudged one sends dozens a minute.
pub const NUDGED_AFTER: u32 = 2;

// why: the FTPs one target allows, in watts, both ends included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Allowed {
    low: u32,
    high: u32,
}

impl Allowed {
    fn of(watts: u32, permille: u32) -> Option<Allowed> {
        Self::with_slack(watts, permille, SAMPLE_SLACK_TENTHS)
    }

    fn with_slack(watts: u32, permille: u32, slack_tenths: u32) -> Option<Allowed> {
        if permille < MIN_SAMPLE_PERMILLE {
            return None;
        }
        let tenths = u64::from(watts).saturating_mul(10);
        let share = u64::from(permille);
        let slack = u64::from(slack_tenths);
        let low = tenths
            .saturating_sub(slack)
            .saturating_mul(100)
            .div_ceil(share);
        // why: half a step up is already the next target, so the high end stops one short of it.
        let high = tenths
            .saturating_add(slack)
            .saturating_mul(100)
            .saturating_sub(1)
            .checked_div(share)?;
        let low = u32::try_from(low).ok()?.max(MIN_FTP);
        let high = u32::try_from(high).ok()?.min(MAX_FTP);
        (low <= high).then_some(Allowed { low, high })
    }

    fn holds(self, ftp: u32) -> bool {
        (self.low..=self.high).contains(&ftp)
    }
}

// why: the power held through one block, which asked for `permille` thousandths of FTP throughout.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    permille: u32,
    watts: VecDeque<u32>,
}

impl Held {
    fn add(&mut self, watts: u32) {
        if self.watts.len() >= MAX_BLOCK_READINGS {
            self.watts.pop_front();
        }
        self.watts.push_back(watts);
    }

    // why: the target the block had: the middle reading, which a sprint, a coast or a slow start cannot pull the way an average is pulled, at the nearest step.
    fn target(&self) -> Option<u32> {
        if self.watts.len() < MIN_BLOCK_READINGS {
            return None;
        }
        let mut sorted: Vec<u32> = self.watts.iter().copied().collect();
        sorted.sort_unstable();
        let middle = sorted.get(sorted.len() / 2).copied()?;
        let steps = middle.saturating_add(TARGET_STEP_WATTS / 2) / TARGET_STEP_WATTS;
        Some(steps.saturating_mul(TARGET_STEP_WATTS))
    }

    fn allowed(&self) -> Option<Allowed> {
        Allowed::of(self.target()?, self.permille)
    }
}

// why: Zwift keeps a rider's FTP on its servers, so nothing on the Mac states it. But each target Zwift sets is a share of that FTP, and the workout says which share, so every target narrows the FTP down; the answer is the FTP the most targets allow.
// why: a trainer matched to a separate power meter is different: Zwift keeps nudging what it sends the trainer until the meter reads the target, so those numbers wander around the real one. They show as targets that are not a step of 5 W. From then on the targets are set aside, and each block's target is read from the power the rider held through it, because the nudging is exactly what holds that power on the target.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FtpLearner {
    targets: VecDeque<Allowed>,
    partner: Option<(u32, Allowed)>,
    off_step: u32,
    held: Held,
    best: Option<(Ftp, usize)>,
}

impl FtpLearner {
    pub(crate) fn clear_partner(&mut self) {
        self.partner = None;
    }

    // why: a single ERG command can be a power-meter adjustment. Require two distinct prescriptions to agree to the nearest watt before changing the rider's FTP for a partner plan.
    pub(crate) fn whole_target(&mut self, watts: u32, share: u32, in_use: Ftp) {
        let Some(range) = Allowed::with_slack(watts, share, 5) else {
            return;
        };
        let Some((previous, held)) = self.partner.replace((share, range)) else {
            return;
        };
        if share == previous {
            return;
        }
        let common = Allowed {
            low: held.low.max(range.low),
            high: held.high.min(range.high),
        };
        if common.low <= common.high {
            self.keep(common);
            self.best = self.most_agreed(in_use).or(self.best);
        }
    }

    pub fn best(&self) -> Option<Ftp> {
        self.best.map(|(ftp, _)| ftp)
    }

    // why: true once the targets have been seen to be nudged, so they no longer say which block Zwift is in either.
    pub fn is_adjusted(&self) -> bool {
        self.off_step >= NUDGED_AFTER
    }

    // why: `watts` is a target Zwift set while the workout asked for `permille` thousandths of FTP, and `in_use` is the FTP in use now, which is kept wherever the targets allow it so the answer does not shift between rides that agree.
    pub fn add_target(&mut self, watts: u32, permille: u32, in_use: Ftp) {
        if self.is_adjusted() {
            return;
        }
        if !watts.is_multiple_of(TARGET_STEP_WATTS) {
            self.off_step = self.off_step.saturating_add(1);
            return;
        }
        if let Some(allowed) = Allowed::of(watts, permille) {
            self.keep(allowed);
            self.best = self.most_agreed(in_use);
        }
    }

    // why: `watts` is what the rider put out while the workout asked for `permille` thousandths of FTP. It counts only with nudged targets, which is the one case where the power is known to be held on the target. A new share is a new block, so the block before it is kept as one target and the readings start again.
    pub fn add_reading(&mut self, watts: u32, permille: u32, in_use: Ftp) {
        if !self.is_adjusted() {
            return;
        }
        if permille != self.held.permille {
            if let Some(allowed) = self.held.allowed() {
                self.keep(allowed);
            }
            self.held = Held {
                permille,
                watts: VecDeque::new(),
            };
        }
        self.held.add(watts);
        self.best = self.most_agreed(in_use).or(self.best);
    }

    fn keep(&mut self, allowed: Allowed) {
        if self.is_outlier(allowed) {
            return;
        }
        if self.targets.len() >= MAX_FTP_TARGETS {
            self.targets.pop_front();
        }
        self.targets.push_back(allowed);
    }

    fn is_outlier(&self, allowed: Allowed) -> bool {
        let Some((ftp, agreeing)) = self.best else {
            return false;
        };
        if agreeing < TRUSTED_SAMPLES {
            return false;
        }
        let ftp = u64::from(ftp.watts());
        let reach = ftp.saturating_mul(u64::from(OUTLIER_PERMILLE)) / 1_000;
        u64::from(allowed.high) < ftp.saturating_sub(reach)
            || u64::from(allowed.low) > ftp.saturating_add(reach)
    }

    // why: every target kept, and the one the block being ridden has shown so far.
    fn all(&self) -> impl Iterator<Item = Allowed> + '_ {
        let riding = self
            .held
            .allowed()
            .filter(|allowed| !self.is_outlier(*allowed));
        self.targets.iter().copied().chain(riding)
    }

    // why: the most targets always agree at the low end of one of them, so only those are tried; of two stretches with as many, the lower. The answer is `in_use` when the stretch they share allows it, otherwise the middle of that stretch.
    fn most_agreed(&self, in_use: Ftp) -> Option<(Ftp, usize)> {
        let agreeing = |ftp: u32| self.all().filter(move |allowed| allowed.holds(ftp));
        let (low, count) = self
            .all()
            .map(|allowed| (allowed.low, agreeing(allowed.low).count()))
            .min_by_key(|&(low, count)| (std::cmp::Reverse(count), low))?;
        let high = agreeing(low).map(|allowed| allowed.high).min()?;
        if (low..=high).contains(&in_use.watts()) {
            return Some((in_use, count));
        }
        let middle = low.saturating_add(high.saturating_sub(low) / 2);
        Ftp::new(middle).map(|ftp| (ftp, count))
    }
}
