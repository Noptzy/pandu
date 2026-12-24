use chrono::NaiveDate;
use thiserror::Error;

const MAX_DIGITS: usize = 15;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum NumberError {
    #[error("bukan angka bulat")]
    NotWhole,
    #[error("angka negatif")]
    Negative,
}

fn digits(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())
}

#[must_use]
pub fn parse_date(raw: &str) -> Option<NaiveDate> {
    let day_part = raw.trim().split([' ', 'T']).next()?;
    let parts: Vec<&str> = day_part.split(['-', '/']).collect();
    let [first, second, third] = parts.as_slice() else {
        return None;
    };
    if !parts.iter().all(|part| digits(part) && part.len() <= 4) {
        return None;
    }
    let (year, month, day) = match (first.len(), third.len()) {
        (4, 1 | 2) => (first, second, third),
        (1 | 2, 4) => (third, second, first),
        _ => return None,
    };
    NaiveDate::from_ymd_opt(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?)
}

fn grouped(text: &str, separator: char) -> Option<String> {
    let mut groups = text.split(separator);
    let head = groups.next()?;
    if !digits(head) || head.len() > 3 || head.starts_with('0') {
        return None;
    }
    let mut joined = head.to_owned();
    let mut count = 0;
    for group in groups {
        if !digits(group) || group.len() != 3 {
            return None;
        }
        joined.push_str(group);
        count += 1;
    }
    (count > 0).then_some(joined)
}

fn without_zero_fraction(text: &str, mark: char) -> Option<&str> {
    let (whole, fraction) = text.rsplit_once(mark)?;
    let zeros = !fraction.is_empty() && fraction.len() <= 2 && fraction.bytes().all(|b| b == b'0');
    zeros.then_some(whole)
}

fn whole_digits(text: &str) -> Option<String> {
    for (group_mark, fraction_mark) in [('.', ','), (',', '.')] {
        let head = without_zero_fraction(text, fraction_mark).unwrap_or(text);
        if digits(head) {
            return Some(head.to_owned());
        }
        if let Some(joined) = grouped(head, group_mark) {
            return Some(joined);
        }
    }
    None
}

pub fn parse_whole(raw: &str) -> Result<i64, NumberError> {
    let trimmed = raw.trim();
    let unprefixed = trimmed
        .get(..2)
        .filter(|prefix| prefix.eq_ignore_ascii_case("rp"))
        .map_or(trimmed, |_| trimmed[2..].trim_start_matches(['.', ' ']));
    if unprefixed.starts_with('-') {
        return Err(NumberError::Negative);
    }
    whole_digits(unprefixed)
        .filter(|found| found.len() <= MAX_DIGITS)
        .and_then(|found| found.parse().ok())
        .ok_or(NumberError::NotWhole)
}
