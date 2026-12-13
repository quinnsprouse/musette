use crate::zone::{Effort, Ftp, PowerZone};

pub const LONG_BLOCK_SECONDS: u32 = 45;
pub const MAX_BLOCK_SECONDS: u32 = 6 * 60 * 60;
pub const MAX_TARGET_PERMILLE: u32 = 4_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockKind {
    WarmUp,
    CoolDown,
    Steady,
    Ramp,
    FreeRide,
}

// why: shares of FTP in thousandths, so a 0.57 in Zwift's file is 570 with no float.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    pub start_permille: u32,
    pub end_permille: u32,
    // why: partner plans can prescribe individual watts. Zwift's own files keep their usual 5 W steps.
    pub whole_watts: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SetPlace {
    pub index: u32,
    pub count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Block {
    pub seconds: u32,
    pub kind: BlockKind,
    pub target: Option<Target>,
    pub cadence_rpm: Option<u32>,
    pub set: Option<SetPlace>,
}

impl Block {
    fn new(seconds: u32, kind: BlockKind, target: Option<Target>) -> Block {
        Block {
            seconds,
            kind,
            target,
            cadence_rpm: None,
            set: None,
        }
    }

    fn moving(seconds: u32, kind: BlockKind, from: u32, to: u32) -> Block {
        let target = Target {
            start_permille: from,
            end_permille: to,
            whole_watts: false,
        };
        Block::new(seconds, kind, Some(target))
    }

    pub fn warm_up(seconds: u32, from_permille: u32, to_permille: u32) -> Block {
        Block::moving(seconds, BlockKind::WarmUp, from_permille, to_permille)
    }

    pub fn cool_down(seconds: u32, from_permille: u32, to_permille: u32) -> Block {
        Block::moving(seconds, BlockKind::CoolDown, from_permille, to_permille)
    }

    pub fn steady(seconds: u32, permille: u32) -> Block {
        Block::moving(seconds, BlockKind::Steady, permille, permille)
    }

    pub fn ramp(seconds: u32, from_permille: u32, to_permille: u32) -> Block {
        Block::moving(seconds, BlockKind::Ramp, from_permille, to_permille)
    }

    pub fn free_ride(seconds: u32) -> Block {
        Block::new(seconds, BlockKind::FreeRide, None)
    }

    pub fn with_cadence(self, rpm: u32) -> Block {
        Block {
            cadence_rpm: Some(rpm),
            ..self
        }
    }

    pub fn in_set(self, index: u32, count: u32) -> Block {
        Block {
            set: Some(SetPlace { index, count }),
            ..self
        }
    }

    pub fn ms(&self) -> u64 {
        u64::from(self.seconds).saturating_mul(1_000)
    }

    pub fn is_long(&self) -> bool {
        self.seconds >= LONG_BLOCK_SECONDS
    }

    fn live_target(&self) -> Option<Target> {
        match self.kind {
            BlockKind::FreeRide => None,
            BlockKind::WarmUp | BlockKind::CoolDown | BlockKind::Steady | BlockKind::Ramp => {
                self.target
            }
        }
    }

    // why: a steady block is flat; the others step once a second from start to end, reaching the end in the last second.
    pub fn target_permille_at(&self, into_ms: u64) -> Option<u32> {
        let target = self.live_target()?;
        let flat = match self.kind {
            BlockKind::Steady => true,
            BlockKind::WarmUp | BlockKind::CoolDown | BlockKind::Ramp | BlockKind::FreeRide => {
                target.start_permille == target.end_permille
            }
        };
        let steps = i64::from(self.seconds.saturating_sub(1));
        if flat || steps == 0 {
            return Some(target.start_permille);
        }
        let second = i64::try_from(into_ms / 1_000)
            .unwrap_or(i64::MAX)
            .min(steps);
        let start = i64::from(target.start_permille);
        let rise = i64::from(target.end_permille).saturating_sub(start);
        let moved = rise.saturating_mul(second).checked_div(steps).unwrap_or(0);
        u32::try_from(start.saturating_add(moved)).ok()
    }

    pub fn target_watts_at(&self, into_ms: u64, ftp: Ftp) -> Option<u32> {
        let share = self.target_permille_at(into_ms)?;
        Some(if self.target?.whole_watts {
            ftp.watts_at(share)
        } else {
            ftp.target_at(share)
        })
    }

    pub fn start_watts(&self, ftp: Ftp) -> Option<u32> {
        self.target_watts_at(0, ftp)
    }

    pub fn end_watts(&self, ftp: Ftp) -> Option<u32> {
        self.target_watts_at(self.ms().saturating_sub(1), ftp)
    }

    fn effort_for(&self, permille: Option<u32>) -> Option<Effort> {
        match self.kind {
            BlockKind::WarmUp => Some(Effort::WarmUp),
            BlockKind::CoolDown => Some(Effort::CoolDown),
            BlockKind::FreeRide => None,
            BlockKind::Steady | BlockKind::Ramp => {
                permille.map(|permille| Effort::Zone(PowerZone::for_permille(permille)))
            }
        }
    }

    // why: a free-ride block has no target, so its effort comes from the rider; the ride fills it in.
    pub fn effort_at(&self, into_ms: u64) -> Option<Effort> {
        self.effort_for(self.target_permille_at(into_ms))
    }

    pub fn peak_effort(&self) -> Option<Effort> {
        let peak = self
            .live_target()
            .map(|target| target.start_permille.max(target.end_permille));
        self.effort_for(peak)
    }
}
