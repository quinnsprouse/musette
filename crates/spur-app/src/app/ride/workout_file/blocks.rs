use super::ReadError;
use super::values::{MS_PER_SECOND, Reader};
use roxmltree::Node;
use spur_core::workout::{Block, MAX_BLOCKS};

const TEXT_EVENT: &str = "textevent";
const DISTANCE: &str = "Distance";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Steady,
    WarmUp,
    CoolDown,
    Ramp,
    FreeRide,
    MaxEffort,
    Intervals,
}

const SHAPES: [(&str, Shape); 7] = [
    ("SteadyState", Shape::Steady),
    ("Warmup", Shape::WarmUp),
    ("Cooldown", Shape::CoolDown),
    ("Ramp", Shape::Ramp),
    ("FreeRide", Shape::FreeRide),
    ("MaxEffort", Shape::MaxEffort),
    ("IntervalsT", Shape::Intervals),
];

// why: the block's seconds are filled in by `settle`, from the running total.
struct Timed {
    ms: u64,
    block: Block,
}

pub(super) fn is_text_event(node: Node<'_, '_>) -> bool {
    node.tag_name().name().eq_ignore_ascii_case(TEXT_EVENT)
}

pub(super) fn by_distance(node: Node<'_, '_>) -> bool {
    node.attributes()
        .any(|attribute| attribute.name().eq_ignore_ascii_case(DISTANCE))
}

pub(super) fn read<'a, 'input: 'a>(
    elements: impl Iterator<Item = Node<'a, 'input>>,
) -> Result<Vec<Block>, ReadError> {
    let mut timed = Vec::new();
    for (element, node) in elements.enumerate() {
        let reader = Reader { node, element };
        reader.refuse_unsupported()?;
        let name = node.tag_name().name();
        let shape = SHAPES
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|(_, shape)| *shape)
            .ok_or_else(|| ReadError::unknown_block(element, name))?;
        reader.push(shape, &mut timed)?;
    }
    if timed.is_empty() {
        return Err(ReadError::NoBlocks);
    }
    Ok(settle(timed))
}

// why: each block ends on the whole second at or before its exact end in the file. Musette then never trails Zwift, and rounding never adds up across blocks.
fn settle(timed: Vec<Timed>) -> Vec<Block> {
    let mut end_ms = 0_u64;
    let mut end_seconds = 0_u64;
    let mut blocks = Vec::with_capacity(timed.len());
    for entry in timed {
        end_ms = end_ms.saturating_add(entry.ms);
        let whole = end_ms.checked_div(MS_PER_SECOND).unwrap_or(0);
        let seconds = u32::try_from(whole.saturating_sub(end_seconds)).unwrap_or(u32::MAX);
        end_seconds = whole;
        blocks.push(Block {
            seconds,
            ..entry.block
        });
    }
    blocks
}

fn cadenced(block: Block, rpm: Option<u32>) -> Block {
    rpm.map_or(block, |rpm| block.with_cadence(rpm))
}

impl Reader<'_, '_> {
    fn push(&self, shape: Shape, timed: &mut Vec<Timed>) -> Result<(), ReadError> {
        let block = match shape {
            Shape::Intervals => return self.push_intervals(timed),
            Shape::Steady => Block::steady(0, self.steady_power()?),
            Shape::WarmUp => {
                let (from, to) = self.range()?;
                Block::warm_up(0, from, to)
            }
            Shape::CoolDown => {
                let (low, high) = self.range()?;
                Block::cool_down(0, low.max(high), low.min(high))
            }
            Shape::Ramp => {
                let (from, to) = self.range()?;
                Block::ramp(0, from, to)
            }
            // why: core has no all-out kind; a max effort has no target, which is what a free ride shows.
            Shape::FreeRide | Shape::MaxEffort => Block::free_ride(0),
        };
        let ms = self.duration("Duration")?;
        let block = cadenced(block, self.work_cadence()?);
        self.make_room(timed, 1)?;
        timed.push(self.timed(ms, block));
        Ok(())
    }

    fn push_intervals(&self, timed: &mut Vec<Timed>) -> Result<(), ReadError> {
        let count = self.repeat()?;
        let on_ms = self.duration("OnDuration")?;
        let off_ms = self.duration("OffDuration")?;
        let on = self
            .power("OnPower")?
            .ok_or_else(|| self.missing("OnPower"))?;
        let off = self
            .power("OffPower")?
            .ok_or_else(|| self.missing("OffPower"))?;
        let on = cadenced(Block::steady(0, on), self.work_cadence()?);
        let off = cadenced(Block::steady(0, off), self.cadence("CadenceResting")?);
        self.make_room(timed, count.saturating_mul(2))?;
        for index in 1..=count {
            timed.push(self.timed(on_ms, on.in_set(index, count)));
            timed.push(self.timed(off_ms, off));
        }
        Ok(())
    }

    fn make_room(&self, timed: &[Timed], more: u32) -> Result<(), ReadError> {
        let more = usize::try_from(more).unwrap_or(usize::MAX);
        if timed.len().saturating_add(more) > MAX_BLOCKS {
            return Err(ReadError::TooManyBlocks);
        }
        Ok(())
    }

    fn timed(&self, ms: u64, block: Block) -> Timed {
        Timed { ms, block }
    }
}
