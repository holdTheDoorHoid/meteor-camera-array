//! Where the Sun can be over a year, and when it crosses a camera's view.
//!
//! Simple model: solar declination = -23.44 cos(360/365 (day + 10)) degrees,
//! local apparent solar time (12:00 = Sun due south, or due north in the
//! southern hemisphere), no refraction except a -0.833 degree horizon for
//! sunrise and sunset. Good to about a degree, which is plenty for asking
//! "can the Sun get into this view, and roughly when?".

use crate::earth::alt_az;
use crate::geom::{V3, DEG};
use crate::sphere::ConvexPoly;

pub const OBLIQUITY_DEG: f64 = 23.44;
/// Sun's centre at the horizon when its upper edge touches it.
pub const HORIZON_DEG: f64 = -0.833;

/// Approximate solar declination for day of year (0 = 1 January).
pub fn declination_deg(day: f64) -> f64 {
    -OBLIQUITY_DEG * (2.0 * std::f64::consts::PI / 365.0 * (day + 10.0)).cos()
}

/// Sun direction (east-north-up) for a latitude, declination and hour angle.
pub fn sun_enu(lat_deg: f64, decl_deg: f64, hour_angle_deg: f64) -> V3 {
    let (sf, cf) = (lat_deg * DEG).sin_cos();
    let (sd, cd) = (decl_deg * DEG).sin_cos();
    let (sh, ch) = (hour_angle_deg * DEG).sin_cos();
    V3::new(-cd * sh, cf * sd - sf * cd * ch, sf * sd + cf * cd * ch)
}

/// Azimuth (degrees east of north) where the Sun rises (`rising` true) or
/// sets on a day with the given declination. None if it does not rise or set.
pub fn horizon_azimuth(lat_deg: f64, decl_deg: f64, rising: bool) -> Option<f64> {
    let (sf, cf) = (lat_deg * DEG).sin_cos();
    let (sd, cd) = (decl_deg * DEG).sin_cos();
    let ch = ((HORIZON_DEG * DEG).sin() - sf * sd) / (cf * cd);
    if !(-1.0..=1.0).contains(&ch) {
        return None;
    }
    let h = ch.acos() / DEG;
    let h = if rising { -h } else { h };
    Some(alt_az(sun_enu(lat_deg, decl_deg, h)).1)
}

/// The yearly spread of sunrise and sunset directions:
/// ((rise at December solstice, rise at June solstice), (set at June, set at December)).
pub fn rise_set_ranges(lat_deg: f64) -> Option<((f64, f64), (f64, f64))> {
    let r_dec = horizon_azimuth(lat_deg, -OBLIQUITY_DEG, true)?;
    let r_jun = horizon_azimuth(lat_deg, OBLIQUITY_DEG, true)?;
    let s_jun = horizon_azimuth(lat_deg, OBLIQUITY_DEG, false)?;
    let s_dec = horizon_azimuth(lat_deg, -OBLIQUITY_DEG, false)?;
    Some(((r_dec, r_jun), (s_jun, s_dec)))
}

/// One stretch of dates on which the Sun crosses a view.
#[derive(Clone, Debug, PartialEq)]
pub struct SunRun {
    pub first_day: usize,
    pub last_day: usize,
    /// Earliest and latest minute of solar time, morning hits.
    pub morning: Option<(u32, u32)>,
    /// Earliest and latest minute of solar time, afternoon hits.
    pub afternoon: Option<(u32, u32)>,
    /// Highest Sun elevation seen in the view during this stretch.
    pub max_alt_deg: f64,
}

/// When the Sun (above the horizon) is inside each polygon (east-north-up),
/// over a whole year, sampling every 4 minutes. `margin_deg` widens the views.
pub fn sun_in_views(lat_deg: f64, views: &[ConvexPoly], margin_deg: f64) -> Vec<Vec<SunRun>> {
    let tol = (margin_deg * DEG).sin();
    let mut hits: Vec<Vec<(usize, u32, f64)>> = vec![Vec::new(); views.len()];
    for day in 0..365usize {
        let decl = declination_deg(day as f64);
        let mut minute = 0u32;
        while minute < 1440 {
            let h = (minute as f64 - 720.0) / 4.0;
            let s = sun_enu(lat_deg, decl, h);
            let alt = s.z.clamp(-1.0, 1.0).asin() / DEG;
            if alt > HORIZON_DEG {
                for (k, v) in views.iter().enumerate() {
                    if !v.is_empty() && v.contains(s, tol) {
                        hits[k].push((day, minute, alt));
                    }
                }
            }
            minute += 4;
        }
    }
    hits.into_iter().map(group_runs).collect()
}

fn group_runs(h: Vec<(usize, u32, f64)>) -> Vec<SunRun> {
    let mut runs: Vec<SunRun> = Vec::new();
    for (day, minute, alt) in h {
        let extend = runs.last().map_or(false, |r| day <= r.last_day + 1);
        if !extend {
            runs.push(SunRun { first_day: day, last_day: day, morning: None, afternoon: None, max_alt_deg: alt });
        }
        let Some(r) = runs.last_mut() else { continue };
        r.last_day = day;
        r.max_alt_deg = r.max_alt_deg.max(alt);
        let slot = if minute < 720 { &mut r.morning } else { &mut r.afternoon };
        *slot = Some(match *slot {
            None => (minute, minute),
            Some((a, b)) => (a.min(minute), b.max(minute)),
        });
    }
    // A stretch running through 31 December joins one starting 1 January.
    if runs.len() >= 2 && runs[0].first_day == 0 && runs[runs.len() - 1].last_day == 364 {
        if let Some(last) = runs.pop() {
            let first = &mut runs[0];
            first.first_day = last.first_day;
            first.max_alt_deg = first.max_alt_deg.max(last.max_alt_deg);
            first.morning = merge(first.morning, last.morning);
            first.afternoon = merge(first.afternoon, last.afternoon);
        }
    }
    runs
}

