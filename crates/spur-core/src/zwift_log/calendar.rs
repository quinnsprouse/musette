const DAYS_IN_MONTH: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const DAYS_PER_ERA: i64 = 146_097;
const YEARS_PER_ERA: i64 = 400;
// why: days from 0000-03-01, where the formula's year starts, to 1970-01-01.
const EPOCH_SHIFT: i64 = 719_468;
const FIRST_YEAR: u16 = 1;
const LAST_YEAR: u16 = 9999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CivilDate {
    year: u16,
    month: u8,
    day: u8,
}

impl CivilDate {
    pub fn new(year: u16, month: u8, day: u8) -> Option<CivilDate> {
        let days = days_in_month(year, month)?;
        let valid = (FIRST_YEAR..=LAST_YEAR).contains(&year) && (1..=days).contains(&day);
        valid.then_some(CivilDate { year, month, day })
    }

    pub fn year(self) -> u16 {
        self.year
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    // why: the days-from-civil method counts years from March, so the leap day falls at the end of a year and needs no special case.
    pub fn days_since_epoch(self) -> Option<i64> {
        let march_based = u8::from(self.month <= 2);
        let year = i64::from(self.year).checked_sub(i64::from(march_based))?;
        let era = year.div_euclid(YEARS_PER_ERA);
        let year_of_era = year.rem_euclid(YEARS_PER_ERA);
        let month = i64::from(self.month);
        let shifted_month = if month > 2 {
            month.checked_sub(3)?
        } else {
            month.checked_add(9)?
        };
        let day_of_year = days_before_month(shifted_month)?
            .checked_add(i64::from(self.day))?
            .checked_sub(1)?;
        let day_of_era = days_before_year(year_of_era)?.checked_add(day_of_year)?;
        era.checked_mul(DAYS_PER_ERA)?
            .checked_add(day_of_era)?
            .checked_sub(EPOCH_SHIFT)
    }

    pub fn from_days_since_epoch(days: i64) -> Option<CivilDate> {
        let shifted = days.checked_add(EPOCH_SHIFT)?;
        let era = shifted.div_euclid(DAYS_PER_ERA);
        let day_of_era = shifted.rem_euclid(DAYS_PER_ERA);
        let year_of_era = year_of_era(day_of_era)?;
        let day_of_year = day_of_era.checked_sub(days_before_year(year_of_era)?)?;
        let (month, day) = month_and_day(day_of_year)?;
        let year = era
            .checked_mul(YEARS_PER_ERA)?
            .checked_add(year_of_era)?
            .checked_add(i64::from(month <= 2))?;
        CivilDate::new(
            u16::try_from(year).ok()?,
            u8::try_from(month).ok()?,
            u8::try_from(day).ok()?,
        )
    }
}

fn days_before_year(year_of_era: i64) -> Option<i64> {
    year_of_era
        .checked_mul(365)?
        .checked_add(year_of_era / 4)?
        .checked_sub(year_of_era / 100)
}

fn year_of_era(day_of_era: i64) -> Option<i64> {
    let adjusted = day_of_era
        .checked_sub(day_of_era / 1460)?
        .checked_add(day_of_era / 36_524)?
        .checked_sub(day_of_era / 146_096)?;
    Some(adjusted / 365)
}

fn days_before_month(shifted_month: i64) -> Option<i64> {
    Some(shifted_month.checked_mul(153)?.checked_add(2)? / 5)
}

fn month_and_day(day_of_year: i64) -> Option<(i64, i64)> {
    let shifted_month = day_of_year.checked_mul(5)?.checked_add(2)? / 153;
    let day = day_of_year
        .checked_sub(days_before_month(shifted_month)?)?
        .checked_add(1)?;
    let month = if shifted_month < 10 {
        shifted_month.checked_add(3)?
    } else {
        shifted_month.checked_sub(9)?
    };
    Some((month, day))
}

fn days_in_month(year: u16, month: u8) -> Option<u8> {
    let days = *DAYS_IN_MONTH.get(usize::from(month).checked_sub(1)?)?;
    Some(if month == 2 && is_leap(year) {
        days.checked_add(1)?
    } else {
        days
    })
}

fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}
