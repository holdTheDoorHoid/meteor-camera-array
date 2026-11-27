//! Height of the Sun above the horizon, from latitude, longitude and UTC.
//!
//! Low-precision formulas for the Sun as given in the Astronomical Almanac
//! (section C, "Low precision formulas for the Sun"), also used by the US
//! Naval Observatory's published approximate solar coordinates. Quoted
//! accuracy is about 0.01° in position for 1950–2050, far better than the 1°
//! the daylight rule needs. Refraction is ignored (it lifts the Sun by about
//! half a degree right at the horizon, and less than 0.2° above 5°).

/// Julian date from seconds since 1970-01-01 UTC.
fn julian_date(unix: f64) -> f64 {
    unix / 86_400.0 + 2_440_587.5
}

/// The Sun's declination (degrees) and right ascension (degrees).
pub fn sun_position(unix: f64) -> (f64, f64) {
    let n = julian_date(unix) - 2_451_545.0;
    let l = (280.460 + 0.985_647_4 * n).rem_euclid(360.0);
    let g = (357.528 + 0.985_600_3 * n).rem_euclid(360.0).to_radians();
    let lambda = (l + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).to_radians();
    let eps = (23.439 - 0.000_000_4 * n).to_radians();
    let ra = (eps.cos() * lambda.sin()).atan2(lambda.cos()).to_degrees();
    let dec = (eps.sin() * lambda.sin()).asin().to_degrees();
    (dec, ra)
}

/// Altitude of the Sun's centre in degrees (negative below the horizon).
/// Longitude is east-positive.
pub fn sun_altitude_deg(lat_deg: f64, lon_deg: f64, unix: f64) -> f64 {
    let n = julian_date(unix) - 2_451_545.0;
    let (dec, ra) = sun_position(unix);
    let gmst_h = (18.697_374_558 + 24.065_709_824_419_08 * n).rem_euclid(24.0);
    let ha = (gmst_h * 15.0 + lon_deg - ra).to_radians();
    let (phi, d) = (lat_deg.to_radians(), dec.to_radians());
    (phi.sin() * d.sin() + phi.cos() * d.cos() * ha.cos()).clamp(-1.0, 1.0).asin().to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timefmt::parse_utc;

    fn t(s: &str) -> f64 {
        parse_utc(s).unwrap()
    }

    #[test]
    fn declination_at_equinox_and_solstice() {
        // USNO "Earth's Seasons": March equinox 2026-03-20 14:46 UTC,
        // June solstice 2026-06-21 08:24 UTC; obliquity 23.44°.
        let (dec, _) = sun_position(t("2026-03-20T14:46:00Z"));
        assert!(dec.abs() < 0.05, "{dec}");
        let (dec, _) = sun_position(t("2026-06-21T08:24:00Z"));
        assert!((dec - 23.44).abs() < 0.05, "{dec}");
        let (dec, _) = sun_position(t("2026-12-21T20:50:00Z"));
        assert!((dec + 23.44).abs() < 0.05, "{dec}");
    }

    /// Highest altitude over a day, scanned minute by minute.
    fn max_alt(lat: f64, lon: f64, day_start: f64) -> f64 {
        (0..1440).map(|m| sun_altitude_deg(lat, lon, day_start + m as f64 * 60.0)).fold(-90.0, f64::max)
    }

    #[test]
    fn noon_heights_follow_from_geometry() {
        // At local noon the Sun stands 90° − latitude + declination high.
        // Greenwich (51.48 N) on the June solstice: 90 − 51.48 + 23.44 = 61.96°.
        let a = max_alt(51.48, 0.0, t("2026-06-21T00:00:00Z"));
        assert!((a - 61.96).abs() < 0.2, "{a}");
        // Philadelphia (39.95 N, 75.16 W) on the December solstice: 90 − 39.95 − 23.44 = 26.61°.
        let a = max_alt(39.95, -75.16, t("2026-12-21T05:00:00Z"));
        assert!((a - 26.61).abs() < 0.2, "{a}");
        // On the equator at the equinox the Sun passes (almost) overhead.
        let a = max_alt(0.0, 0.0, t("2026-03-20T00:00:00Z"));
        assert!(a > 89.5, "{a}");
    }

    #[test]
    fn local_noon_is_at_the_right_time() {
        // Greenwich, 2026-11-03: equation of time is at its maximum, +16.4 min,
        // so the Sun is highest at about 11:43.6 UTC.
        let day = t("2026-11-03T00:00:00Z");
        let best = (0..1440).max_by(|a, b| {
            sun_altitude_deg(51.48, 0.0, day + *a as f64 * 60.0)
                .total_cmp(&sun_altitude_deg(51.48, 0.0, day + *b as f64 * 60.0))
        });
        let m = best.unwrap() as f64;
        assert!((m - (11.0 * 60.0 + 43.6)).abs() <= 2.0, "noon at minute {m}");
    }

    #[test]
    fn midnight_is_dark() {
        // Lowest point at Philadelphia in December: latitude − 90 − 23.44 = −73.5°.
        let lowest = (0..1440)
            .map(|m| sun_altitude_deg(39.95, -75.16, t("2026-12-21T05:00:00Z") + m as f64 * 60.0))
            .fold(90.0, f64::min);
        assert!((lowest + 73.49).abs() < 0.3, "{lowest}");
    }
}
