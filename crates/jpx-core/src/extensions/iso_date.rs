//! ISO input shared by the datetime functions and is_iso_date.

use std::sync::LazyLock;

#[cfg(feature = "ext-time")]
use jiff::Timestamp;
use jiff::civil::{Date, DateTime, Time};
use jiff::tz::Offset;
use regex::Regex;

pub(super) enum CivilError {
    Invalid,
    OutOfRange,
}

pub(super) fn civil(input: &str) -> Result<DateTime, CivilError> {
    // The unzoned forms allow unpadded numeric fields and signed extended years.
    static ISO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\s*([+-][0-9]+|[0-9]{1,4})-\s*([0-9]{1,2})-\s*([0-9]{1,2})(?:T\s*([0-9]{1,2}):\s*([0-9]{1,2}):\s*([0-9]{1,2}))?$").unwrap()
    });
    let fields = ISO.captures(input).ok_or(CivilError::Invalid)?;
    let year: i32 = fields[1].parse().map_err(|_| CivilError::Invalid)?;
    let number = |index| {
        fields
            .get(index)
            .map_or(0, |m| m.as_str().parse::<i8>().unwrap())
    };
    let time = Time::new(number(4), number(5), number(6).min(59), 0);
    if number(6) > 60 {
        return Err(CivilError::Invalid);
    }
    let time = time.map_err(|_| CivilError::Invalid)?;
    // Gregorian dates repeat every 400 years. Validate the day before
    // distinguishing an extended year from a malformed date.
    let in_range = (-9999..=9999).contains(&year);
    let calendar_year = if in_range { year } else { year.rem_euclid(400) };
    let date =
        Date::new(calendar_year as i16, number(2), number(3)).map_err(|_| CivilError::Invalid)?;
    if !in_range {
        return Err(if (-262143..=262142).contains(&year) {
            CivilError::OutOfRange
        } else {
            CivilError::Invalid
        });
    }
    Ok(date.to_datetime(time))
}

pub(super) fn numeric_offset(input: &str) -> Option<Offset> {
    let (sign, digits) = input.as_bytes().split_first()?;
    let sign = match sign {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    fn pair(tens: u8, ones: u8) -> Option<i32> {
        if !tens.is_ascii_digit() || !ones.is_ascii_digit() {
            return None;
        }
        Some(i32::from(tens - b'0') * 10 + i32::from(ones - b'0'))
    }
    let (hours, minutes) = match *digits {
        [h1, h2] => (pair(h1, h2)?, 0),
        [h1, h2, m1, m2] | [h1, h2, b':', m1, m2] => (pair(h1, h2)?, pair(m1, m2)?),
        _ => return None,
    };
    if hours >= 24 || minutes >= 60 {
        return None;
    }
    Offset::from_seconds(sign * (hours * 3600 + minutes * 60)).ok()
}

fn rfc3339_fields(input: &str) -> Option<(DateTime, Offset)> {
    static RFC3339: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^([0-9]{4}-[0-9]{2}-[0-9]{2})[Tt ]([0-9]{2}:[0-9]{2}:[0-9]{2})(?:\.[0-9]+)?([Zz]|[+−-](?:[01][0-9]|2[0-3]):[0-5][0-9])$").unwrap()
    });
    let fields = RFC3339.captures(input)?;
    let dt = civil(&format!("{}T{}", &fields[1], &fields[2])).ok()?;
    let offset = match &fields[3] {
        "Z" | "z" => Offset::UTC,
        offset => numeric_offset(&offset.replace('−', "-"))?,
    };
    Some((dt, offset))
}

#[cfg(feature = "ext-time")]
pub(super) fn rfc3339(input: &str) -> Option<Timestamp> {
    let (dt, offset) = rfc3339_fields(input)?;
    offset.to_timestamp(dt).ok()
}

#[cfg(feature = "ext-time")]
pub(super) fn timestamp(input: &str) -> Option<Timestamp> {
    rfc3339(input).or_else(|| Offset::UTC.to_timestamp(civil(input).ok()?).ok())
}

#[cfg(feature = "ext-validation")]
pub(super) fn is_valid(input: &str) -> bool {
    rfc3339_fields(input).is_some() || !matches!(civil(input), Err(CivilError::Invalid))
}
