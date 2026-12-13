mod block;
mod profile;
mod trainerroad;

pub use block::{
    Block, BlockKind, LONG_BLOCK_SECONDS, MAX_BLOCK_SECONDS, MAX_TARGET_PERMILLE, SetPlace, Target,
};
pub use profile::{PROFILE_FULL_HEIGHT, ProfileBar};
pub use trainerroad::trainerroad_workout;

use std::sync::Arc;

pub const MAX_BLOCKS: usize = 400;
pub const MAX_WORKOUT_NAME_CHARS: usize = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkoutError {
    NoBlocks,
    TooManyBlocks,
    NameTooLong,
    EmptyBlock(usize),
    BlockTooLong(usize),
    TargetTooHigh(usize),
    BadSetPlace(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workout {
    name: Arc<str>,
    blocks: Vec<Block>,
    total_ms: u64,
    profile: Vec<ProfileBar>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Located<'a> {
    pub index: usize,
    pub start_ms: u64,
    pub block: &'a Block,
}

fn check(index: usize, block: &Block) -> Result<(), WorkoutError> {
    if block.seconds == 0 {
        return Err(WorkoutError::EmptyBlock(index));
    }
    if block.seconds > MAX_BLOCK_SECONDS {
        return Err(WorkoutError::BlockTooLong(index));
    }
    if block
        .target
        .is_some_and(|target| target.start_permille.max(target.end_permille) > MAX_TARGET_PERMILLE)
    {
        return Err(WorkoutError::TargetTooHigh(index));
    }
    if block
        .set
        .is_some_and(|set| set.index == 0 || set.index > set.count)
    {
        return Err(WorkoutError::BadSetPlace(index));
    }
    Ok(())
}

impl Workout {
    pub fn new(name: &str, blocks: Vec<Block>) -> Result<Workout, WorkoutError> {
        if name.chars().count() > MAX_WORKOUT_NAME_CHARS {
            return Err(WorkoutError::NameTooLong);
        }
        if blocks.is_empty() {
            return Err(WorkoutError::NoBlocks);
        }
        if blocks.len() > MAX_BLOCKS {
            return Err(WorkoutError::TooManyBlocks);
        }
        for (index, block) in blocks.iter().enumerate() {
            check(index, block)?;
        }
        let total_ms = blocks
            .iter()
            .fold(0_u64, |total, block| total.saturating_add(block.ms()));
        let profile = profile::profile(&blocks);
        Ok(Workout {
            name: Arc::from(name),
            blocks,
            total_ms,
            profile,
        })
    }

    pub fn name(&self) -> &Arc<str> {
        &self.name
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub fn whole_watts(&self) -> bool {
        self.blocks
            .first()
            .and_then(|block| block.target)
            .is_some_and(|target| target.whole_watts)
    }

    pub fn block(&self, index: usize) -> Option<&Block> {
        self.blocks.get(index)
    }

    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    pub fn total_ms(&self) -> u64 {
        self.total_ms
    }

    pub fn profile(&self) -> &[ProfileBar] {
        &self.profile
    }

    pub fn start_ms(&self, index: usize) -> Option<u64> {
        (index <= self.blocks.len()).then(|| {
            self.blocks
                .iter()
                .take(index)
                .fold(0_u64, |total, block| total.saturating_add(block.ms()))
        })
    }

    // why: None once the clock has passed the last block's end.
    pub fn locate(&self, elapsed_ms: u64) -> Option<Located<'_>> {
        let mut start_ms = 0_u64;
        for (index, block) in self.blocks.iter().enumerate() {
            let end = start_ms.saturating_add(block.ms());
            if elapsed_ms < end {
                return Some(Located {
                    index,
                    start_ms,
                    block,
                });
            }
            start_ms = end;
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumbersOnlyReason {
    DistanceBlock,
    RouteBased,
    // why: Zwift named a workout that none of the workouts Musette can read is called.
    NotFound,
    // why: one of Zwift's own workouts with a block Musette does not read yet.
    Unsupported,
}

// why: the decoder refuses distance and route workouts by name, and a workout Zwift names may not be found; core only carries why, so the ride can show numbers with a reason.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Plan {
    #[default]
    None,
    Timed(Arc<Workout>),
    NumbersOnly {
        name: Arc<str>,
        reason: NumbersOnlyReason,
    },
}

impl Plan {
    pub fn workout(&self) -> Option<&Arc<Workout>> {
        match self {
            Plan::Timed(workout) => Some(workout),
            Plan::None | Plan::NumbersOnly { .. } => None,
        }
    }
}
