//! The strftime dialect used by saved jpx queries.

use std::{collections::BTreeMap, sync::LazyLock};

use jiff::{
    Timestamp,
    civil::{Date, Time},
    fmt::strtime,
    tz::Offset,
};
use regex::Regex;

fn tokens(mut pattern: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if pattern.is_empty() {
            return None;
        }
        let len = if let Some(directive) = pattern.strip_prefix('%') {
            directive
                .find(|c: char| !"-_0:#.369".contains(c))
                .map_or(pattern.len(), |i| {
                    1 + i + directive[i..].chars().next().unwrap().len_utf8()
                })
        } else {
            pattern.find('%').unwrap_or(pattern.len())
        };
        let (token, rest) = pattern.split_at(len);
        pattern = rest;
        Some(token)
    })
}

fn expand(pattern: &str) -> String {
    tokens(pattern)
        .map(|token| match token {
            "%c" => "%a %b %e %T %Y",
            "%D" | "%x" => "%m/%d/%y",
            "%X" => "%T",
            "%r" => "%I:%M:%S %p",
            "%v" => "%e-%b-%Y",
            other => other,
        })
        .collect()
}

pub(super) fn format(ts: Timestamp, pattern: &str) -> String {
    let date = Offset::UTC.to_datetime(ts).date();
    let mut fmt = String::with_capacity(pattern.len());
    for token in tokens(&expand(pattern)) {
        let replacement = match token {
            "%+" => "%FT%T+00:00",
            "%Z" => "UTC",
            "%f" | "%0f" => "%9f",
            "%-f" => "0",
            "%_f" => "        0",
            "%0s" => "%09s",
            "%_s" => "%_9s",
            "%C" | "%0C" => "%02C",
            "%_C" => "%_2C",
            other => other,
        };
        if let Some(year) = year_field(date, token) {
            fmt.push_str(&year);
        } else {
            fmt.push_str(replacement);
        }
    }
    ts.strftime(&fmt).to_string()
}

// For negative years the sign is additional to the four year digits.
// Week years can be negative even when the calendar year is zero.
fn year_field(date: Date, token: &str) -> Option<String> {
    let spec = token.strip_prefix('%')?;
    let year = match spec.as_bytes().last()? {
        b'Y' | b'y' | b'C' => date.year(),
        b'G' | b'g' => date.iso_week_date().year(),
        _ => return None,
    };
    if year >= 0 {
        return None;
    }
    let pad = spec.as_bytes()[0];
    let field = match spec.as_bytes().last()? {
        b'Y' | b'G' => match pad {
            b'-' => year.to_string(),
            b'_' => format!("{year:5}"),
            _ => format!("{year:05}"),
        },
        b'C' => {
            // The original two-character century field encoded the quotient
            // as an unsigned byte before writing its tens and ones.
            let century = year.div_euclid(100) as u8;
            format!("{}{}", char::from(b'0' + century / 10), century % 10)
        }
        _ => {
            let short = year.rem_euclid(100);
            match pad {
                b'-' => short.to_string(),
                b'_' => format!("{short:2}"),
                _ => format!("{short:02}"),
            }
        }
    };
    Some(field)
}

pub(super) fn parse(pattern: &str, mut input: &str) -> Option<Timestamp> {
    let mut fields = Fields::default();
    for token in tokens(&expand(pattern)) {
        fields.read(token, &mut input)?;
    }
    if !input.is_empty() {
        return None;
    }
    fields.timestamp()
}

// Parsing a saved pattern must check redundant fields (e.g. weekday and
// date) and reject incomplete clocks. Jiff's strptime defaults some omitted
// fields and lets later directives replace earlier ones.
#[derive(Default)]
struct Fields(BTreeMap<char, i64>);

impl Fields {
    fn set(&mut self, key: char, value: i64) -> Option<()> {
        self.0
            .insert(key, value)
            .is_none_or(|old| old == value)
            .then_some(())
    }

