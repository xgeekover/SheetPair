//! Cell value normalisation.
//!
//! Every cell is turned into a *canonical key* (`canon`) that encodes both the
//! value type and the normalised value, e.g. `n:1.5`, `s:abc`, `d:2024-01-31`.
//! Two cells are equal iff their canonical keys are equal, which lets the
//! order-insensitive mode hash whole rows. `display` keeps what the user saw.

use calamine::Data;
use serde::Serialize;

use crate::options::NormalizeOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CellKind {
    Blank,
    Text,
    Number,
    Bool,
    Date,
    Duration,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub canon: Box<str>,
    pub display: Box<str>,
    pub kind: CellKind,
}

impl Cell {
    pub fn blank() -> Self {
        Self { canon: "".into(), display: "".into(), kind: CellKind::Blank }
    }

    #[inline]
    pub fn is_blank(&self) -> bool {
        self.canon.is_empty()
    }

    fn new(kind: CellKind, canon: String, display: String) -> Self {
        Self { canon: canon.into_boxed_str(), display: display.into_boxed_str(), kind }
    }
}

/// Normalise one calamine cell.
pub fn normalize(data: &Data, o: &NormalizeOptions) -> Cell {
    match data {
        Data::Empty => Cell::blank(),
        Data::Int(i) => number_cell(*i as f64, i.to_string(), o),
        Data::Float(f) => number_cell(*f, format_float_display(*f), o),
        Data::Bool(b) => bool_cell(*b, if *b { "TRUE" } else { "FALSE" }.to_string()),
        Data::String(s) => text_cell(s, o),
        Data::Error(e) => {
            let t = e.to_string();
            Cell::new(CellKind::Error, format!("e:{t}"), t)
        }
        Data::DateTime(dt) => {
            if dt.is_duration() {
                let txt = format_duration(dt.as_f64());
                Cell::new(CellKind::Duration, format!("t:{txt}"), txt)
            } else {
                let (y, mo, d, h, mi, s, ms) = dt.to_ymd_hms_milli();
                let txt = format_datetime(y as i32, mo as u32, d as u32, h as u32, mi as u32, s as u32, ms as u32);
                Cell::new(CellKind::Date, format!("d:{txt}"), txt)
            }
        }
        Data::DateTimeIso(s) => match parse_iso_datetime(s) {
            Some(txt) => Cell::new(CellKind::Date, format!("d:{txt}"), txt),
            None => text_cell(s, o),
        },
        Data::DurationIso(s) => Cell::new(CellKind::Duration, format!("t:{s}"), s.clone()),
    }
}

fn number_cell(v: f64, display: String, o: &NormalizeOptions) -> Cell {
    Cell::new(CellKind::Number, format!("n:{}", canon_number(v, o.number_precision)), display)
}

fn bool_cell(b: bool, display: String) -> Cell {
    Cell::new(CellKind::Bool, format!("b:{b}"), display)
}

fn text_cell(raw: &str, o: &NormalizeOptions) -> Cell {
    let mut s: String = if o.collapse_whitespace {
        let mut out = String::with_capacity(raw.len());
        let mut prev_ws = false;
        for ch in raw.chars() {
            if ch.is_whitespace() {
                if !prev_ws {
                    out.push(' ');
                }
                prev_ws = true;
            } else {
                out.push(ch);
                prev_ws = false;
            }
        }
        out
    } else {
        raw.to_string()
    };
    if o.trim {
        let t = s.trim();
        if t.len() != s.len() {
            s = t.to_string();
        }
    }
    if s.is_empty() {
        return if o.empty_equals_blank {
            Cell { canon: "".into(), display: raw.into(), kind: CellKind::Blank }
        } else {
            Cell::new(CellKind::Text, "s:".into(), raw.to_string())
        };
    }
    if o.numeric_text_as_number
        && let Some(v) = parse_number_text(&s) {
            return number_cell(v, raw.to_string(), o);
        }
    if o.date_text_as_date
        && let Some(txt) = parse_iso_datetime(&s) {
            return Cell::new(CellKind::Date, format!("d:{txt}"), raw.to_string());
        }
    if o.bool_text_as_bool {
        if s.eq_ignore_ascii_case("true") {
            return bool_cell(true, raw.to_string());
        }
        if s.eq_ignore_ascii_case("false") {
            return bool_cell(false, raw.to_string());
        }
    }
    if o.case_insensitive {
        s = s.to_lowercase();
    }
    Cell::new(CellKind::Text, format!("s:{s}"), raw.to_string())
}

/// Round to `precision` decimals and print without trailing zeros. `-0` → `0`.
pub fn canon_number(v: f64, precision: u8) -> String {
    let p = precision.min(15) as usize;
    let mut s = format!("{v:.p$}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" {
        s = "0".into();
    }
    s
}

fn format_float_display(f: f64) -> String {
    if f.fract() == 0.0 && f.abs() < 1e15 {
        format!("{}", f as i64)
    } else {
        format!("{f}")
    }
}

fn parse_number_text(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    // Only plain decimal notation: avoids "inf", "nan", hex, "1_000" etc.
    let ok = !b.is_empty()
        && b.iter().all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'-' | b'+' | b'e' | b'E'))
        && b.iter().any(|c| c.is_ascii_digit());
    if !ok {
        return None;
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

pub fn format_datetime(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32, ms: u32) -> String {
    if h == 0 && mi == 0 && s == 0 && ms == 0 {
        format!("{y:04}-{mo:02}-{d:02}")
    } else if ms == 0 {
        format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
    } else {
        format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}.{ms:03}")
    }
}

