use super::Block;
use crate::zone::Effort;

pub const PROFILE_FULL_HEIGHT: u32 = 1_000;

// why: one bar per block for the little chart; heights are thousandths of the workout's highest target, so the chart scales itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProfileBar {
    pub seconds: u32,
    pub start_height: u32,
    pub end_height: u32,
    pub effort: Option<Effort>,
}

fn height(permille: u32, peak: u32) -> u32 {
    let scaled = u64::from(permille).saturating_mul(u64::from(PROFILE_FULL_HEIGHT));
    let height = scaled.checked_div(u64::from(peak)).unwrap_or(0);
    u32::try_from(height).unwrap_or(PROFILE_FULL_HEIGHT)
}

pub(super) fn profile(blocks: &[Block]) -> Vec<ProfileBar> {
    let peak = blocks
        .iter()
        .filter_map(|block| block.target_permille_at(0).zip(block.end_target()))
        .map(|(start, end)| start.max(end))
        .max()
        .unwrap_or(0);
    blocks
        .iter()
        .map(|block| ProfileBar {
            seconds: block.seconds,
            start_height: block.target_permille_at(0).map_or(0, |p| height(p, peak)),
            end_height: block.end_target().map_or(0, |p| height(p, peak)),
            effort: block.peak_effort(),
        })
        .collect()
}

impl Block {
    fn end_target(&self) -> Option<u32> {
        self.target_permille_at(self.ms().saturating_sub(1))
    }
}