fn merge(a: Option<(u32, u32)>, b: Option<(u32, u32)>) -> Option<(u32, u32)> {
    match (a, b) {
        (Some((a0, a1)), Some((b0, b1))) => Some((a0.min(b0), a1.max(b1))),
        (x, None) => x,
        (None, y) => y,
    }
}

/// "21 Jun" for a day of year (0 = 1 January, non-leap year).
pub fn day_label(day: usize) -> String {
    const LEN: [usize; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    const NAME: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let mut d = day % 365;
    for m in 0..12 {
        if d < LEN[m] {
            return format!("{} {}", d + 1, NAME[m]);
        }
        d -= LEN[m];
    }
    "31 Dec".into()
}

pub fn time_label(minute: u32) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// Plain-language description of when the Sun is in one view.
pub fn describe_runs(runs: &[SunRun]) -> String {
    if runs.is_empty() {
        return "the Sun never enters this view".into();
    }
    let mut parts = Vec::new();
    for r in runs {
        let mut times = Vec::new();
        match (r.morning, r.afternoon) {
            // One window running through noon.
            (Some((a, b)), Some((c, d))) if b + 4 >= c => times.push(format!("{}-{}", time_label(a), time_label(d + 4))),
            (m, aft) => {
                if let Some((a, b)) = m {
                    times.push(format!("{}-{}", time_label(a), time_label(b + 4)));
                }
                if let Some((a, b)) = aft {
                    times.push(format!("{}-{}", time_label(a), time_label(b + 4)));
                }
            }
        }
        let span = if r.first_day == 0 && r.last_day == 364 {
            "all year".to_string()
        } else {
            format!("{} to {}", day_label(r.first_day), day_label(r.last_day))
        };
        parts.push(format!("{span}, between {} solar time, up to {:.0} deg high", times.join(" and "), r.max_alt_deg));
    }
    parts.join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equinox_sun_rises_due_east() {
        let az = horizon_azimuth(39.95, 0.0, true).unwrap();
        // Refraction allowance pulls it slightly north of east.
        assert!((az - 90.0).abs() < 1.5, "{az}");
        let set = horizon_azimuth(39.95, 0.0, false).unwrap();
        assert!((set - 270.0).abs() < 1.5, "{set}");
    }

    #[test]
    fn philadelphia_sunrise_range() {
        // Known value: at 40 N the solstice sunrises are about 31 degrees
        // either side of east (about 58 and 122 degrees azimuth).
        let ((r_dec, r_jun), (s_jun, s_dec)) = rise_set_ranges(39.95).unwrap();
        assert!((r_jun - 58.0).abs() < 1.5, "{r_jun}");
        assert!((r_dec - 121.0).abs() < 1.5, "{r_dec}");
        assert!((s_jun - 302.0).abs() < 1.5, "{s_jun}");
        assert!((s_dec - 239.0).abs() < 1.5, "{s_dec}");
    }

    #[test]
    fn noon_sun_is_due_south_at_the_right_height() {
        let s = sun_enu(39.95, 23.44, 0.0);
        let (alt, az) = alt_az(s);
        assert!((alt - (90.0 - 39.95 + 23.44)).abs() < 1e-9);
        assert!((az - 180.0).abs() < 1e-9);
    }

    #[test]
    fn declination_extremes() {
        let max = (0..365).map(|d| declination_deg(d as f64)).fold(f64::MIN, f64::max);
        let min = (0..365).map(|d| declination_deg(d as f64)).fold(f64::MAX, f64::min);
        assert!((max - 23.44).abs() < 0.01 && (min + 23.44).abs() < 0.01);
    }

    #[test]
    fn view_due_north_at_40n_never_sees_the_sun() {
        // A 20-degree box centred on the north horizon at 30 degrees up.
        let d = |alt: f64, az: f64| crate::earth::enu_from_alt_az(alt, az);
        let p = ConvexPoly::from_corners(vec![d(20.0, -10.0), d(20.0, 10.0), d(40.0, 10.0), d(40.0, -10.0)]);
        let runs = sun_in_views(39.95, &[p], 0.0);
        assert!(runs[0].is_empty());
        // A view of the east horizon sees it in the morning in spring and autumn.
        let e = ConvexPoly::from_corners(vec![d(5.0, 80.0), d(5.0, 100.0), d(25.0, 100.0), d(25.0, 80.0)]);
        let runs = sun_in_views(39.95, &[e], 0.0);
        assert!(!runs[0].is_empty());
        assert!(runs[0].iter().all(|r| r.afternoon.is_none()));
        assert!(describe_runs(&runs[0]).contains("Mar") || describe_runs(&runs[0]).contains("Feb"));
    }

    #[test]
    fn labels() {
        assert_eq!(day_label(0), "1 Jan");
        assert_eq!(day_label(171), "21 Jun");
        assert_eq!(day_label(364), "31 Dec");
        assert_eq!(time_label(330), "05:30");
    }
}
