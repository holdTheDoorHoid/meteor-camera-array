//! UTC timestamps: seconds since 1970-01-01 as a decimal number, or ISO 8601
//! (`2026-11-26T03:14:15.926Z`). Never local time.

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn num(s: &str, what: &str, full: &str) -> Result<i64, String> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("cannot read the {what} in timestamp \"{full}\""));
    }
    s.parse::<i64>().map_err(|_| format!("cannot read the {what} in timestamp \"{full}\""))
}

/// Parse a UTC timestamp into seconds since 1970-01-01.
///
/// Accepts a plain decimal number of seconds, or ISO 8601 with `T` or a space
/// between date and time, optional fractional seconds, and `Z`, `+hh:mm` /
/// `-hh:mm`, or no zone (taken as UTC).
pub fn parse_time(s: &str) -> Result<f64, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty timestamp".into());
    }
    if let Ok(v) = s.parse::<f64>() {
        if v.is_finite() {
            return Ok(v);
        }
        return Err(format!("timestamp \"{s}\" is not a finite number"));
    }
    let bad = || format!("cannot read timestamp \"{s}\" (expected e.g. 2026-11-26T03:14:15.926Z or seconds since 1970)");
    if s.len() < 19 || !s.is_ascii() {
        return Err(bad());
    }
    let b = s.as_bytes();
    if b[4] != b'-' || b[7] != b'-' || !(b[10] == b'T' || b[10] == b't' || b[10] == b' ') || b[13] != b':' || b[16] != b':' {
        return Err(bad());
    }
    let y = num(&s[0..4], "year", s)?;
    let mo = num(&s[5..7], "month", s)?;
    let d = num(&s[8..10], "day", s)?;
    let h = num(&s[11..13], "hour", s)?;
    let mi = num(&s[14..16], "minute", s)?;
    let se = num(&s[17..19], "second", s)?;
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 60 {
        return Err(bad());
    }
    let mut rest = &s[19..];
    let mut frac = 0.0;
    if let Some(r) = rest.strip_prefix('.') {
        let end = r.bytes().position(|c| !c.is_ascii_digit()).unwrap_or(r.len());
        if end == 0 {
            return Err(bad());
        }
        frac = format!("0.{}", &r[..end]).parse::<f64>().map_err(|_| bad())?;
        rest = &r[end..];
    }
    let zone = match rest {
        "" | "Z" | "z" => 0,
        z if (z.starts_with('+') || z.starts_with('-')) && (z.len() == 6 || z.len() == 5) => {
            let sign = if z.starts_with('-') { -1 } else { 1 };
            let body = &z[1..];
            let (zh, zm) = if body.len() == 5 && &body[2..3] == ":" {
                (&body[0..2], &body[3..5])
            } else if body.len() == 4 {
                (&body[0..2], &body[2..4])
            } else {
                return Err(bad());
            };
            sign * (num(zh, "zone hour", s)? * 3600 + num(zm, "zone minute", s)? * 60)
        }
        _ => return Err(bad()),
    };
    let days = days_from_civil(y, mo, d);
    let secs = days * 86400 + h * 3600 + mi * 60 + se - zone;
    Ok(secs as f64 + frac)
}

/// Format seconds since 1970 as ISO 8601 UTC with millisecond digits.
pub fn format_time(t: f64) -> String {
    if !t.is_finite() {
        return "invalid".into();
    }
    let ms_total = (t * 1000.0).round() as i64;
    let secs = ms_total.div_euclid(1000);
    let ms = ms_total.rem_euclid(1000);
    let days = secs.div_euclid(86400);
    let sod = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        y,
        m,
        d,
        sod / 3600,
        (sod / 60) % 60,
        sod % 60,
        ms
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let t = parse_time("2026-11-26T03:14:15.926Z").unwrap();
        assert_eq!(format_time(t), "2026-11-26T03:14:15.926Z");
        assert_eq!(parse_time("1970-01-01T00:00:00Z").unwrap(), 0.0);
        assert_eq!(parse_time("1800000000.25").unwrap(), 1800000000.25);
        let a = parse_time("2026-11-26T05:14:15+02:00").unwrap();
        let b = parse_time("2026-11-26 03:14:15").unwrap();
        assert_eq!(a, b);
        assert!(parse_time("yesterday").is_err());
        assert!(parse_time("2026-13-26T03:14:15Z").is_err());
        assert!(parse_time("nan").is_err());
    }
}
