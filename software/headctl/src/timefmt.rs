//! UTC time formatting without a date library. Times are seconds since
//! 1970-01-01 UTC as an `f64` (millisecond precision is all headctl needs).

/// Days since 1970-01-01 for a proleptic Gregorian date (H. Hinnant's algorithm).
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

fn split(t: f64) -> (i64, i64) {
    let ms = (t * 1000.0).round() as i64;
    (ms.div_euclid(1000), ms.rem_euclid(1000))
}

/// ISO 8601 with milliseconds, e.g. `2026-11-26T03:14:15.926Z`.
pub fn iso_ms(t: f64) -> String {
    let (sec, ms) = split(t);
    let days = sec.div_euclid(86_400);
    let sod = sec.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{ms:03}Z", sod / 3600, (sod / 60) % 60, sod % 60)
}

/// The UTC date, `YYYY-MM-DD` (used for the one-file-per-day name).
pub fn date_name(t: f64) -> String {
    let (sec, _) = split(t);
    let (y, m, d) = civil_from_days(sec.div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

/// Day number since 1970 (changes at UTC midnight).
pub fn day_number(t: f64) -> i64 {
    split(t).0.div_euclid(86_400)
}

/// `HH:MM:SS` UTC, for messages to people.
pub fn hms(t: f64) -> String {
    let (sec, _) = split(t);
    let sod = sec.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", sod / 3600, (sod / 60) % 60, sod % 60)
}

/// Read `2026-11-26T22:00:00Z` (seconds and `Z` optional) into seconds since 1970.
pub fn parse_utc(s: &str) -> Result<f64, String> {
    let bad = || format!("could not read the time \"{s}\"; write it like 2026-11-26T22:00:00Z (UTC)");
    let s = s.trim();
    let s = s.strip_suffix('Z').unwrap_or(s);
    let (date, time) = s.split_once('T').ok_or_else(bad)?;
    let dp: Vec<&str> = date.split('-').collect();
    if dp.len() != 3 {
        return Err(bad());
    }
    let y: i64 = dp[0].parse().map_err(|_| bad())?;
    let m: u32 = dp[1].parse().map_err(|_| bad())?;
    let d: u32 = dp[2].parse().map_err(|_| bad())?;
    let tp: Vec<&str> = time.split(':').collect();
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || tp.len() < 2 || tp.len() > 3 {
        return Err(bad());
    }
    let hh: i64 = tp[0].parse().map_err(|_| bad())?;
    let mm: i64 = tp[1].parse().map_err(|_| bad())?;
    let ss: f64 = if tp.len() == 3 { tp[2].parse().map_err(|_| bad())? } else { 0.0 };
    if !(0..24).contains(&hh) || !(0..60).contains(&mm) || !(0.0..60.0).contains(&ss) {
        return Err(bad());
    }
    Ok((days_from_civil(y, m, d) * 86_400 + hh * 3600 + mm * 60) as f64 + ss)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(iso_ms(1_795_700_000.5), "2026-11-26T13:33:20.500Z");
        assert_eq!(date_name(1_795_700_000.5), "2026-11-26");
        assert_eq!(hms(1_795_700_000.0), "13:33:20");
        assert_eq!(iso_ms(0.9996), "1970-01-01T00:00:01.000Z");
        assert_eq!(parse_utc("2026-11-26T13:33:20Z").unwrap(), 1_795_700_000.0);
        assert_eq!(parse_utc("2026-11-26T13:33").unwrap(), 1_795_699_980.0);
        assert!(parse_utc("tomorrow").is_err());
        assert!(parse_utc("2026-13-01T00:00Z").is_err());
    }
}
