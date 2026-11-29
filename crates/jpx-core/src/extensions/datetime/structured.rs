//! Structured date/time formats accepted by parse_datetime.

use std::sync::LazyLock;

use jiff::{
    Timestamp,
    civil::{Date, DateTime, Time},
    tz::Offset,
};
use regex::Regex;

use crate::extensions::iso_date;

pub(super) fn parse(input: &str, now: Timestamp) -> Option<Timestamp> {
    if input.bytes().all(|c| c.is_ascii_digit()) {
        let value: i64 = input.parse().ok()?;
        return match input.len() {
            10 => Timestamp::from_second(value).ok(),
            13 => Timestamp::from_millisecond(value).ok(),
            19 => Timestamp::from_nanosecond(value.into()).ok(),
            _ => None,
        };
    }
    iso_date::rfc3339(input)
        .or_else(|| mail_date(input))
        .or_else(|| calendar(input, now))
}

// The mail-date grammar accepts UT, GMT, North American abbreviations,
// and the single-letter military zones except J. Other calendar formats
// historically handled zone names differently.
fn mail_date(input: &str) -> Option<Timestamp> {
    static MAIL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"^\s*(?:(?P<weekday>[a-zA-Z]{3}),\s*)?",
            r"(?P<day>[0-9]{1,2})\s+(?P<month>[a-zA-Z]{3})\s+(?P<year>[0-9]{2,})\s+",
            r"(?P<hour>[0-9]{2})\s*:\s*(?P<minute>[0-9]{2})(?:\s*:(?P<second>[0-9]{2}))?\s+",
            r"(?P<zone>(?i-u:UT|GMT|[ECMP][SD]T|[A-IK-Z])|[+-][0-9]{4})",
        ))
        .unwrap()
    });
    let fields = MAIL.captures(input)?;
    if !mail_comments(&input[fields.get(0)?.end()..]) {
        return None;
    }
    let raw_year = &fields["year"];
    let mut year = raw_year.parse::<i16>().ok()?;
    year += match raw_year.len() {
        2 if year < 50 => 2000,
        2 | 3 => 1900,
        _ => 0,
    };
    let date = Date::strptime(
        "%d %b %Y",
        format!("{} {} {year}", &fields["day"], &fields["month"]),
    )
    .ok()?;
    if let Some(weekday) = fields.name("weekday")
        && !weekday
            .as_str()
            .eq_ignore_ascii_case(&date.strftime("%a").to_string())
    {
        return None;
    }
    let second = fields
        .name("second")
        .map_or(Some(0), |s| s.as_str().parse::<i8>().ok())?;
    if second > 60 {
        return None;
    }
    let time = Time::new(
        fields["hour"].parse().ok()?,
        fields["minute"].parse().ok()?,
        second.min(59),
        0,
    )
    .ok()?;
    let offset = legacy_offset(&fields["zone"])?;
    offset.to_timestamp(date.to_datetime(time)).ok()
}

fn mail_comments(mut rest: &str) -> bool {
    while !rest.is_empty() {
        let Some(comment) = rest.trim_start().strip_prefix('(') else {
            return false;
        };
        let mut chars = comment.chars();
        let mut depth = 1;
        while depth > 0 {
            match chars.next() {
                Some('(') => depth += 1,
                Some(')') => depth -= 1,
                Some('\\') => {
                    chars.next();
                }
                Some(_) => {}
                None => return false,
            }
        }
        rest = chars.as_str();
    }
    true
}

// Each grammar captures the date, clock, and offset independently. Keeping
// the accepted shapes explicit avoids accepting arbitrary Temporal strings.
struct Form {
    syntax: Regex,
    date_formats: &'static [&'static str],
}

