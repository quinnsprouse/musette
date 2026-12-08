// why: Zwift writes shares of FTP and seconds as decimal text; reading the digits ourselves keeps every value exact, with no float.
pub const MAX_NUMBER_CHARS: usize = 24;
pub const MAX_WHOLE_NUMBER_CHARS: usize = 9;
const PLACES: [u64; 3] = [100, 10, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Round {
    Nearest,
    Down,
}

fn digits(text: &str) -> Option<impl Iterator<Item = u64> + '_> {
    text.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| text.chars().filter_map(|c| c.to_digit(10)).map(u64::from))
}

// why: "1", ".5", "5." and "0.955" are read; signs, exponents, a second point and anything else are refused.
pub(super) fn thousandths(text: &str, round: Round) -> Option<u64> {
    let text = text.trim();
    if text.len() > MAX_NUMBER_CHARS {
        return None;
    }
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let units = digits(whole)?.try_fold(0_u64, |value, digit| {
        value.checked_mul(10)?.checked_add(digit)
    })?;
    let mut value = units.checked_mul(1_000)?;
    let mut rest = digits(fraction)?;
    for place in PLACES {
        let digit = rest.next().unwrap_or(0);
        value = value.checked_add(digit.checked_mul(place)?)?;
    }
    let carry = match round {
        Round::Nearest => rest.next().is_some_and(|digit| digit >= 5),
        Round::Down => false,
    };
    if carry {
        value = value.checked_add(1)?;
    }
    Some(value)
}

pub(super) fn whole_number(text: &str) -> Option<u32> {
    let text = text.trim();
    let plain = !text.is_empty()
        && text.len() <= MAX_WHOLE_NUMBER_CHARS
        && text.bytes().all(|byte| byte.is_ascii_digit());
    if !plain {
        return None;
    }
    text.parse().ok()
}
