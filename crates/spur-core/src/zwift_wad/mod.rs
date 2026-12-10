mod stream;

// why: Zwift packs its built-in workouts into one archive, `assets/Workouts/workouts.wad` in its Application Support folder. This reads version 11 of that format, worked out from the archive on a Mac with Zwift 1.126: a 256-byte header, then one compressed stream that unpacks to a table of 1,024 hash buckets followed by the entries.
pub const HEADER_BYTES: usize = 0x100;
pub const VERSION: u32 = 11;
const MAGIC: [u8; 4] = *b"ZWF!";
const FIELDS_AT: usize = 0xF0;

// why: the real archive unpacks to 18 MB and holds about 2,500 entries; these leave room to grow and stop a damaged file early.
pub const MAX_UNPACKED_BYTES: usize = 128 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 50_000;

const TABLE_BYTES: usize = 1_024 * 8;
const ENTRY_HEADER_BYTES: usize = 0xC0;
const NAME_AT: usize = 0x04;
pub const MAX_NAME_BYTES: usize = 96;
const SIZE_AT: usize = 0x68;
const NEXT_AT: usize = 0x78;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WadError {
    NotAnArchive,
    UnknownVersion(u32),
    Truncated,
    TooBig,
    BadStream,
    WrongSize,
    WrongChecksum,
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    bytes
        .get(at..)
        .and_then(<[u8]>::first_chunk::<4>)
        .map(|chunk| u32::from_le_bytes(*chunk))
}

fn size_at(bytes: &[u8], at: usize) -> Option<usize> {
    u32_at(bytes, at).and_then(|value| usize::try_from(value).ok())
}

// why: the header's checksum is CRC-32 with the usual reflected polynomial but a register that starts at zero, so the standard routine's answer does not match it.
pub fn checksum(bytes: &[u8]) -> u32 {
    let mut register = 0_u32;
    for byte in bytes {
        register ^= u32::from(*byte);
        for _bit in 0..8 {
            let low = register & 1;
            register = register.checked_shr(1).unwrap_or(0);
            if low == 1 {
                register ^= 0xEDB8_8320;
            }
        }
    }
    !register
}

// why: the unpacked body, checked against the size and checksum the header carries. Offsets inside the archive count from the start of the file, header included; `entries` takes that into account.
pub fn unpack(file: &[u8]) -> Result<Vec<u8>, WadError> {
    if file.first_chunk::<4>() != Some(&MAGIC) {
        return Err(WadError::NotAnArchive);
    }
    let field = |index: usize| {
        u32_at(file, FIELDS_AT.saturating_add(index.saturating_mul(4))).ok_or(WadError::Truncated)
    };
    let (expected, version) = (field(0)?, field(1)?);
    if version != VERSION {
        return Err(WadError::UnknownVersion(version));
    }
    let unpacked = usize::try_from(field(2)?).map_err(|_too_wide| WadError::TooBig)?;
    let packed = usize::try_from(field(3)?).map_err(|_too_wide| WadError::TooBig)?;
    if unpacked > MAX_UNPACKED_BYTES {
        return Err(WadError::TooBig);
    }
    let stream = file
        .get(HEADER_BYTES..HEADER_BYTES.saturating_add(packed))
        .ok_or(WadError::Truncated)?;
    let body = stream::unpack(stream, unpacked)?;
    if body.len() != unpacked {
        return Err(WadError::WrongSize);
    }
    if checksum(&body) != expected {
        return Err(WadError::WrongChecksum);
    }
    Ok(body)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    // why: the path inside the archive with `/` between folders, cut at 96 bytes; one real name loses its last letter that way.
    pub name: &'a str,
    pub data: &'a [u8],
}

pub struct Entries<'a> {
    body: &'a [u8],
    at: Option<usize>,
    left: usize,
}

// why: every entry of an unpacked body, in file order. It stops at the first entry that does not fit, so a damaged body yields what came before it.
pub fn entries(body: &[u8]) -> Entries<'_> {
    Entries {
        body,
        at: Some(TABLE_BYTES),
        left: MAX_ENTRIES,
    }
}

impl<'a> Entries<'a> {
    fn read(&self, at: usize) -> Option<(Entry<'a>, Option<usize>)> {
        let header = self.body.get(at..at.checked_add(ENTRY_HEADER_BYTES)?)?;
        let field = header.get(NAME_AT..NAME_AT.saturating_add(MAX_NAME_BYTES))?;
        let named = field.split(|byte| *byte == 0).next().unwrap_or_default();
        let size = size_at(header, SIZE_AT)?;
        let start = at.checked_add(ENTRY_HEADER_BYTES)?;
        let data = self.body.get(start..start.checked_add(size)?)?;
        // why: the link counts from the start of the file and must go forward, so a loop in a damaged file ends the walk.
        let next = size_at(header, NEXT_AT)
            .and_then(|link| link.checked_sub(HEADER_BYTES))
            .filter(|next| *next > at);
        let entry = Entry {
            name: std::str::from_utf8(named).unwrap_or_default(),
            data,
        };
        Some((entry, next))
    }
}

impl<'a> Iterator for Entries<'a> {
    type Item = Entry<'a>;

    fn next(&mut self) -> Option<Entry<'a>> {
        self.left = self.left.checked_sub(1)?;
        let (entry, next) = self.read(self.at?)?;
        self.at = next;
        Some(entry)
    }
}
