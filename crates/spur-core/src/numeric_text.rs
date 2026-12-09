// why: which glyphs of a changing number move. A number is one glyph per character; when it changes, the glyphs it shares at its start and at its end stay, and everything between them leaves and is replaced, so "12:09" turning "11:59" rolls three digits and the colon. This is how the system's own number transition picks its glyphs.

// why: a glyph's place among those that changed with it, counted from the left, so they can go one after another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn {
    pub rank: u16,
    pub of: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    pub c: char,
    // why: a name that stays with the glyph from the change that brought it to the change that takes it away, so the view moves one object, not two.
    pub id: u32,
    // why: how it arrived; None for a glyph that was simply there. It keeps this for as long as it is drawn, so its arrival is never played twice.
    pub came: Option<Turn>,
    // why: how it left; None while it is the glyph shown.
    pub went: Option<Turn>,
}

// why: one place of the number, counted from its end so the units stay put when a number gains or loses a digit: the glyph there now and the one that just left it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub now: Option<Glyph>,
    pub was: Option<Glyph>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rolling {
    now: Vec<Glyph>,
    // why: what the last change took away, each with its place from the end of the text it stood in.
    gone: Vec<(usize, Glyph)>,
    next: u32,
}

fn count(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

fn shared_start(a: &[char], b: &[char]) -> usize {
    a.iter().zip(b).take_while(|(a, b)| a == b).count()
}

impl Rolling {
    pub fn of(text: &str) -> Rolling {
        let mut rolling = Rolling::default();
        rolling.put(text);
        rolling
    }

    // why: the number is shown somewhere new (the bar opening, the pill coming back), or is a new number altogether: every glyph is simply there, nothing arrived and nothing left, under names no glyph before it had.
    pub fn put(&mut self, text: &str) {
        self.gone.clear();
        self.now = Vec::new();
        for c in text.chars() {
            let glyph = self.mint(c, None);
            self.now.push(glyph);
        }
    }

    fn mint(&mut self, c: char, came: Option<Turn>) -> Glyph {
        let id = self.next;
        self.next = self.next.wrapping_add(1);
        Glyph {
            c,
            id,
            came,
            went: None,
        }
    }

    pub fn text(&self) -> String {
        self.now.iter().map(|glyph| glyph.c).collect()
    }

    // why: the number now reads `text`. True when it changed.
    pub fn turn(&mut self, text: &str) -> bool {
        let old: Vec<char> = self.now.iter().map(|glyph| glyph.c).collect();
        let new: Vec<char> = text.chars().collect();
        if old == new {
            return false;
        }
        let start = shared_start(&old, &new);
        let rest = old.len().min(new.len()).saturating_sub(start);
        let end = old
            .iter()
            .rev()
            .zip(new.iter().rev())
            .take(rest)
            .take_while(|(a, b)| a == b)
            .count();
        let moved = old.len() != new.len();
        let leaving = old.len().saturating_sub(start).saturating_sub(end);
        let arriving = new.len().saturating_sub(start).saturating_sub(end);
        let was = std::mem::take(&mut self.now);
        let mut gone = Vec::with_capacity(leaving);
        let mut tail = Vec::with_capacity(end);
        for (at, glyph) in was.into_iter().enumerate() {
            let from_end = old.len().saturating_sub(1).saturating_sub(at);
            if at < start {
                // why: a kept glyph that changes place is simply there in its new one.
                let came = glyph.came.filter(|_| !moved);
                self.now.push(Glyph { came, ..glyph });
            } else if from_end < end {
                tail.push(glyph);
            } else {
                let rank = count(at.saturating_sub(start));
                let went = Some(Turn {
                    rank,
                    of: count(leaving),
                });
                gone.push((from_end, Glyph { went, ..glyph }));
            }
        }
        for (rank, c) in new.iter().skip(start).take(arriving).enumerate() {
            let came = Some(Turn {
                rank: count(rank),
                of: count(arriving),
            });
            let glyph = self.mint(*c, came);
            self.now.push(glyph);
        }
        self.now.append(&mut tail);
        self.gone = gone;
        true
    }

    // why: the places to draw, from left to right; a place past the start of a number that got shorter holds only what left it.
    pub fn cells(&self) -> Vec<Cell> {
        let reach = self
            .gone
            .iter()
            .map(|(from_end, _)| from_end.saturating_add(1));
        let places = reach.fold(self.now.len(), usize::max);
        let mut cells = vec![Cell::default(); places];
        let from_left = |from_end: usize| places.saturating_sub(1).saturating_sub(from_end);
        for (at, glyph) in self.now.iter().rev().enumerate() {
            if let Some(cell) = cells.get_mut(from_left(at)) {
                cell.now = Some(*glyph);
            }
        }
        for (from_end, glyph) in &self.gone {
            if let Some(cell) = cells.get_mut(from_left(*from_end)) {
                cell.was = Some(*glyph);
            }
        }
        cells
    }
}
