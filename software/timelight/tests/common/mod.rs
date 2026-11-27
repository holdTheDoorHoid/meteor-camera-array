#![allow(dead_code)]
use timelight::estimate::{estimate, Estimate, Settings};
use timelight::sim::{simulate, SimParams, SimTruth};

/// Settings matching a simulation, telling the estimator what a builder
/// would know: frame rate, rolling-shutter geometry and, optionally, the
/// pulse length and exposure.
pub fn settings_for(p: &SimParams, tell_pulse: bool, tell_exposure: bool) -> Settings {
    let period = 1.0 / p.fps / (1.0 + p.drift_ppm * 1e-6);
    Settings {
        fps: Some(p.fps),
        exposure: if tell_exposure { Some(p.exposure.unwrap_or(period).min(period)) } else { None },
        pulse: if tell_pulse { Some(p.pulse) } else { None },
        readout: p.readout,
        patch_row: p.patch_row,
        rows: p.rows,
        reference_row: p.reference_row,
        saturation: p.saturation,
        ..Settings::default()
    }
}

pub fn run(p: &SimParams, s: &Settings) -> (Estimate, SimTruth, f64) {
    let (obs, truth) = simulate(p).expect("simulate");
    let e = estimate(&obs, s).expect("estimate");
    let true_off = truth.offset_at(p, e.t_centre);
    (e, truth, true_off)
}
