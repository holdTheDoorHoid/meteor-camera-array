//! Times and durations in the project's formats (docs/interfaces.md section 3):
//! UTC, ISO 8601 with millisecond digits, never local time.

use std::time::Duration;

use jiff::{SignedDuration, Timestamp};

/// `2026-11-26T03:14:15.926Z`
pub fn iso_utc(t: Timestamp) -> String {
    t.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// `t` plus a number of seconds (may be fractional).
pub fn add_seconds(t: Timestamp, secs: f64) -> Timestamp {
    SignedDuration::try_from_secs_f64(secs)
        .ok()
        .and_then(|d| t.checked_add(d).ok())
        .unwrap_or(t)
}

/// Compact form for folder names: `20261126T031415Z`.
pub fn compact_utc(t: Timestamp) -> String {
    t.strftime("%Y%m%dT%H%M%SZ").to_string()
}

/// Read a length of time typed by a person: `90`, `90s`, `2.5m`, `1h`, `500ms`.
/// A bare number means seconds.
pub fn parse_duration(text: &str) -> Result<Duration, String> {
    let t = text.trim().to_ascii_lowercase();
    let (num, mult) = if let Some(n) = t.strip_suffix("ms") {
        (n, 0.001)
    } else if let Some(n) = t.strip_suffix("min") {
        (n, 60.0)
    } else if let Some(n) = t.strip_suffix('s') {
        (n, 1.0)
    } else if let Some(n) = t.strip_suffix('m') {
        (n, 60.0)
    } else if let Some(n) = t.strip_suffix('h') {
        (n, 3600.0)
    } else {
        (t.as_str(), 1.0)
    };
    let v: f64 = num.trim().parse().map_err(|_| {
        format!("{text:?} is not a length of time; write for example 60, 60s, 5m or 1h")
    })?;
    let secs = v * mult;
    if !secs.is_finite() || secs < 0.0 {
        return Err(format!("{text:?} must be zero or more"));
    }
    if secs > 7.0 * 24.0 * 3600.0 {
        return Err(format!(
            "{text:?} is more than a week; that is surely a typing mistake"
        ));
    }
    Ok(Duration::from_secs_f64(secs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_utc_with_milliseconds() {
        let t: Timestamp = "2026-11-26T03:14:15.926535Z".parse().unwrap();
        assert_eq!(iso_utc(t), "2026-11-26T03:14:15.926Z");
        assert_eq!(compact_utc(t), "20261126T031415Z");
        assert_eq!(iso_utc(add_seconds(t, 1.5)), "2026-11-26T03:14:17.426Z");
        let whole: Timestamp = "2026-11-26T03:14:15Z".parse().unwrap();
        assert_eq!(iso_utc(whole), "2026-11-26T03:14:15.000Z");
    }

    #[test]
    fn durations() {
        assert_eq!(parse_duration("60").unwrap(), Duration::from_secs(60));
        assert_eq!(parse_duration("90s").unwrap(), Duration::from_secs(90));
        assert_eq!(parse_duration("2.5m").unwrap(), Duration::from_secs(150));
        assert_eq!(parse_duration("5min").unwrap(), Duration::from_secs(300));
        assert_eq!(parse_duration("1h").unwrap(), Duration::from_secs(3600));
        assert_eq!(parse_duration("500ms").unwrap(), Duration::from_millis(500));
        assert!(parse_duration("ten").is_err());
        assert!(parse_duration("-5").is_err());
        assert!(parse_duration("30d").is_err());
        assert!(parse_duration("1000h").is_err());
    }
}
