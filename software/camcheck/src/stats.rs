//! Plain statistics used by the analysis. No I/O, no camera, fully unit-tested.

use serde::Serialize;

/// Summary of a list of numbers (for example, intervals between frames in milliseconds).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Summary {
    pub count: usize,
    pub mean: f64,
    /// Sample standard deviation (divides by n - 1). Zero when there is one value.
    pub std_dev: f64,
    pub min: f64,
    pub max: f64,
    pub p01: f64,
    pub p05: f64,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
}

/// Summarise a list of values. Returns `None` for an empty list.
pub fn summarize(values: &[f64]) -> Option<Summary> {
    if values.is_empty() {
        return None;
    }
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.is_empty() {
        return None;
    }
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite values compare"));
    let n = sorted.len();
    let mean = sorted.iter().sum::<f64>() / n as f64;
    let std_dev = if n > 1 {
        (sorted.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt()
    } else {
        0.0
    };
    Some(Summary {
        count: n,
        mean,
        std_dev,
        min: sorted[0],
        max: sorted[n - 1],
        p01: percentile_sorted(&sorted, 1.0),
        p05: percentile_sorted(&sorted, 5.0),
        p50: percentile_sorted(&sorted, 50.0),
        p95: percentile_sorted(&sorted, 95.0),
        p99: percentile_sorted(&sorted, 99.0),
    })
}

/// Percentile of an already sorted list, `p` in 0..=100, with linear interpolation
/// between neighbouring values (the same rule as a spreadsheet's PERCENTILE.INC).
pub fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    assert!(!sorted.is_empty(), "percentile of empty list");
    let p = p.clamp(0.0, 100.0);
    let rank = p / 100.0 * (sorted.len() - 1) as f64;
    let lo = rank.floor() as usize;
    let hi = rank.ceil() as usize;
    let frac = rank - lo as f64;
    sorted[lo] + (sorted[hi] - sorted[lo]) * frac
}

/// Median of an unsorted list. `None` for an empty list.
pub fn median(values: &[f64]) -> Option<f64> {
    summarize(values).map(|s| s.p50)
}

/// Straight-line fit y = intercept + slope * x by least squares.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LineFit {
    pub slope: f64,
    pub intercept: f64,
    /// Standard error of the slope (one sigma).
    pub slope_std_err: f64,
    /// Standard deviation of the points about the line, in y units.
    pub residual_std: f64,
    pub points: usize,
}

/// Least-squares straight line. Needs at least three points with some spread in x.
pub fn fit_line(x: &[f64], y: &[f64]) -> Option<LineFit> {
    let n = x.len().min(y.len());
    if n < 3 {
        return None;
    }
    // Centre the data first: camera timestamps are large numbers and centring keeps
    // the arithmetic accurate.
    let mx = x[..n].iter().sum::<f64>() / n as f64;
    let my = y[..n].iter().sum::<f64>() / n as f64;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for i in 0..n {
        let dx = x[i] - mx;
        sxx += dx * dx;
        sxy += dx * (y[i] - my);
    }
    if sxx <= 0.0 {
        return None;
    }
    let slope = sxy / sxx;
    let intercept = my - slope * mx;
    let mut sse = 0.0;
    for i in 0..n {
        let r = y[i] - (intercept + slope * x[i]);
        sse += r * r;
    }
    let dof = (n - 2) as f64;
    let residual_var = sse / dof;
    Some(LineFit {
        slope,
        intercept,
        slope_std_err: (residual_var / sxx).sqrt(),
        residual_std: residual_var.sqrt(),
        points: n,
    })
}

/// Result of comparing the intervals between frame timestamps with the normal interval.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GapCount {
    /// Frames that should have been there but were not.
    pub missing_frames: u64,
    /// Number of places where one or more frames were missing.
    pub gaps: u64,
    /// The largest number of consecutive frames missing in one gap.
    pub largest_gap_frames: u64,
}

/// Count missing frames from the intervals between successive frame timestamps.
///
/// `nominal` is the normal interval. An interval of k times the normal one (rounded)
/// means k - 1 frames are missing. Intervals shorter than 1.5 times the normal one count
/// as normal, so timing jitter alone never counts as a missing frame.
pub fn count_gaps(intervals: &[f64], nominal: f64) -> GapCount {
    let mut out = GapCount {
        missing_frames: 0,
        gaps: 0,
        largest_gap_frames: 0,
    };
    if nominal <= 0.0 || !nominal.is_finite() {
        return out;
    }
    for &iv in intervals {
        if iv >= 1.5 * nominal {
            let missing = ((iv / nominal).round() as u64).saturating_sub(1).max(1);
            out.missing_frames += missing;
            out.gaps += 1;
            out.largest_gap_frames = out.largest_gap_frames.max(missing);
        }
    }
    out
}