fn format_duration(days: f64) -> String {
    let total_ms = (days * 86_400_000.0).round() as i64;
    let neg = total_ms < 0;
    let t = total_ms.abs();
    let (h, rem) = (t / 3_600_000, t % 3_600_000);
    let (m, rem) = (rem / 60_000, rem % 60_000);
    let (s, ms) = (rem / 1000, rem % 1000);
    let sign = if neg { "-" } else { "" };
    if ms == 0 {
        format!("{sign}{h:02}:{m:02}:{s:02}")
    } else {
        format!("{sign}{h:02}:{m:02}:{s:02}.{ms:03}")
    }
}

/// Accepts `YYYY-MM-DD`, `YYYY/MM/DD`, `YYYY.MM.DD`, optionally followed by
/// ` ` or `T` and `HH:MM[:SS[.fff]]`. Returns the canonical form or `None`.
pub fn parse_iso_datetime(s: &str) -> Option<String> {
    let s = s.trim();
    let (date, time) = match s.find([' ', 'T']) {
        Some(i) => (&s[..i], Some(s[i + 1..].trim_end_matches('Z'))),
        None => (s, None),
    };
    let mut dp = date.split(['-', '/', '.']);
    let y: i32 = num_part(dp.next()?, 4)?;
    let mo: u32 = num_part(dp.next()?, 2)?;
    let d: u32 = num_part(dp.next()?, 2)?;
    if dp.next().is_some() || !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return None;
    }
    let (mut h, mut mi, mut se, mut ms) = (0u32, 0u32, 0u32, 0u32);
    if let Some(t) = time {
        let (hms, frac) = match t.split_once('.') {
            Some((a, b)) => (a, Some(b)),
            None => (t, None),
        };
        let mut tp = hms.split(':');
        h = num_part(tp.next()?, 2)?;
        mi = num_part(tp.next()?, 2)?;
        se = match tp.next() {
            Some(x) => num_part(x, 2)?,
            None => 0,
        };
        if tp.next().is_some() || h > 23 || mi > 59 || se > 60 {
            return None;
        }
        if let Some(f) = frac {
            if f.is_empty() || !f.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let padded = format!("{f:0<3}");
            ms = padded[..3].parse().ok()?;
        }
    }
    Some(format_datetime(y, mo, d, h, mi, se, ms))
}

fn num_part<T: std::str::FromStr>(s: &str, max_len: usize) -> Option<T> {
    if s.is_empty() || s.len() > max_len || !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o() -> NormalizeOptions {
        NormalizeOptions::default()
    }

    #[test]
    fn int_and_integral_float_are_equal() {
        assert_eq!(normalize(&Data::Int(5), &o()).canon, normalize(&Data::Float(5.0), &o()).canon);
    }

    #[test]
    fn float_noise_is_rounded_by_precision() {
        let a = normalize(&Data::Float(0.1 + 0.2), &o());
        let b = normalize(&Data::Float(0.3), &o());
        assert_eq!(a.canon, b.canon);
        assert_eq!(canon_number(-0.0000000001, 9), "0");
    }

    #[test]
    fn number_text_is_text_by_default() {
        let a = normalize(&Data::String("1".into()), &o());
        let b = normalize(&Data::Int(1), &o());
        assert_ne!(a.canon, b.canon);
        let mut opt = o();
        opt.numeric_text_as_number = true;
        assert_eq!(normalize(&Data::String(" 1.0 ".into()), &opt).canon, b.canon);
        assert!(parse_number_text("nan").is_none());
    }

    #[test]
    fn trim_and_blank() {
        assert!(normalize(&Data::String("   ".into()), &o()).is_blank());
        let mut opt = o();
        opt.empty_equals_blank = false;
        assert!(!normalize(&Data::String("".into()), &opt).is_blank());
        assert_eq!(normalize(&Data::String(" a ".into()), &o()).canon.as_ref(), "s:a");
    }

    #[test]
    fn case_and_whitespace() {
        let mut opt = o();
        opt.case_insensitive = true;
        opt.collapse_whitespace = true;
        assert_eq!(
            normalize(&Data::String("Hello \r\n  World".into()), &opt).canon,
            normalize(&Data::String("hello world".into()), &opt).canon
        );
    }

    #[test]
    fn iso_dates() {
        assert_eq!(parse_iso_datetime("2024-01-05").as_deref(), Some("2024-01-05"));
        assert_eq!(parse_iso_datetime("2024/1/5 7:08").as_deref(), Some("2024-01-05 07:08:00"));
        assert_eq!(parse_iso_datetime("2024-01-05T07:08:09.5Z").as_deref(), Some("2024-01-05 07:08:09.500"));
        assert_eq!(parse_iso_datetime("2024-13-05"), None);
        assert_eq!(parse_iso_datetime("hello"), None);
    }
}
