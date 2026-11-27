//! Achieved precision in realistic cases. Run with
//! `cargo test --test precision -- --nocapture` to see the table.
//! Design goal: 1 ms. Minimum: 10 ms.

mod common;
use common::settings_for;
use timelight::sim::{run_trials, SimParams};

fn case(name: &str, p: &SimParams, tell_pulse: bool, tell_exposure: bool, runs: usize) -> (f64, f64, f64, usize) {
    let s = settings_for(p, tell_pulse, tell_exposure);
    let t = run_trials(p, &s, runs, p.seed).unwrap();
    println!(
        "{name:<58} results {:>3}/{runs:<3} rms error {:>7.3} ms  95% {:>7.3} ms  stated (median) {:>7.3} ms  within 1x {:>3.0}%",
        t.ok(),
        t.rms_error() * 1e3,
        t.abs_error_quantile(0.95) * 1e3,
        t.stated_quantile(0.5) * 1e3,
        t.coverage(1.0) * 100.0
    );
    (t.rms_error(), t.abs_error_quantile(0.95), t.stated_quantile(0.5), t.ok())
}

/// "Moderate noise": LED adds 150 to a background of 20, noise 3 per frame
/// on the patch mean, 2 ms timestamp jitter, 30 ppm camera clock, 1% frames
/// dropped. Full-frame exposure (as a meteor camera uses at night).
fn realistic(duration: f64, seed: u64) -> SimParams {
    SimParams { duration, seed, ..SimParams::default() }
}

#[test]
fn realistic_60_seconds() {
    let p = realistic(60.0, 100);
    let (rms, q95, _, ok) = case("60 s, 25 fps, pulse length given", &p, true, false, 40);
    assert_eq!(ok, 40);
    assert!(rms < 0.3e-3 && q95 < 0.5e-3, "rms {rms} q95 {q95}");
    let (rms, _, _, ok) = case("60 s, 25 fps, nothing given", &p, false, false, 40);
    assert!(ok >= 32);
    assert!(rms < 3e-3, "rms {rms}");
    let p2 = SimParams { exposure: Some(0.020), ..realistic(60.0, 200) };
    let (_, q95, _, ok) = case("60 s, 25 fps, 20 ms exposure, pulse given", &p2, true, false, 40);
    assert!(ok >= 32);
    assert!(q95 < 10e-3);
    let p3 = SimParams { readout: 0.030, patch_row: 2100.0, ..realistic(60.0, 300) };
    let (rms, _, _, _) = case("60 s, 25 fps, rolling shutter 30 ms, patch at bottom", &p3, true, false, 40);
    assert!(rms < 0.3e-3);
}

#[test]
fn realistic_10_minutes() {
    let p = realistic(600.0, 400);
    let (rms, q95, _, ok) = case("10 min, 25 fps, pulse length given", &p, true, false, 10);
    assert_eq!(ok, 10);
    assert!(rms < 0.1e-3 && q95 < 0.2e-3, "rms {rms} q95 {q95}");
    let (rms, _, _, ok) = case("10 min, 25 fps, nothing given", &p, false, false, 5);
    assert!(ok >= 4);
    assert!(rms < 1e-3, "rms {rms}");
}

#[test]
fn noisy_and_faint() {
    let p = SimParams { led: 40.0, noise: 8.0, ..realistic(60.0, 500) };
    let (_, q95, _, ok) = case("60 s, faint LED (40) and noise 8, pulse given", &p, true, false, 30);
    assert!(ok >= 27);
    assert!(q95 < 3e-3);
}
