use spur_core::ride::WorkoutView;
use spur_core::workout::{PROFILE_FULL_HEIGHT, Plan, ProfileBar};
use spur_core::zone::Effort;

// why: one bar of the workout profile. Width follows the block's length and height its target, in thousandths of the tallest; the ink says where the rider is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub seconds: u16,
    pub start: u16,
    pub end: u16,
    pub ink: CellInk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellInk {
    Other,
    Now,
    // why: the finish fills each ridden block with its effort's colour, the one place many colours show at once.
    Effort(Effort),
}

fn height(permille: u32) -> u16 {
    u16::try_from(permille.min(PROFILE_FULL_HEIGHT)).unwrap_or(u16::MAX)
}

fn cell(bar: &ProfileBar, ink: CellInk) -> Cell {
    Cell {
        seconds: u16::try_from(bar.seconds).unwrap_or(u16::MAX),
        start: height(bar.start_height),
        end: height(bar.end_height),
        ink,
    }
}

pub fn workout(view: &WorkoutView) -> Vec<Cell> {
    view.profile()
        .iter()
        .enumerate()
        .map(|(index, bar)| {
            let ink = if index == view.block {
                CellInk::Now
            } else {
                CellInk::Other
            };
            cell(bar, ink)
        })
        .collect()
}

pub fn finished(plan: &Plan, done: usize) -> Vec<Cell> {
    let Some(workout) = plan.workout() else {
        return Vec::new();
    };
    workout
        .profile()
        .iter()
        .enumerate()
        .map(|(index, bar)| {
            let ink = match bar.effort {
                Some(effort) if index < done => CellInk::Effort(effort),
                Some(_) | None => CellInk::Other,
            };
            cell(bar, ink)
        })
        .collect()
}

// why: a synced workout has real durations and watts for just the on-screen rows. Use the same geometry and current-block ink as a local plan, without assuming an FTP or filling unknown rows.
pub fn visible(profile: &spur_core::zwift_hud::Profile) -> Vec<Cell> {
    let peak = profile
        .blocks()
        .map(|bar| bar.watts)
        .max()
        .unwrap_or(1)
        .max(1);
    profile
        .blocks()
        .enumerate()
        .map(|(index, bar)| {
            let scaled = u32::from(bar.watts)
                .saturating_mul(PROFILE_FULL_HEIGHT)
                .checked_div(u32::from(peak))
                .unwrap_or(0);
            let level = height(scaled);
            Cell {
                seconds: bar.seconds,
                start: level,
                end: level,
                ink: if index == profile.current {
                    CellInk::Now
                } else {
                    CellInk::Other
                },
            }
        })
        .collect()
}