static FORMS: LazyLock<Vec<Form>> = LazyLock::new(|| {
    let clock = r"[0-9]{1,2}:[0-9]{2}(?::[0-9]{2})?";
    let meridiem = r"(?:\s*(?:am|pm|AM|PM))?";
    let fraction = r"(?:\.[0-9]{1,9})?";
    let zone = r"[+:a-zA-Z0-9-]{3,6}";
    let mut forms = Vec::new();
    let mut add = |syntax: String, date_formats| {
        forms.push(Form {
            syntax: Regex::new(&format!("^{syntax}$")).unwrap(),
            date_formats,
        });
    };

    let ymd = r"(?P<date>[0-9]{4}-[0-9]{2}-[0-9]{2})";
    let hms = format!("{clock}{fraction}");
    add(
        format!(
            r"{ymd}\s+(?P<time>[0-9]{{2}}:[0-9]{{2}}(?::[0-9]{{2}})?{fraction})(?P<postgres>[+-][:0-9]{{2,5}})"
        ),
        &["%Y-%m-%d"],
    );
    add(
        format!(
            r"{ymd}(?:\s+(?P<time>[0-9]{{2}}:[0-9]{{2}}(?::[0-9]{{2}})?{fraction}{meridiem}))?"
        ),
        &["%Y-%m-%d"],
    );
    add(
        format!(
            r"{ymd}(?:\s+(?P<time>[0-9]{{2}}:[0-9]{{2}}(?::[0-9]{{2}})?{fraction}))?\s*(?P<zone>{zone})"
        ),
        &["%Y-%m-%d"],
    );

    add(
        format!(r"(?P<time>{clock}{meridiem})(?:\s+(?P<zone>{zone}))?"),
        &[],
    );
    add(
        r"(?P<date>[0-9]{4}-[a-zA-Z]{3}-[0-9]{2})".into(),
        &["%Y-%b-%d"],
    );
    add(
        r"(?P<date>[a-zA-Z]{3}\s+[0-9]{1,2})\s*at\s+(?P<time>[0-9]{1,2}:[0-9]{2}\s*(?:am|pm|AM|PM))".into(),
        &["%Y %b %d"],
    );
    add(
        r"(?P<date>[a-zA-Z]{3}\s+[0-9]{1,2})\s+(?P<time>[0-9]{1,2}:[0-9]{2}:[0-9]{2})".into(),
        &["%Y %b %d"],
    );

    let mdy = r"(?P<date>[a-zA-Z]{3,9}\.?\s+[0-9]{1,2}, \s*[0-9]{2,4})";
    add(
        format!(r"{mdy}(?:, \s*|\s+)(?P<time>{clock}{meridiem})"),
        &["%B %d %Y", "%b %d %Y"],
    );
    add(
        mdy.into(),
        &["%B %d %y", "%b %d %y", "%B %d %Y", "%b %d %Y"],
    );
    add(
        format!(
            r"(?P<date>[a-zA-Z]{{3,9}}\s+[0-9]{{1,2}},?\s+[0-9]{{4}})\s*,?(?:at)?\s+(?P<time>[0-9]{{2}}:[0-9]{{2}}(?::[0-9]{{2}})?{meridiem})\s+(?P<zone>{zone})"
        ),
        &["%B %d %Y", "%b %d %Y"],
    );
    let dmy = r"(?P<date>[0-9]{1,2}\s+[a-zA-Z]{3,9}\s+[0-9]{2,4})";
    add(
        format!(r"{dmy}(?:, \s*|\s+)(?P<time>{hms})"),
        &["%d %B %Y", "%d %b %Y"],
    );
    add(
        dmy.into(),
        &["%d %B %y", "%d %b %y", "%d %B %Y", "%d %b %Y"],
    );

    let optional_clock = format!(r"(?:\s+(?P<time>{hms}{meridiem}))?");
    add(
        format!(r"(?P<date>[0-9]{{1,2}}/[0-9]{{1,2}}/[0-9]{{2,4}}){optional_clock}"),
        &["%m/%d/%y", "%m/%d/%Y"],
    );
    add(
        format!(r"(?P<date>[0-9]{{1,2}}-[0-9]{{1,2}}-[0-9]{{2,4}}){optional_clock}"),
        &["%m-%d-%y", "%m-%d-%Y"],
    );
    add(
        format!(r"(?P<date>[0-9]{{4}}/[0-9]{{1,2}}/[0-9]{{1,2}}){optional_clock}"),
        &["%Y/%m/%d"],
    );
    add(
        r"(?P<date>[0-9]{1,4}\.[0-9]{1,2}(?:\.[0-9]{1,4})?)".into(),
        &["%m.%d.%y", "%m.%d.%Y", "%Y.%m.%d"],
    );
    add(
        r"(?P<date>[0-9]{6})\s+(?P<time>[0-9]{2}:[0-9]{2}:[0-9]{2})".into(),
        &["%y%m%d"],
    );
    add(
        r"(?P<date>[0-9]{4}年[0-9]{2}月[0-9]{2}日)(?P<time>[0-9]{2}时[0-9]{2}分[0-9]{2}秒)?".into(),
        &["%Y年%m月%d日"],
    );
    forms
});

