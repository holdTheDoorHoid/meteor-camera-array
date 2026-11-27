//! Dew point from air temperature and relative humidity: the Magnus formula.
//!
//!   γ = ln(RH/100) + β·T / (λ + T)
//!   T_d = λ·γ / (β − γ)
//!
//! Constants over liquid water: β = 17.62, λ = 243.12 °C, stated by Sensirion
//! (application note "Introduction to Humidity" / dew-point calculation) as
//! valid from −45 °C to +60 °C. The same constants are used by NPL.
//!
//! Below 0 °C this gives the dew point over water. The frost point (over ice)
//! is a little higher than this; for window heating that means the heaters may
//! come on slightly later than ideal in frost. Noted in the README.

pub const BETA: f64 = 17.62;
pub const LAMBDA_C: f64 = 243.12;
pub const VALID_MIN_C: f64 = -45.0;
pub const VALID_MAX_C: f64 = 60.0;

/// Dew point in °C, or `None` when the inputs are outside what the formula
/// handles (humidity not above 0 %, or not finite).
pub fn dew_point_c(t_c: f64, rh_pct: f64) -> Option<f64> {
    if !t_c.is_finite() || !rh_pct.is_finite() || rh_pct <= 0.0 {
        return None;
    }
    let rh = rh_pct.min(100.0);
    let g = (rh / 100.0).ln() + BETA * t_c / (LAMBDA_C + t_c);
    let td = LAMBDA_C * g / (BETA - g);
    td.is_finite().then_some(td)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_values() {
        // At 100 % the dew point equals the air temperature.
        assert!((dew_point_c(10.0, 100.0).unwrap() - 10.0).abs() < 1e-9);
        // 20 °C, 50 % → 9.26 °C (standard Magnus result; psychrometric
        // tables give 9.3 °C).
        assert!((dew_point_c(20.0, 50.0).unwrap() - 9.26).abs() < 0.02);
        // 25 °C, 60 % → 16.7 °C
        assert!((dew_point_c(25.0, 60.0).unwrap() - 16.69).abs() < 0.05);
        // 0 °C, 80 %: γ = ln 0.8 = −0.22314; T_d = 243.12·γ/(17.62 − γ) = −3.04 °C (over water)
        assert!((dew_point_c(0.0, 80.0).unwrap() + 3.04).abs() < 0.01);
        assert!(dew_point_c(10.0, 0.0).is_none());
        assert!(dew_point_c(f64::NAN, 50.0).is_none());
    }
}
