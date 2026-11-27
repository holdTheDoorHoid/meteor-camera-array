//! UTC times without a date library: a whole second plus a fraction, ISO 8601
//! formatting and parsing.

use std::fmt;

/// A UTC instant: whole seconds since 1970-01-01 plus a fraction in [0, 1).
/// Keeping the whole seconds as an integer keeps sub-microsecond precision
/// that a single f64 would lose.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Utc {
    pub sec: i64,
    pub frac: f64,
}

impl Utc {
    pub fn new(sec: i64, frac: f64) -> Utc {
        let mut u = Utc { sec, frac };
        u.normalise();
        u
    }
    fn normalise(&mut self) {
        if !self.frac.is_finite() {
            self.frac = 0.0;
        }
        let whole = self.frac.floor();
        self.sec += whole as i64;
        self.frac -= whole;
        if self.frac >= 1.0 {
            self.sec += 1;
            self.frac -= 1.0;
        }
    }
    pub fn from_ns(ns: i64) -> Utc {
        Utc::new(ns.div_euclid(1_000_000_000), ns.rem_euclid(1_000_000_000) as f64 * 1e-9)
    }
    pub fn to_ns(self) -> i64 {
        self.sec * 1_000_000_000 + (self.frac * 1e9).round() as i64
    }
    /// Seconds since 1970 as one number (loses precision below ~0.3 µs).
    pub fn as_f64(self) -> f64 {
        self.sec as f64 + self.frac
    }
    pub fn add(self, secs: f64) -> Utc {
        let w = secs.floor();
        Utc::new(self.sec + w as i64, self.frac + (secs - w))
    }
    /// self − other in seconds.
    pub fn minus(self, other: Utc) -> f64 {
        (self.sec - other.sec) as f64 + (self.frac - other.frac)
    }
    pub fn now() -> Utc {
        let d = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        Utc::new(d.as_secs() as i64, d.subsec_nanos() as f64 * 1e-9)
    }
    /// ISO 8601 with microseconds, e.g. `2026-11-26T03:14:15.926123Z`.
    pub fn iso(self) -> String {
        let mut us = (self.frac * 1e6).round() as i64;
        let mut sec = self.sec;
        if us >= 1_000_000 {
            us -= 1_000_000;
            sec += 1;
        }
        let days = sec.div_euclid(86_400);
        let sod = sec.rem_euclid(86_400);
        let (y, m, d) = civil_from_days(days);
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}Z",
            y,
            m,
            d,
            sod / 3600,
            (sod / 60) % 60,
            sod % 60,
            us
        )
    }
    /// Start of the UTC hour containing this instant, as `YYYY-MM-DDTHH`.
    pub fn hour_name(self) -> String {
        let days = self.sec.div_euclid(86_400);
        let sod = self.sec.rem_euclid(86_400);
        let (y, m, d) = civil_from_days(days);
        format!("{:04}-{:02}-{:02}T{:02}", y, m, d, sod / 3600)
    }
}

impl fmt::Display for Utc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.iso())
    }
}

/// Days since 1970-01-01 for a proleptic Gregorian date (H. Hinnant).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Read a UTC time written as `2026-11-26T03:14:15.926Z` (the `T` may be a
/// space, the `Z` and the fraction may be left out, seconds may be left out)
/// or as seconds since 1970 (`1795700000.25`).
pub fn parse_utc(s: &str) -> Result<Utc, String> {
    let s = s.trim();
    let bad = || {
        format!(
            "could not read the time \"{s}\". Write it like 2026-11-26T03:14:15Z \
             (UTC, 24-hour clock) or as seconds since 1970."
        )
    };
    if s.is_empty() {
        return Err(bad());
    }
    if s.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b'-') && !s[1..].contains('-') {
        let v: f64 = s.parse().map_err(|_| bad())?;
        let w = v.floor();
        return Ok(Utc::new(w as i64, v - w));
    }
    let s = s.strip_suffix('Z').or_else(|| s.strip_suffix('z')).unwrap_or(s);
    let (date, time) = match s.find(['T', 't', ' ']) {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, "00:00:00"),
    };
    let dp: Vec<&str> = date.split('-').collect();
    if dp.len() != 3 {
        return Err(bad());
    }
    let y: i64 = dp[0].parse().map_err(|_| bad())?;
    let m: u32 = dp[1].parse().map_err(|_| bad())?;
    let d: u32 = dp[2].parse().map_err(|_| bad())?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(bad());
    }
    let tp: Vec<&str> = time.split(':').collect();
    if tp.len() < 2 || tp.len() > 3 {
        return Err(bad());
    }
    let hh: i64 = tp[0].parse().map_err(|_| bad())?;
    let mm: i64 = tp[1].parse().map_err(|_| bad())?;
    let ss: f64 = if tp.len() == 3 { tp[2].parse().map_err(|_| bad())? } else { 0.0 };
    if !(0..24).contains(&hh) || !(0..60).contains(&mm) || !(0.0..61.0).contains(&ss) {
        return Err(bad());
    }
    let whole = ss.floor();
    let sec = days_from_civil(y, m, d) * 86_400 + hh * 3600 + mm * 60 + whole as i64;
    Ok(Utc::new(sec, ss - whole))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(civil_from_days(11_017), (2000, 3, 1));
        for z in [-1000, 0, 59, 60, 10_000, 20_000, 20_418] {
            let (y, m, d) = civil_from_days(z);
            assert_eq!(days_from_civil(y, m, d), z);
        }
        assert_eq!(Utc::new(1_795_700_000, 0.5).iso(), "2026-11-26T13:33:20.500000Z");
    }

    #[test]
    fn parse_forms() {
        let a = parse_utc("2026-11-26T13:33:20.5Z").unwrap();
        assert_eq!(a.sec, 1_795_700_000);
        assert!((a.frac - 0.5).abs() < 1e-12);
        assert_eq!(parse_utc("2026-11-26 13:33:20").unwrap().sec, 1_795_700_000);
        assert_eq!(parse_utc("2026-11-26T13:33").unwrap().sec, 1_795_699_980);
        assert_eq!(parse_utc("1795700000.25").unwrap().sec, 1_795_700_000);
        assert!(parse_utc("yesterday").is_err());
        assert!(parse_utc("2026-13-01T00:00:00Z").is_err());
        assert!(parse_utc("").is_err());
    }

    #[test]
    fn arithmetic_keeps_precision() {
        let a = Utc::new(1_795_700_000, 0.9999995);
        let b = a.add(0.000001);
        assert_eq!(b.sec, 1_795_700_001);
        assert!((b.frac - 0.0000005).abs() < 1e-12);
        assert!((b.minus(a) - 1e-6).abs() < 1e-12);
        assert_eq!(Utc::from_ns(-1).sec, -1);
        assert_eq!(Utc::from_ns(1_500_000_000).to_ns(), 1_500_000_000);
        assert_eq!(Utc::new(0, 0.9999999).iso(), "1970-01-01T00:00:01.000000Z");
    }
}
