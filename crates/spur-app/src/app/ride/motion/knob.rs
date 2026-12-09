use super::Tuning;
use crate::tokens;
use rune::Spring;

spur_core::listed! {
    // why: the values the bench's steppers move, in the order the page lists them.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Knob {
        OpenDuration,
        OpenBounce,
        CloseDuration,
        CloseBounce,
        WithinDuration,
        WithinBounce,
        Fade,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Down,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Duration,
    Bounce,
    Fade,
}

impl Unit {
    fn range(self) -> (f32, f32, f32) {
        match self {
            Unit::Duration => (
                tokens::DURATION_STEP,
                tokens::DURATION_LEAST,
                tokens::DURATION_MOST,
            ),
            Unit::Bounce => (
                tokens::BOUNCE_STEP,
                tokens::BOUNCE_LEAST,
                tokens::BOUNCE_MOST,
            ),
            Unit::Fade => (tokens::FADE_STEP, tokens::FADE_LEAST, tokens::FADE_MOST),
        }
    }
}

impl Knob {
    fn unit(self) -> Unit {
        match self {
            Knob::OpenDuration | Knob::CloseDuration | Knob::WithinDuration => Unit::Duration,
            Knob::OpenBounce | Knob::CloseBounce | Knob::WithinBounce => Unit::Bounce,
            Knob::Fade => Unit::Fade,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Knob::OpenDuration => "Open, duration",
            Knob::OpenBounce => "Open, bounce",
            Knob::CloseDuration => "Close, duration",
            Knob::CloseBounce => "Close, bounce",
            Knob::WithinDuration => "In place, duration",
            Knob::WithinBounce => "In place, bounce",
            Knob::Fade => "Content fade",
        }
    }

    // why: the value as the page shows it: seconds and bounce to two places.
    pub fn shown(self, value: f32) -> String {
        match self.unit() {
            Unit::Duration | Unit::Fade => format!("{value:.2} s"),
            Unit::Bounce => format!("{value:.2}"),
        }
    }
}

// why: a stepped value lands on whole thousandths, so steps never pile up float dust, and inside its bounds.
fn stepped(value: f32, unit: Unit, turn: Turn) -> f32 {
    let (step, least, most) = unit.range();
    let moved = match turn {
        Turn::Down => value - step,
        Turn::Up => value + step,
    };
    ((moved * tokens::TUNING_GRAIN).round() / tokens::TUNING_GRAIN).clamp(least, most)
}

fn spring(duration: f32, bounce: f32) -> Spring {
    let (_, least, most) = Unit::Duration.range();
    let (_, floor, ceiling) = Unit::Bounce.range();
    Spring::new(duration.clamp(least, most), bounce.clamp(floor, ceiling))
}

impl Tuning {
    pub fn value(&self, knob: Knob) -> f32 {
        match knob {
            Knob::OpenDuration => self.open.duration,
            Knob::OpenBounce => self.open.bounce,
            Knob::CloseDuration => self.close.duration,
            Knob::CloseBounce => self.close.bounce,
            Knob::WithinDuration => self.within.duration,
            Knob::WithinBounce => self.within.bounce,
            Knob::Fade => self.fade,
        }
    }

    pub fn turned(self, knob: Knob, turn: Turn) -> Tuning {
        let to = stepped(self.value(knob), knob.unit(), turn);
        let with_duration = |s: Spring| spring(to, s.bounce);
        let with_bounce = |s: Spring| spring(s.duration, to);
        let mut tuned = self;
        match knob {
            Knob::OpenDuration => tuned.open = with_duration(self.open),
            Knob::OpenBounce => tuned.open = with_bounce(self.open),
            Knob::CloseDuration => tuned.close = with_duration(self.close),
            Knob::CloseBounce => tuned.close = with_bounce(self.close),
            Knob::WithinDuration => tuned.within = with_duration(self.within),
            Knob::WithinBounce => tuned.within = with_bounce(self.within),
            Knob::Fade => tuned.fade = to,
        }
        tuned
    }
}
