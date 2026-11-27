//! Inject known offsets across many combinations of exposure, rolling-shutter
//! shift, clock drift, noise and dropped frames, and check that the estimate
//! lands within its own stated uncertainty at the expected rate, and that no
//! accepted result is confidently wrong.

mod common;
use common::{run, settings_for};
use timelight::rng::Rng;
use timelight::sim::{par_map, SimParams};

struct Tally {
    ok: usize,
    total: usize,
    within1: usize,
    within2: usize,
    within3: usize,
    worst: f64,
    worst_case: String,
}

fn sweep(tell_pulse: bool, seeds_per_combo: u64, seed_base: u64) -> Tally {
    let mut t = Tally { ok: 0, total: 0, within1: 0, within2: 0, within3: 0, worst: 0.0, worst_case: String::new() };
    let mut rng = Rng::new(seed_base);
    let period = 0.04;
    let mut seed = seed_base * 1000;
    // The cases, in the same order and with the same random offsets as a
    // plain nested loop; they are then run on all cores.
    let mut cases = Vec::new();
    for &exp in &[None, Some(0.75 * period), Some(0.5 * period)] {
        for &(readout, row) in &[(0.0, 0.0), (0.025, 1900.0)] {
            for &drift in &[-40.0, 0.0, 30.0] {
                for &noise in &[2.0, 6.0] {
                    for &drop in &[0.0, 0.05] {
                        for _ in 0..seeds_per_combo {
                            seed += 1;
                            let offset = -0.3 + 0.7 * rng.uniform();
                            let p = SimParams {
                                exposure: exp,
                                readout,
                                patch_row: row,
                                drift_ppm: drift,
                                noise,
                                drop_prob: drop,
                                offset,
                                seed,
                                ..SimParams::default()
                            };
                            cases.push(p);
                        }
                    }
                }
            }
        }
    }
    let results = par_map(&cases, |p| {
        let s = settings_for(p, tell_pulse, false);
        let (e, _, truth) = run(p, &s);
        (e.offset, e.uncertainty, truth)
    });
    for (p, (offset, unc, truth)) in cases.iter().zip(results) {
        t.total += 1;
        if let (Some(o), Some(u)) = (offset, unc) {
            t.ok += 1;
            let r = (o - truth).abs() / u;
            t.within1 += (r <= 1.0) as usize;
            t.within2 += (r <= 2.0) as usize;
            t.within3 += (r <= 3.0) as usize;
            if r > t.worst {
                t.worst = r;
                t.worst_case = format!(
                    "seed {} exposure {:?} readout {} drift {} noise {} drop {}: error {:.3} ms, stated {:.3} ms",
                    p.seed,
                    p.exposure,
                    p.readout,
                    p.drift_ppm,
                    p.noise,
                    p.drop_prob,
                    (o - truth) * 1e3,
                    u * 1e3
                );
            }
        }
    }
    t
}

fn report_and_check(name: &str, t: &Tally, min_ok_fraction: f64) {
    let f = |k: usize| k as f64 / t.ok.max(1) as f64;
    println!(
        "{name}: {} of {} gave a result; within 1x stated uncertainty {:.0}%, 2x {:.0}%, 3x {:.0}%; worst ratio {:.2} ({})",
        t.ok,
        t.total,
        100.0 * f(t.within1),
        100.0 * f(t.within2),
        100.0 * f(t.within3),
        t.worst,
        t.worst_case
    );
    assert!(t.ok as f64 >= min_ok_fraction * t.total as f64, "{name}: too few results");
    // A standard uncertainty should contain the truth about 68% of the time;
    // we accept anything from 60% (slightly optimistic) upward, because in
    // flat-valley cases the stated value is deliberately conservative.
    assert!(f(t.within1) >= 0.60, "{name}: 1-sigma coverage {:.2}", f(t.within1));
    assert!(f(t.within2) >= 0.90, "{name}: 2-sigma coverage {:.2}", f(t.within2));
    assert!(f(t.within3) >= 0.97, "{name}: 3-sigma coverage {:.2}", f(t.within3));
    assert!(t.worst < 5.0, "{name}: a confidently wrong result: {}", t.worst_case);
}

#[test]
fn sweep_with_pulse_length_known() {
    let t = sweep(true, 2, 11);
    report_and_check("pulse known", &t, 0.85);
}

#[test]
fn sweep_with_nothing_known() {
    let t = sweep(false, 1, 12);
    // Without the pulse length, more short-exposure runs are honestly
    // reported as undetermined; those that give a result must still be right.
    report_and_check("nothing known", &t, 0.6);
}

#[test]
fn other_frame_rates() {
    // 30, 50 and 60 frames per second with full and partial exposures.
    let mut fails = Vec::new();
    let mut n_ok = 0;
    let mut n = 0;
    for &fps in &[30.0, 50.0, 60.0] {
        for &ek in &[1.0, 0.6] {
            for seed in 0..4u64 {
                let p = SimParams { fps, exposure: Some(ek / fps * 0.9999), seed: 500 + seed + (fps as u64) * 10, offset: 0.2, ..SimParams::default() };
                let s = settings_for(&p, true, false);
                let (e, _, truth) = run(&p, &s);
                n += 1;
                if let (Some(o), Some(u)) = (e.offset, e.uncertainty) {
                    n_ok += 1;
                    if (o - truth).abs() > 4.0 * u {
                        fails.push(format!("fps {fps} exp {ek}: err {:.3} stated {:.3}", (o - truth) * 1e3, u * 1e3));
                    }
                }
            }
        }
    }
    println!("other frame rates: {n_ok} of {n} gave a result");
    assert!(fails.is_empty(), "{fails:?}");
    assert!(n_ok * 10 >= n * 8);
}