/// Largest total of `bytes` that fall into any window of `window` seconds, sliding over
/// the event times `t` (seconds, ascending). Used for the peak data rate.
pub fn peak_window_sum(t: &[f64], bytes: &[u64], window: f64) -> u64 {
    let n = t.len().min(bytes.len());
    let mut best = 0u64;
    let mut sum = 0u64;
    let mut start = 0usize;
    for end in 0..n {
        sum += bytes[end];
        // Small allowance so evenly spaced frames exactly one window apart are not both counted.
        while t[end] - t[start] >= window - 1e-9 {
            sum -= bytes[start];
            start += 1;
        }
        best = best.max(sum);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn summary_of_known_values() {
        let s = summarize(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]).unwrap();
        assert_eq!(s.count, 8);
        assert!(close(s.mean, 5.0, 1e-12));
        // Sample standard deviation of this classic set is sqrt(32/7).
        assert!(close(s.std_dev, (32.0f64 / 7.0).sqrt(), 1e-12));
        assert_eq!(s.min, 2.0);
        assert_eq!(s.max, 9.0);
        assert!(close(s.p50, 4.5, 1e-12));
    }

    #[test]
    fn summary_empty_and_single() {
        assert!(summarize(&[]).is_none());
        let s = summarize(&[3.0]).unwrap();
        assert_eq!(s.std_dev, 0.0);
        assert_eq!(s.p01, 3.0);
        assert_eq!(s.p99, 3.0);
    }

    #[test]
    fn summary_ignores_non_finite() {
        let s = summarize(&[1.0, f64::NAN, 3.0]).unwrap();
        assert_eq!(s.count, 2);
        assert!(summarize(&[f64::NAN]).is_none());
    }

    #[test]
    fn percentiles_interpolate() {
        let v: Vec<f64> = (1..=101).map(|i| i as f64).collect();
        assert!(close(percentile_sorted(&v, 0.0), 1.0, 1e-12));
        assert!(close(percentile_sorted(&v, 1.0), 2.0, 1e-12));
        assert!(close(percentile_sorted(&v, 95.0), 96.0, 1e-12));
        assert!(close(percentile_sorted(&v, 100.0), 101.0, 1e-12));
        assert!(close(percentile_sorted(&[10.0, 20.0], 25.0), 12.5, 1e-12));
        assert_eq!(median(&[5.0, 1.0, 3.0]), Some(3.0));
    }

    #[test]
    fn line_fit_exact() {
        let x: Vec<f64> = (0..10).map(|i| i as f64).collect();
        let y: Vec<f64> = x.iter().map(|v| 3.0 + 2.0 * v).collect();
        let f = fit_line(&x, &y).unwrap();
        assert!(close(f.slope, 2.0, 1e-12));
        assert!(close(f.intercept, 3.0, 1e-9));
        assert!(f.slope_std_err < 1e-9);
        assert!(f.residual_std < 1e-9);
    }

    #[test]
    fn line_fit_large_offsets_and_noise() {
        // Large x offset, small slope difference: the drift case.
        let x: Vec<f64> = (0..1000).map(|i| 1.0e6 + i as f64 * 0.04).collect();
        let y: Vec<f64> = x
            .iter()
            .enumerate()
            .map(|(i, v)| v * (1.0 + 50e-6) + if i % 2 == 0 { 0.001 } else { -0.001 })
            .collect();
        let f = fit_line(&x, &y).unwrap();
        assert!(close((f.slope - 1.0) * 1e6, 50.0, 0.5), "slope {}", f.slope);
        assert!(close(f.residual_std, 0.001, 1e-4));
    }

    #[test]
    fn line_fit_degenerate() {
        assert!(fit_line(&[1.0, 2.0], &[1.0, 2.0]).is_none());
        assert!(fit_line(&[1.0, 1.0, 1.0], &[1.0, 2.0, 3.0]).is_none());
    }

    #[test]
    fn gaps_counted() {
        let nominal = 40.0;
        let iv = [40.0, 41.0, 39.0, 80.0, 40.0, 120.0, 59.0, 60.0];
        let g = count_gaps(&iv, nominal);
        // 80 -> 1 missing, 120 -> 2 missing, 59 -> normal jitter, 60 -> rounds to 2 -> 1 missing.
        assert_eq!(g.missing_frames, 4);
        assert_eq!(g.gaps, 3);
        assert_eq!(g.largest_gap_frames, 2);
        assert_eq!(count_gaps(&iv, 0.0).missing_frames, 0);
        assert_eq!(count_gaps(&[], 40.0).gaps, 0);
    }

    #[test]
    fn peak_window() {
        let t = [0.0, 0.5, 0.9, 1.2, 1.3, 3.0];
        let b = [10, 10, 10, 50, 50, 5];
        // Window [0.5, 1.5) holds 10+10+50+50 = 120.
        assert_eq!(peak_window_sum(&t, &b, 1.0), 120);
        assert_eq!(peak_window_sum(&[], &[], 1.0), 0);
        assert_eq!(peak_window_sum(&[0.0], &[7], 1.0), 7);
    }
}
