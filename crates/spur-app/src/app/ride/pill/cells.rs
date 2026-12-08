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
