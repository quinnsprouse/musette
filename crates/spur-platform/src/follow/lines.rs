use super::{LINE_BYTES, Line};

#[derive(Default)]
pub(super) struct Pending {
    bytes: Vec<u8>,
    cut: bool,
    // why: a follower that starts at the end of a file ending mid-line would otherwise hand on that line's tail as a whole line.
    skip: bool,
}

impl Pending {
    pub(super) fn clear(&mut self) {
        self.bytes.clear();
        self.cut = false;
        self.skip = false;
    }

    pub(super) fn skip_to_newline(&mut self, skip: bool) {
        self.clear();
        self.skip = skip;
    }

    // why: returns how many bytes it used, which is fewer than given once `lines` holds `limit`.
    pub(super) fn take(
        &mut self,
        bytes: &[u8],
        read_at_ms: u64,
        lines: &mut Vec<Line>,
        limit: usize,
    ) -> usize {
        let mut rest = bytes;
        while let Some(at) = rest.iter().position(|byte| *byte == b'\n') {
            if lines.len() >= limit {
                break;
            }
            let (head, tail) = rest.split_at_checked(at).unwrap_or((rest, &[]));
            self.push(head);
            self.emit(read_at_ms, lines);
            rest = tail.get(1..).unwrap_or_default();
        }
        if lines.len() >= limit && rest.contains(&b'\n') {
            return bytes.len().saturating_sub(rest.len());
        }
        self.push(rest);
        bytes.len()
    }

    pub(super) fn flush(&mut self, read_at_ms: u64, lines: &mut Vec<Line>) {
        if !self.bytes.is_empty() || self.cut {
            self.emit(read_at_ms, lines);
        }
        self.clear();
    }

    fn push(&mut self, bytes: &[u8]) {
        if self.skip {
            return;
        }
        let room = LINE_BYTES.saturating_sub(self.bytes.len());
        let kept = bytes.get(..room).unwrap_or(bytes);
        self.cut |= kept.len() < bytes.len();
        self.bytes.extend_from_slice(kept);
    }

    fn emit(&mut self, read_at_ms: u64, lines: &mut Vec<Line>) {
        if !self.skip {
            let text = String::from_utf8_lossy(&self.bytes);
            lines.push(Line {
                text: text.strip_suffix('\r').unwrap_or(&text).to_owned(),
                read_at_ms,
                cut: self.cut,
            });
        }
        self.clear();
    }
}
