use super::ReadError;
use super::number::{self, Round};
use roxmltree::Node;
use spur_core::workout::{MAX_BLOCK_SECONDS, MAX_TARGET_PERMILLE};

pub const MAX_REPEATS: u32 = 100;
pub const MAX_CADENCE_RPM: u32 = 200;
pub const MIN_BLOCK_MS: u64 = 1_000;
pub(super) const MS_PER_SECOND: u64 = 1_000;

// why: each may change the block's timing or target, so a block carrying one is refused rather than guessed. All but `units` appear in the workouts packed with Zwift 1.126. `pace` is not here: it names a running pace, sits on thousands of cycling blocks in those files, and changes nothing about them.
const UNSUPPORTED: [&str; 9] = [
    "OverUnder",
    "Zone",
    "PowerOnZone",
    "PowerOffZone",
    "PowerOnLow",
    "PowerOnHigh",
    "PowerOffLow",
    "PowerOffHigh",
    "units",
];

pub(super) struct Reader<'a, 'input> {
    pub(super) node: Node<'a, 'input>,
    pub(super) element: usize,
}

impl Reader<'_, '_> {
    pub(super) fn attribute(&self, name: &str) -> Option<&str> {
        self.node
            .attributes()
            .find(|attribute| attribute.name().eq_ignore_ascii_case(name))
            .map(|attribute| attribute.value())
    }

    pub(super) fn refuse_unsupported(&self) -> Result<(), ReadError> {
        match UNSUPPORTED
            .into_iter()
            .find(|name| self.attribute(name).is_some())
        {
            Some(attribute) => Err(ReadError::Unsupported {
                block: self.element,
                attribute,
            }),
            None => Ok(()),
        }
    }

    pub(super) fn number(
        &self,
        name: &'static str,
        round: Round,
    ) -> Result<Option<u64>, ReadError> {
        self.attribute(name)
            .map(|text| {
                number::thousandths(text, round).ok_or(ReadError::BadNumber {
                    block: self.element,
                    attribute: name,
                })
            })
            .transpose()
    }

    pub(super) fn missing(&self, attribute: &'static str) -> ReadError {
        ReadError::Missing {
            block: self.element,
            attribute,
        }
    }

    pub(super) fn duration(&self, name: &'static str) -> Result<u64, ReadError> {
        let ms = self
            .number(name, Round::Down)?
            .ok_or_else(|| self.missing(name))?;
        if ms < MIN_BLOCK_MS {
            return Err(ReadError::TooShort {
                block: self.element,
            });
        }
        if ms > u64::from(MAX_BLOCK_SECONDS).saturating_mul(MS_PER_SECOND) {
            return Err(ReadError::TooLong {
                block: self.element,
            });
        }
        Ok(ms)
    }

    pub(super) fn power(&self, name: &'static str) -> Result<Option<u32>, ReadError> {
        let out_of_range = ReadError::PowerOutOfRange {
            block: self.element,
        };
        self.number(name, Round::Nearest)?
            .map(|permille| {
                u32::try_from(permille)
                    .ok()
                    .filter(|permille| *permille <= MAX_TARGET_PERMILLE)
                    .ok_or(out_of_range)
            })
            .transpose()
    }

    // why: a steady block with a low and a high power has no single target; it is read only when the two agree.
    pub(super) fn steady_power(&self) -> Result<u32, ReadError> {
        if let Some(power) = self.power("Power")? {
            return Ok(power);
        }
        match (self.power("PowerLow")?, self.power("PowerHigh")?) {
            (Some(low), Some(high)) if low == high => Ok(low),
            (Some(_), Some(_)) => Err(ReadError::UnclearTarget {
                block: self.element,
            }),
            (None, _) | (_, None) => Err(self.missing("Power")),
        }
    }

    // why: warm-ups in Zwift's own files carry one Power, so a ramp-shaped block may be flat.
    pub(super) fn range(&self) -> Result<(u32, u32), ReadError> {
        match (self.power("PowerLow")?, self.power("PowerHigh")?) {
            (Some(low), Some(high)) => Ok((low, high)),
            (low, high) => match self.power("Power")? {
                Some(power) => Ok((power, power)),
                None if low.is_none() => Err(self.missing("PowerLow")),
                None if high.is_none() => Err(self.missing("PowerHigh")),
                None => Err(self.missing("Power")),
            },
        }
    }

    pub(super) fn cadence(&self, name: &'static str) -> Result<Option<u32>, ReadError> {
        let Some(thousandths) = self.number(name, Round::Nearest)? else {
            return Ok(None);
        };
        let rpm = thousandths
            .saturating_add(MS_PER_SECOND.checked_div(2).unwrap_or(0))
            .checked_div(MS_PER_SECOND)
            .unwrap_or(0);
        match u32::try_from(rpm) {
            Ok(0) => Ok(None),
            Ok(rpm) if rpm <= MAX_CADENCE_RPM => Ok(Some(rpm)),
            Ok(_) | Err(_) => Err(ReadError::CadenceOutOfRange {
                block: self.element,
            }),
        }
    }

    // why: core holds one cadence, so a range becomes its middle, rounded down.
    pub(super) fn work_cadence(&self) -> Result<Option<u32>, ReadError> {
        if let Some(rpm) = self.cadence("Cadence")? {
            return Ok(Some(rpm));
        }
        Ok(
            match (self.cadence("CadenceLow")?, self.cadence("CadenceHigh")?) {
                (Some(low), Some(high)) => low.checked_add(high).and_then(|sum| sum.checked_div(2)),
                (low, high) => low.or(high),
            },
        )
    }

    pub(super) fn repeat(&self) -> Result<u32, ReadError> {
        let text = self
            .attribute("Repeat")
            .ok_or_else(|| self.missing("Repeat"))?;
        let count = number::whole_number(text).ok_or(ReadError::BadNumber {
            block: self.element,
            attribute: "Repeat",
        })?;
        if count == 0 || count > MAX_REPEATS {
            return Err(ReadError::TooManyRepeats {
                block: self.element,
            });
        }
        Ok(count)
    }
}
