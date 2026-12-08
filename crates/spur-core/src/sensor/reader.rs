use super::DecodeError;

pub(super) struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Result<Reader<'a>, DecodeError> {
        if bytes.is_empty() {
            return Err(DecodeError::Empty);
        }
        Ok(Reader { bytes, at: 0 })
    }

    fn take<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        let short = DecodeError::Short {
            needed: self.at.saturating_add(N),
            len: self.bytes.len(),
        };
        let chunk = self
            .bytes
            .get(self.at..)
            .and_then(<[u8]>::first_chunk::<N>)
            .ok_or(short)?;
        self.at = self.at.saturating_add(N);
        Ok(*chunk)
    }

    pub(super) fn skip(&mut self, count: usize) -> Result<(), DecodeError> {
        let end = self.at.saturating_add(count);
        if end > self.bytes.len() {
            return Err(DecodeError::Short {
                needed: end,
                len: self.bytes.len(),
            });
        }
        self.at = end;
        Ok(())
    }

    pub(super) fn u8(&mut self) -> Result<u8, DecodeError> {
        let [byte] = self.take::<1>()?;
        Ok(byte)
    }

    pub(super) fn u16(&mut self) -> Result<u16, DecodeError> {
        self.take::<2>().map(u16::from_le_bytes)
    }

    pub(super) fn i16(&mut self) -> Result<i16, DecodeError> {
        self.take::<2>().map(i16::from_le_bytes)
    }

    pub(super) fn u32(&mut self) -> Result<u32, DecodeError> {
        self.take::<4>().map(u32::from_le_bytes)
    }
}

pub(super) fn flag(flags: u16, bit: u8) -> bool {
    flags
        .checked_shr(u32::from(bit))
        .is_some_and(|shifted| shifted & 1 == 1)
}
