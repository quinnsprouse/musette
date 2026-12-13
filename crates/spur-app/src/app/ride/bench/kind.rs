use crate::app::ride::face::{Face, Lead, Mark, Number, Tone};
use crate::app::ride::motion::Shape;
use crate::app::ride::pill::{Caption, Reading, Sheet, Trend};
use spur_core::clock_text::MISSING;

// why: how a number reads, without its digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Fresh,
    Held,
    Missing,
}

impl Presence {
    fn of(number: &Number) -> Presence {
        if number.text == MISSING {
            return Presence::Missing;
        }
        match number.tone {
            Tone::Held => Presence::Held,
            Tone::Fresh => Presence::Fresh,
        }
    }
}

// why: what leads the glass, without the countdown's digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    Clock,
    Words(&'static str),
    Nothing,
}

impl Said {
    fn of(lead: &Lead) -> Said {
        match lead {
            Lead::Clock(_) => Said::Clock,
            Lead::Words(words) => Said::Words(words),
            Lead::None => Said::Nothing,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarKind {
    pub lead: Said,
    pub caption: Caption,
    pub readings: [(Presence, Option<Trend>); 3],
    pub finish: bool,
    pub block: Option<usize>,
}

fn reading(reading: &Reading) -> (Presence, Option<Trend>) {
    (Presence::of(&reading.number), reading.trend)
}

impl BarKind {
    fn of(sheet: &Sheet) -> BarKind {
        BarKind {
            lead: Said::of(&sheet.lead),
            caption: sheet.caption.clone(),
            readings: [
                reading(&sheet.power),
                reading(&sheet.heart),
                reading(&sheet.cadence),
            ],
            finish: sheet.finish,
            block: sheet.block,
        }
    }
}

// why: what the overlay shows in kind: the face with its running values taken out, so a digit that changes is no change and a number that drops out is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    pub shape: Shape,
    pub mark: Mark,
    pub lead: Said,
    pub inverted: bool,
    pub estimated: bool,
    pub numbers: Option<[Presence; 2]>,
    pub nudge: bool,
    pub note: Option<String>,
    pub bar: Option<BarKind>,
}

impl Kind {
    pub fn of(face: &Face) -> Kind {
        Kind {
            shape: Shape::of(face),
            mark: face.mark,
            lead: Said::of(&face.lead),
            inverted: face.inverted,
            estimated: face.estimated,
            numbers: face
                .numbers
                .as_ref()
                .map(|(power, heart)| [Presence::of(power), Presence::of(heart)]),
            nudge: face.nudge.is_some(),
            note: face.note.clone(),
            bar: face.bar.as_ref().map(BarKind::of),
        }
    }
}