    fn read(&mut self, token: &str, input: &mut &str) -> Option<()> {
        let Some(directive) = token.strip_prefix('%') else {
            for c in token.chars() {
                *input = if c.is_whitespace() {
                    input.trim_start()
                } else {
                    input.strip_prefix(c)?
                };
            }
            return Some(());
        };
        let composite = match directive {
            "F" => "%Y-%m-%d",
            "T" => "%H:%M:%S",
            "R" => "%H:%M",
            "%" => {
                *input = input.strip_prefix('%')?;
                return Some(());
            }
            "n" | "t" => {
                *input = input.trim_start();
                return Some(());
            }
            "Z" => {
                *input = input.trim_start_matches(|c: char| !c.is_whitespace());
                return Some(());
            }
            "+" => return self.rfc3339(input),
            "z" | ":z" | "::z" | ":::z" | "#z" => return self.offset(input, directive == "#z"),
            ".f" | ".3f" | ".6f" | ".9f" | "3f" | "6f" | "9f" => {
                return self.fraction(directive, input);
            }
            _ => "",
        };
        if !composite.is_empty() {
            for part in tokens(composite) {
                self.read(part, input)?;
            }
            return Some(());
        }
        if matches!(directive, "a" | "A" | "b" | "B" | "h" | "p" | "P") {
            let alternate = match directive {
                "A" => "%a",
                "B" => "%b",
                _ => token,
            };
            let (parsed, len) = strtime::BrokenDownTime::parse_prefix(token, *input)
                .or_else(|_| strtime::BrokenDownTime::parse_prefix(alternate, *input))
                .ok()?;
            *input = &input[len..];
            return match directive {
                "a" | "A" => self.set('w', parsed.weekday()?.to_sunday_zero_offset().into()),
                "b" | "B" | "h" => self.set('m', parsed.month()?.into()),
                _ => self.set(
                    'p',
                    i64::from(matches!(parsed.meridiem()?, strtime::Meridiem::PM)),
                ),
            };
        }
        let spec = directive.strip_prefix(['-', '_', '0']).unwrap_or(directive);
        let mut key = spec.chars().next()?;
        if spec.len() != 1 {
            return None;
        }
        let width = match key {
            'Y' | 'G' => 4,
            'C' | 'y' | 'g' | 'm' | 'd' | 'e' | 'H' | 'k' | 'I' | 'l' | 'M' | 'S' | 'U' | 'V'
            | 'W' => 2,
            'q' | 'u' | 'w' => 1,
            'j' => 3,
            'f' => 9,
            's' => usize::MAX,
            _ => return None,
        };
        *input = input.trim_start();
        let signed = matches!(key, 'Y' | 'G') && input.starts_with(['+', '-']);
        let start = usize::from(signed);
        let len = start
            + input[start..]
                .bytes()
                .take(if signed { usize::MAX } else { width })
                .take_while(u8::is_ascii_digit)
                .count();
        let mut value = input[..len].parse().ok()?;
        *input = &input[len..];
        key = match key {
            'e' => 'd',
            'k' => 'H',
            'l' => 'I',
            other => other,
        };
        if key == 'S' && value == 60 {
            value = 59;
        }
        if key == 'u' {
            if !(1..=7).contains(&value) {
                return None;
            }
            key = 'w';
            value %= 7;
        }
        self.set(key, value)
    }

    fn fraction(&mut self, directive: &str, input: &mut &str) -> Option<()> {
        let digits = if let Some(spec) = directive.strip_prefix('.') {
            let Some(rest) = input.strip_prefix('.') else {
                return Some(());
            };
            *input = rest;
            spec
        } else {
            directive
        };
        let width = digits.strip_suffix('f')?.parse::<usize>().ok();
        let len = input
            .bytes()
            .take(width.unwrap_or(usize::MAX))
            .take_while(u8::is_ascii_digit)
            .count();
        if len == 0 || width.is_some_and(|w| w != len) {
            return None;
        }
        let n = len.min(9);
        let nanos = input[..n].parse::<i64>().ok()? * 10_i64.pow(9 - n as u32);
        *input = &input[len..];
        self.set('f', nanos)
    }

