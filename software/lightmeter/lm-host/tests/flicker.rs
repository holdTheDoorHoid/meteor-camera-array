//! Flicker removal on synthetic data where the answer is known exactly.

use lm_host::curve::{remove_flicker, summarise, Mains};

const RATE: f64 = 2000.0;

/// Lamp flicker at twice the mains frequency, with harmonics. `f2` is the
/// flicker fundamental (e.g. 120.013 Hz for 60.0065 Hz mains).
fn flicker(t: f64, f2: f64, amp: f64) -> f64 {
    let p = 2.0 * std::f64::consts::PI * f2 * t;
    amp * (p.cos() + 0.4 * (2.0 * p + 1.0).cos() + 0.15 * (3.0 * p + 2.0).cos() + 0.1 * (9.0 * p).cos())
}

/// A fast-rising event with a flare: what the curve should come out as.
fn event(t: f64) -> f64 {
    let base = if t > 4.0 { 50e-9 * (-(t - 4.4).powi(2) / (2.0 * 0.15f64.powi(2))).exp() } else { 0.0 };
    let flare = if t > 4.5 { 40e-9 * (-(t - 4.5) / 0.01).exp() } else { 0.0 };
    base + flare
}

fn lcg(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*seed >> 11) as f64 / (1u64 << 53) as f64) - 0.5
}

fn series(seconds: f64, f2: f64, with_event: bool) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = (seconds * RATE) as usize;
    let mut seed = 7;
    let (mut t, mut x, mut truth) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..n {
        let ti = i as f64 / RATE;
        let sky = 8e-9 * (1.0 + 0.01 * (ti / 3.0).sin());
        let ev = if with_event { event(ti) } else { 0.0 };
        t.push(ti);
        truth.push(sky + ev);
        x.push(sky + ev + flicker(ti, f2, 1e-9) + 0.02e-9 * lcg(&mut seed));
    }
    (t, x, truth)
}

fn rms(v: impl Iterator<Item = f64>) -> f64 {
    let (mut s, mut n) = (0.0, 0);
    for x in v {
        s += x * x;
        n += 1;
    }
    (s / n.max(1) as f64).sqrt()
}

#[test]
fn quiet_sky_flicker_removed_by_over_95_percent() {
    for f2 in [120.0, 120.013, 119.98, 100.0, 100.02] {
        let (t, x, truth) = series(8.0, f2, false);
        let c = remove_flicker(&t, &x, 6000, Mains::Auto);
        let found = c.flicker_hz.unwrap();
        assert!((found - f2).abs() < 0.01, "found {found} for {f2}");
        // after the training part, compare the cleaned signal to the truth
        let before = rms((6000..t.len()).map(|i| x[i] - truth[i]));
        let after = rms((6000..t.len()).map(|i| c.clean[i] - truth[i]));
        let removed = 1.0 - after / before;
        eprintln!("flicker {f2} Hz: found {found:.4} Hz, residual {:.1}% ({:.2e} -> {:.2e} A)", 100.0 * (1.0 - removed), before, after);
        assert!(removed > 0.95, "only {:.1}% removed at {f2} Hz", removed * 100.0);
    }
}

#[test]
fn event_is_kept_and_template_frozen_during_it() {
    let (t, x, truth) = series(7.0, 120.013, true);
    let train_end = 3 * 2000;
    let c = remove_flicker(&t, &x, train_end, Mains::Hz60);
    // template was frozen while the event was in progress
    assert!(c.in_event[(4.4 * RATE) as usize]);
    assert!(!c.in_event[(3.2 * RATE) as usize]);
    // the event comes through unchanged apart from a small residual flicker
    let err = rms((train_end..t.len()).map(|i| c.clean[i] - truth[i]));
    let peak = event(4.4) + 40e-9;
    eprintln!("event: residual error {:.2e} A against an event peak of {:.2e} A", err, peak);
    assert!(err < 0.01 * peak, "residual {err}");
    // summary: peak time and rise
    let sig: Vec<f64> = c.clean.iter().map(|v| v - c.background).collect();
    let s = summarise(&t, &sig, train_end).unwrap();
    assert!((s.peak_t - 4.5).abs() < 0.005, "peak at {}", s.peak_t);
    assert!(s.rise_s.unwrap() > 0.0);
}

#[test]
fn too_little_training_data_skips_removal_without_failing() {
    let (t, x, _) = series(2.0, 120.0, false);
    let c = remove_flicker(&t, &x, 100, Mains::Auto);
    assert!(c.flicker_hz.is_none());
    assert_eq!(c.clean.len(), x.len());
}

#[test]
fn missing_samples_are_bridged() {
    let (t, mut x, truth) = series(6.0, 120.0, false);
    for i in (7000..7400).step_by(3) {
        x[i] = f64::NAN;
    }
    let c = remove_flicker(&t, &x, 6000, Mains::Auto);
    assert!(c.clean.iter().all(|v| v.is_finite()));
    let after = rms((6000..t.len()).filter(|i| x[*i].is_finite()).map(|i| c.clean[i] - truth[i]));
    assert!(after < 0.1e-9, "{after}");
}
