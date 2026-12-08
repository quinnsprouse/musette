use crate::app::ride::workout_file::{Field, MIN_BLOCK_MS, ReadError};
use spur_core::workout::{MAX_BLOCKS, WorkoutError};

fn field(field: Field) -> &'static str {
    match field {
        Field::Name => "name",
        Field::Author => "author",
        Field::Description => "description",
        Field::Id => "identifier",
        Field::FtpOverride => "FTP",
    }
}

// why: the file counts blocks from 0; a person counts from 1.
fn nth(block: usize) -> usize {
    block.saturating_add(1)
}

fn rejected(error: WorkoutError) -> String {
    match error {
        WorkoutError::NoBlocks => "It has no blocks.".into(),
        WorkoutError::TooManyBlocks => format!("It has more than {MAX_BLOCKS} blocks."),
        WorkoutError::NameTooLong => "Its name is too long.".into(),
        WorkoutError::EmptyBlock(block) => format!("Block {} lasts no time.", nth(block)),
        WorkoutError::BlockTooLong(block) => format!("Block {} is too long.", nth(block)),
        WorkoutError::TargetTooHigh(block) => {
            format!(
                "Block {} asks for more power than a person can make.",
                nth(block)
            )
        }
        WorkoutError::BadSetPlace(block) => {
            format!("Block {} is out of place in its set.", nth(block))
        }
    }
}

// why: what a person reads when a file can't be followed; the raw error goes nowhere near the screen.
pub fn problem(error: &ReadError) -> String {
    match error {
        ReadError::TooBig => "The file is too big to be a workout.".into(),
        ReadError::Empty => "The file is empty.".into(),
        ReadError::NotXml | ReadError::NotAWorkout => "This isn't a Zwift workout file.".into(),
        ReadError::NotCycling => "It's a running workout.".into(),
        ReadError::UnknownDurationType => {
            "It times its blocks in a way Musette doesn't know.".into()
        }
        ReadError::NoBlocks => "It has no blocks.".into(),
        ReadError::TooManyBlocks => format!("It has more than {MAX_BLOCKS} blocks."),
        ReadError::FieldTooLong(kind) => format!("Its {} is too long.", field(*kind)),
        ReadError::UnknownBlock { block, element } => {
            format!(
                "Block {} is a kind Musette doesn't know: {element}.",
                nth(*block)
            )
        }
        ReadError::Missing { block, attribute } => {
            format!("Block {} has no {attribute}.", nth(*block))
        }
        ReadError::BadNumber { block, attribute } => {
            format!("Block {}'s {attribute} isn't a number.", nth(*block))
        }
        ReadError::Unsupported { block, attribute } => {
            format!(
                "Block {} uses {attribute}, which Musette can't follow.",
                nth(*block)
            )
        }
        ReadError::PowerOutOfRange { block } => {
            format!("Block {} asks for a power out of range.", nth(*block))
        }
        ReadError::CadenceOutOfRange { block } => {
            format!("Block {} asks for a cadence out of range.", nth(*block))
        }
        ReadError::UnclearTarget { block } => {
            format!("Block {} has no clear power target.", nth(*block))
        }
        ReadError::TooManyRepeats { block } => {
            format!("Block {} repeats too many times.", nth(*block))
        }
        ReadError::TooShort { block } => format!(
            "Block {} is shorter than {} seconds.",
            nth(*block),
            MIN_BLOCK_MS / 1_000
        ),
        ReadError::TooLong { block } => format!("Block {} is too long.", nth(*block)),
        ReadError::Rejected(error) => rejected(*error),
    }
}

pub const UNOPENED: &str = "Musette couldn't open the file.";
pub const NOT_TEXT: &str = "This isn't a Zwift workout file.";