    fn offset(&mut self, input: &mut &str, permissive: bool) -> Option<()> {
        static OFFSET: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^([+−-])([0-9]{2})[:\s]*([0-9]{2})?").unwrap());
        *input = input.trim_start();
        if permissive && let Some(rest) = input.strip_prefix(['z', 'Z']) {
            *input = rest;
            return self.set('z', 0);
        }
        let caps = OFFSET.captures(input)?;
        let hours = caps[2].parse::<i64>().ok()?;
        let minutes = match caps.get(3) {
            Some(m) => m.as_str().parse::<i64>().ok()?,
            None if permissive => 0,
            None => return None,
        };
        if minutes > 59 {
            return None;
        }
        *input = &input[caps.get(0)?.end()..];
        let sign = if &caps[1] == "+" { 1 } else { -1 };
        self.set('z', sign * (hours * 60 + minutes))
    }

    fn rfc3339(&mut self, input: &mut &str) -> Option<()> {
        for part in tokens("%Y -%m -%d") {
            self.read(part, input)?;
        }
        *input = input.strip_prefix(['T', 't', ' '])?;
        for part in tokens("%H :%M :%S%.f ") {
            self.read(part, input)?;
        }
        if input
            .get(..3)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("UTC"))
        {
            *input = &input[3..];
            self.set('z', 0)
        } else if let Some(rest) = input.strip_prefix(['Z', 'z']) {
            *input = rest;
            self.set('z', 0)
        } else {
            self.offset(input, false)
        }
    }

    fn get(&self, key: char) -> Option<i64> {
        self.0.get(&key).copied()
    }

    fn year(&self, full: char, short: char) -> Option<i64> {
        self.get(full).or_else(|| {
            let short = self.get(short)?;
            let default = if short < 70 { 20 } else { 19 };
            let century = if full == 'Y' {
                self.get('C').unwrap_or(default)
            } else {
                default
            };
            Some(100 * century + short)
        })
    }

    fn timestamp(&self) -> Option<Timestamp> {
        let ts = match self.get('s') {
            Some(seconds) => Timestamp::from_second(seconds).ok()?,
            None => {
                let mut fmt = String::new();
                let mut values = String::new();
                for key in ['Y', 'G', 'm', 'd', 'j', 'V', 'U', 'W', 'w'] {
                    let value = match key {
                        'Y' => self.year('Y', 'y'),
                        'G' => self.year('G', 'g'),
                        _ => self.get(key),
                    };
                    if let Some(v) = value {
                        fmt.extend(['%', key, '|']);
                        values.push_str(&v.to_string());
                        values.push('|');
                    }
                }
                let date = Date::strptime(fmt, values).ok()?;
                let hour = self
                    .get('H')
                    .or_else(|| Some(self.get('I')? % 12 + 12 * self.get('p')?))?;
                if self.get('f').is_some() && self.get('S').is_none() {
                    return None;
                }
                let time = Time::new(
                    hour.try_into().ok()?,
                    self.get('M')?.try_into().ok()?,
                    self.get('S').unwrap_or(0).try_into().ok()?,
                    0,
                )
                .ok()?;
                Offset::UTC.to_timestamp(date.to_datetime(time)).ok()?
            }
        };
        // Every supplied calendar/clock component must agree with the instant,
        // including fields that were unnecessary for constructing it.
        let dt = Offset::UTC.to_datetime(ts);
        for (&key, &value) in &self.0 {
            let actual = match key {
                'z' | 's' | 'f' => continue,
                'Y' => i64::from(dt.year()),
                'G' => i64::from(dt.iso_week_date().year()),
                'y' | 'C' if dt.year() < 0 => return None,
                'g' if dt.iso_week_date().year() < 0 => return None,
                'p' => i64::from(dt.hour() >= 12),
                _ => ts
                    .strftime(&format!("%{key}"))
                    .to_string()
                    .trim()
                    .parse()
                    .ok()?,
            };
            if actual != value {
                return None;
            }
        }
        Some(ts)
    }
}
