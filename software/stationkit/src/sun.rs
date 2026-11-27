//! Hours of darkness through the year, from a simple solar model.
//!
//! Model: the Sun's declination for each day from NOAA's Fourier series
//! (good to about 0.03 degrees), taken at noon; the hour angle at which the
//! Sun's centre crosses the chosen altitude on a spherical Earth; no
//! refraction term beyond what the chosen altitude already includes; height
//! above sea level ignored. The night length then comes out within a few
//! minutes of a full ephemeris at mid-latitudes (the declination changes by
//! up to 0.4 degrees a day, and the evening and morning of one night belong to
//! two dates). Longitude does not change the length of the night.
//!
//! RMS starts and stops capture when the Sun is 5 degrees 26 minutes below the
//! horizon (`CAPTURE_HORIZON_DEG = "-5:26"` in `RMS/CaptureDuration.py`), so
//! that altitude is what decides how much data a night produces.

pub const RMS_CAPTURE_ALTITUDE: f64 = -(5.0 + 26.0 / 60.0);
pub const ASTRONOMICAL_ALTITUDE: f64 = -18.0;

/// Solar declination in degrees for day of year `doy` (1 = 1 January), at noon.
pub fn declination_deg(doy: u32, days_in_year: u32) -> f64 {
    let g = 2.0 * std::f64::consts::PI / days_in_year as f64 * (doy as f64 - 1.0);
    let d = 0.006918 - 0.399912 * g.cos() + 0.070257 * g.sin() - 0.006758 * (2.0 * g).cos()
        + 0.000907 * (2.0 * g).sin()
        - 0.002697 * (3.0 * g).cos()
        + 0.00148 * (3.0 * g).sin();
    d.to_degrees()
}

/// Hours in a day during which the Sun is below `altitude_deg`, for a given declination.
pub fn hours_below(lat_deg: f64, decl_deg: f64, altitude_deg: f64) -> f64 {
    let (phi, dec, h0) = (lat_deg.to_radians(), decl_deg.to_radians(), altitude_deg.to_radians());
    let denom = phi.cos() * dec.cos();
    if denom.abs() < 1e-12 {
        // at a pole: the Sun's altitude equals its declination (sign by hemisphere)
        let alt = if lat_deg > 0.0 { decl_deg } else { -decl_deg };
        return if alt < altitude_deg { 24.0 } else { 0.0 };
    }
    let cos_h = (h0.sin() - phi.sin() * dec.sin()) / denom;
    if cos_h >= 1.0 {
        return 24.0; // Sun never rises above the altitude
    }
    if cos_h <= -1.0 {
        return 0.0; // Sun never goes below it
    }
    let above = 2.0 * cos_h.acos().to_degrees() / 15.0;
    24.0 - above
}

pub struct Day {
    pub month: u32,
    pub day: u32,
    pub doy: u32,
    pub capture_hours: f64,
    pub astronomical_hours: f64,
}

const MONTH_DAYS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// One entry per day of a common (365-day) year.
pub fn year(lat_deg: f64) -> Vec<Day> {
    let mut out = Vec::with_capacity(365);
    let mut doy = 0;
    for (m, &n) in MONTH_DAYS.iter().enumerate() {
        for d in 1..=n {
            doy += 1;
            let dec = declination_deg(doy, 365);
            out.push(Day {
                month: m as u32 + 1,
                day: d,
                doy,
                capture_hours: hours_below(lat_deg, dec, RMS_CAPTURE_ALTITUDE),
                astronomical_hours: hours_below(lat_deg, dec, ASTRONOMICAL_ALTITUDE),
            });
        }
    }
    out
}

pub struct YearSummary {
    pub min_hours: f64,
    pub max_hours: f64,
    pub mean_hours: f64,
    pub total_hours: f64,
}

pub fn summarise(days: &[Day]) -> YearSummary {
    let total: f64 = days.iter().map(|d| d.capture_hours).sum();
    YearSummary {
        min_hours: days.iter().map(|d| d.capture_hours).fold(f64::INFINITY, f64::min),
        max_hours: days.iter().map(|d| d.capture_hours).fold(0.0, f64::max),
        mean_hours: total / days.len() as f64,
        total_hours: total,
    }
}
