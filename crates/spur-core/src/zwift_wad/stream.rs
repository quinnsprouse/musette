use super::WadError;

// why: bit 4 of a long match's first byte adds this to its distance, which takes the window from 16 KiB to 32 KiB.
const FAR: usize = 16_384;

struct Input<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Input<'a> {
    fn done(&self) -> bool {
        self.at >= self.bytes.len()
    }

    fn u8(&mut self) -> Result<u8, WadError> {
        let byte = self
            .bytes
            .get(self.at)
            .copied()
            .ok_or(WadError::BadStream)?;
        self.at = self.at.saturating_add(1);
        Ok(byte)
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], WadError> {
        let end = self.at.checked_add(count).ok_or(WadError::BadStream)?;
        let run = self.bytes.get(self.at..end).ok_or(WadError::BadStream)?;
        self.at = end;
        Ok(run)
    }
}

// why: the two low bits beside every match say what follows it, so most literal runs need no count byte of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then {
    LiteralRun,
    Raw(usize),
    Match,
}

struct Match {
    length: usize,
    distance: usize,
    then: Then,
}

fn then(byte: u8) -> Then {
    match byte & 3 {
        0 => Then::LiteralRun,
        3 => Then::Match,
        raw => Then::Raw(usize::from(raw)),
    }
}

fn bits(byte: u8, shift: u32, mask: u8) -> u8 {
    byte.checked_shr(shift).unwrap_or(0) & mask
}

fn distance(high: u8, low: u8, far: bool) -> usize {
    let near = usize::from(u16::from_be_bytes([high, low]));
    if far { near.saturating_add(FAR) } else { near }
}

fn wide(bytes: [u8; 4]) -> Result<usize, WadError> {
    usize::try_from(u32::from_le_bytes(bytes)).map_err(|_too_wide| WadError::BadStream)
}

// why: one byte counts 3 to 257 literals; a zero byte escapes to a 16, 24 or 32-bit count whose bytes arrive in the order the game reads them.
fn literal_count(input: &mut Input<'_>) -> Result<usize, WadError> {
    let first = input.u8()?;
    if first != 0 {
        return Ok(usize::from(first).saturating_add(2));
    }
    let low = input.u8()?;
    let second = input.u8()?;
    if second != 0 {
        return wide([low, second, 0, 0]);
    }
    let third = input.u8()?;
    if third != 0 {
        return wide([low, input.u8()?, third, 0]);
    }
    let top = input.u8()?;
    wide([low, input.u8()?, input.u8()?, top])
}

// why: five forms, told apart by the first byte: a two-byte short match, a three-byte one with a longer length, and three long forms whose bit 4 reaches the far half of the window.
fn read_match(input: &mut Input<'_>) -> Result<Match, WadError> {
    let first = input.u8()?;
    let second = input.u8()?;
    if first < 0xC0 {
        return Ok(Match {
            length: usize::from(bits(first, 5, 7)).saturating_add(4),
            distance: distance(bits(first, 2, 3), second, false),
            then: then(first),
        });
    }
    let third = input.u8()?;
    if first < 0xE0 {
        return Ok(Match {
            length: usize::from(first & 0x1F).saturating_add(4),
            distance: distance(bits(second, 2, 0x3F), third, false),
            then: then(second),
        });
    }
    let far = first & 0x10 != 0;
    if first & 0x0F != 0 {
        return Ok(Match {
            length: usize::from(first & 0x0F).saturating_add(3),
            distance: distance(bits(second, 2, 0x3F), third, far),
            then: then(second),
        });
    }
    let fourth = input.u8()?;
    if second != 0 {
        return Ok(Match {
            length: usize::from(second).saturating_add(18),
            distance: distance(bits(third, 2, 0x3F), fourth, far),
            then: then(third),
        });
    }
    let fifth = input.u8()?;
    Ok(Match {
        length: usize::from(u16::from_be_bytes([third, fourth])),
        distance: distance(bits(fifth, 2, 0x3F), input.u8()?, far),
        then: then(fifth),
    })
}

fn push(out: &mut Vec<u8>, run: &[u8], size: usize) -> Result<(), WadError> {
    if out.len().saturating_add(run.len()) > size {
        return Err(WadError::BadStream);
    }
    out.extend_from_slice(run);
    Ok(())
}

// why: a match may reach into the bytes it is writing, so an overlapping one is copied a byte at a time.
fn copy(out: &mut Vec<u8>, found: &Match, size: usize) -> Result<(), WadError> {
    if found.length == 0 {
        return Ok(());
    }
    let start = out
        .len()
        .checked_sub(found.distance)
        .filter(|_| found.distance != 0)
        .ok_or(WadError::BadStream)?;
    if out.len().saturating_add(found.length) > size {
        return Err(WadError::BadStream);
    }
    if found.distance >= found.length {
        out.extend_from_within(start..start.saturating_add(found.length));
        return Ok(());
    }
    for offset in 0..found.length {
        let byte = out
            .get(start.saturating_add(offset))
            .copied()
            .ok_or(WadError::BadStream)?;
        out.push(byte);
    }
    Ok(())
}

// why: `size` is what the header promised; nothing is ever written past it, so a damaged or hostile stream cannot grow without bound.
pub(super) fn unpack(stream: &[u8], size: usize) -> Result<Vec<u8>, WadError> {
    let mut input = Input {
        bytes: stream,
        at: 0,
    };
    let mut out = Vec::with_capacity(size);
    let first = literal_count(&mut input)?;
    push(&mut out, input.take(first)?, size)?;
    while !input.done() {
        let found = read_match(&mut input)?;
        copy(&mut out, &found, size)?;
        if input.done() {
            break;
        }
        match found.then {
            Then::Match => {}
            Then::Raw(count) => push(&mut out, input.take(count)?, size)?,
            Then::LiteralRun => {
                let count = literal_count(&mut input)?;
                push(&mut out, input.take(count)?, size)?;
            }
        }
    }
    Ok(out)
}
