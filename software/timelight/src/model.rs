//! The physical model: what fraction of a frame's exposure the LED was lit.
//!
//! Time is measured in seconds on a scale whose whole numbers are the starts
//! of UTC seconds (callers subtract a whole number of seconds from UTC to keep
//! the numbers small). The LED is on during `[k, k + P)` for every integer
//! `k`, where `P` is the pulse length. A frame's exposure window at the LED
//! patch's row is `[c - E/2, c + E/2]`, where `c` is the true middle of the
//! exposure for that row and `E` the exposure time.
//!
//! The patch brightness is then `B + A * f`, where `f` is the fraction of the
//! exposure during which the LED was on, `A` the brightness added by an LED
//! that is on for the whole exposure and `B` the background.

/// Fractional part, always in [0, 1).
pub fn frac(x: f64) -> f64 {
    x - x.floor()
}

/// Total LED on-time between a fixed reference and `x`:
/// `floor(x) * P + min(frac(x), P)`. Differences of this give exact overlaps.
pub fn led_integral(x: f64, p: f64) -> f64 {
    let f = x.floor();
    f * p + (x - f).min(p)
}

/// 1 if the LED is on at time `x`, else 0.
pub fn led_on(x: f64, p: f64) -> f64 {
    if frac(x) < p {
        1.0
    } else {
        0.0
    }
}

/// Derivative of [`led_integral`] with respect to `P`.
fn integral_dp(x: f64, p: f64) -> f64 {
    let f = x.floor();
    f + if x - f > p { 1.0 } else { 0.0 }
}

/// The lit fraction of one exposure and its derivatives.
#[derive(Debug, Clone, Copy)]
pub struct LitFraction {
    /// Fraction of the exposure during which the LED was on, 0..=1.
    pub f: f64,
    /// d f / d c (per second).
    pub dc: f64,
    /// d f / d E.
    pub de: f64,
    /// d f / d P.
    pub dp: f64,
}

/// Lit fraction for an exposure of length `e` centred on `c`, pulse length `p`.
pub fn lit_fraction(c: f64, e: f64, p: f64) -> LitFraction {
    let a = c - 0.5 * e;
    let b = c + 0.5 * e;
    let overlap = led_integral(b, p) - led_integral(a, p);
    let f = overlap / e;
    let lb = led_on(b, p);
    let la = led_on(a, p);
    LitFraction {
        f,
        dc: (lb - la) / e,
        de: 0.5 * (lb + la) / e - f / e,
        dp: (integral_dp(b, p) - integral_dp(a, p)) / e,
    }
}

/// Lit fraction of a light spread over many rows: the weighted sum of
/// [`lit_fraction`] at the delays `spread` = (delay, weight), weights summing
/// to 1. An empty `spread` is a single row (exactly [`lit_fraction`]).
pub fn lit_fraction_spread(c: f64, e: f64, p: f64, spread: &[(f64, f64)]) -> LitFraction {
    if spread.is_empty() {
        return lit_fraction(c, e, p);
    }
    let mut out = LitFraction { f: 0.0, dc: 0.0, de: 0.0, dp: 0.0 };
    for &(d, w) in spread {
        let l = lit_fraction(c + d, e, p);
        out.f += w * l.f;
        out.dc += w * l.dc;
        out.de += w * l.de;
        out.dp += w * l.dp;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spread_of_one_row_is_the_plain_lit_fraction() {
        let a = lit_fraction(0.013, 0.04, 0.1);
        let b = lit_fraction_spread(0.013, 0.04, 0.1, &[(0.0, 1.0)]);
        assert_eq!(a.f, b.f);
        assert_eq!(lit_fraction_spread(0.013, 0.04, 0.1, &[]).f, a.f);
        // Two rows 10 ms apart, equal weight: the average of the two.
        let c = lit_fraction_spread(0.013, 0.04, 0.1, &[(-0.005, 0.5), (0.005, 0.5)]);
        let m = 0.5 * (lit_fraction(0.008, 0.04, 0.1).f + lit_fraction(0.018, 0.04, 0.1).f);
        assert!((c.f - m).abs() < 1e-12);
    }

    fn brute(c: f64, e: f64, p: f64) -> f64 {
        let n = 200_000;
        let mut on = 0usize;
        for i in 0..n {
            let t = c - e / 2.0 + e * (i as f64 + 0.5) / n as f64;
            if frac(t) < p {
                on += 1;
            }
        }
        on as f64 / n as f64
    }

    #[test]
    fn matches_brute_force() {
        for &(c, e, p) in &[
            (0.0, 0.04, 0.1),
            (0.01, 0.04, 0.1),
            (0.095, 0.04, 0.1),
            (0.5, 0.04, 0.1),
            (-0.01, 0.01, 0.1),
            (3.98, 0.04, 0.1),
            (0.05, 0.3, 0.1),
            (12.33, 0.02, 0.5),
        ] {
            let a = lit_fraction(c, e, p).f;
            let b = brute(c, e, p);
            assert!((a - b).abs() < 1e-4, "c={c} e={e} p={p}: {a} vs {b}");
        }
    }

    #[test]
    fn derivatives_match_finite_differences() {
        let h = 1e-7;
        for &(c, e, p) in &[(0.013, 0.04, 0.1), (0.087, 0.03, 0.1), (5.11, 0.2, 0.15)] {
            let l = lit_fraction(c, e, p);
            let dc = (lit_fraction(c + h, e, p).f - lit_fraction(c - h, e, p).f) / (2.0 * h);
            let de = (lit_fraction(c, e + h, p).f - lit_fraction(c, e - h, p).f) / (2.0 * h);
            let dp = (lit_fraction(c, e, p + h).f - lit_fraction(c, e, p - h).f) / (2.0 * h);
            assert!((l.dc - dc).abs() < 1e-3 * (1.0 + dc.abs()), "dc {} {}", l.dc, dc);
            assert!((l.de - de).abs() < 1e-3 * (1.0 + de.abs()), "de {} {}", l.de, de);
            assert!((l.dp - dp).abs() < 1e-3 * (1.0 + dp.abs()), "dp {} {}", l.dp, dp);
        }
    }
}