fn calendar(input: &str, now: Timestamp) -> Option<Timestamp> {
    for form in FORMS.iter() {
        let Some(fields) = form.syntax.captures(input) else {
            continue;
        };
        let offset = if let Some(zone) = fields.name("postgres") {
            iso_date::numeric_offset(zone.as_str())?
        } else if let Some(zone) = fields.name("zone") {
            legacy_offset(zone.as_str())?
        } else {
            Offset::UTC
        };
        let base = offset.to_datetime(now);
        let date = match fields.name("date") {
            Some(found) => parse_date(found.as_str(), form.date_formats, base)?,
            None => base.date(),
        };
        let time = match fields.name("time") {
            Some(found) => parse_clock(found.as_str())?,
            None => base.time(),
        };
        return offset.to_timestamp(date.to_datetime(time)).ok();
    }
    None
}

fn parse_date(raw: &str, formats: &[&str], base: DateTime) -> Option<Date> {
    let mut input = raw.replace(", ", " ").replace(". ", " ").replace(',', "");
    if formats == ["%Y %b %d"] {
        input = format!("{} {input}", base.year());
    }
    if raw.contains('.') && raw.bytes().all(|b| b == b'.' || b.is_ascii_digit()) {
        static DOT: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"[0-9]{1,4}.[0-9]{2,8}").unwrap());
        if !DOT.is_match(raw) {
            return None;
        }
        if raw.matches('.').count() == 1 {
            return Date::strptime("%Y.%m.%d", format!("{raw}.{}", base.day())).ok();
        }
    }
    formats.iter().find_map(|fmt| {
        let date = Date::strptime(fmt, &input).ok()?;
        if fmt.contains("%y") && date.year() == 1969 {
            date.with().year(2069).build().ok()
        } else {
            Some(date)
        }
    })
}

fn parse_clock(raw: &str) -> Option<Time> {
    if raw.contains('时') {
        return Time::strptime("%H时%M分%S秒", raw).ok();
    }
    let meridiem = raw.ends_with(['m', 'M']);
    let formats: &[&str] = if meridiem {
        &["%I:%M:%S %p", "%I:%M %p"]
    } else {
        &["%H:%M:%S%.f", "%H:%M"]
    };
    formats.iter().find_map(|fmt| Time::strptime(fmt, raw).ok())
}

fn legacy_offset(zone: &str) -> Option<Offset> {
    if zone.starts_with(['+', '-']) {
        if zone.len() < 5 {
            return None;
        }
        return iso_date::numeric_offset(zone);
    }
    // The mail-style abbreviations use fixed offsets. Unrecognized names
    // historically denote an unspecified offset and are interpreted as UTC.
    if zone.contains(':') {
        return None;
    }
    let prefix_len = zone.bytes().take_while(u8::is_ascii_alphabetic).count();
    let name = zone[..prefix_len].to_ascii_uppercase();
    let hours = match name.as_str() {
        "EDT" => -4,
        "EST" | "CDT" => -5,
        "CST" | "MDT" => -6,
        "MST" | "PDT" => -7,
        "PST" => -8,
        _ if zone.starts_with(|c: char| c.is_ascii_alphabetic()) => 0,
        _ => return None,
    };
    Some(Offset::constant(hours))
}
