//! Simulator: produce a series (timestamp, patch brightness, background
//! brightness) from stated true parameters, deterministically from a seed.

use crate::estimate::Observation;
use crate::model::lit_fraction;
use crate::rng::Rng;

/// True parameters of a simulated recording. Times in seconds.
#[derive(Debug, Clone)]
pub struct SimParams {
    /// Nominal frame rate (frames per second).
    pub fps: f64,
    /// Exposure time; `None` means the whole frame period.
    pub exposure: Option<f64>,
    /// Time for the sensor to read out from the top row to the bottom row.
    pub readout: f64,
    /// Row of the LED patch (0 = top) and the image height in rows.
    pub patch_row: f64,
    pub rows: f64,
    /// Row the offset is referenced to (0 = top row).
    pub reference_row: f64,
    /// GPS pulse (LED on) length.
    pub pulse: f64,
    /// True offset: recorded timestamp minus true mid-exposure of the
    /// reference row, at the start of the recording. Positive = timestamps late.
    pub offset: f64,
    /// Slow change of the offset, seconds per second.
    pub offset_trend: f64,
    /// A sudden jump in the offset (e.g. a buffer added) at `jump_at` seconds
    /// after the start.
    pub jump: f64,
    pub jump_at: f64,
    /// Camera clock error against GPS in parts per million (positive = camera
    /// runs fast, frames come slightly more often than nominal).
    pub drift_ppm: f64,
    /// Standard deviation of the random error on each recorded timestamp.
    pub jitter: f64,
    /// Standard deviation of the noise on the patch mean and the reference mean.
    pub noise: f64,
    pub ref_noise: f64,
    /// Background level, and a slow sinusoidal wander of it (amplitude).
    pub background: f64,
    pub background_wander: f64,
    /// Brightness added by an LED that is on for the whole exposure.
    pub led: f64,
    /// Highest value a pixel can record.
    pub saturation: f64,
    /// Probability that any one frame is missing.
    pub drop_prob: f64,
    /// Recording length.
    pub duration: f64,
    /// Where the first frame's exposure starts within the UTC second; `None` =
    /// random (from the seed).
    pub start_phase: Option<f64>,
    /// Whole UTC second at which the recording starts.
    pub start_epoch: i64,
    pub seed: u64,
    /// Write the camera's true frame counter as a `frame` column.
    pub frame_numbers: bool,
    /// Optional: the light is a large out-of-focus glow summed over many
    /// pixels (see [`crate::glow`]). When set, `led` is the glow's peak
    /// brightness, `background` the sky level, and the patch and reference
    /// values (and their noise) come from the glow model; `patch_row`,
    /// `noise` and `ref_noise` are not used. Off (`None`) by default.
    pub glow: Option<std::sync::Arc<crate::glow::GlowSim>>,
}

impl Default for SimParams {
    fn default() -> Self {
        SimParams {
            fps: 25.0,
            exposure: None,
            readout: 0.0,
            patch_row: 0.0,
            rows: 2160.0,
            reference_row: 0.0,
            pulse: 0.100,
            offset: 0.120,
            offset_trend: 0.0,
            jump: 0.0,
            jump_at: 0.0,
            drift_ppm: 30.0,
            jitter: 0.002,
            noise: 3.0,
            ref_noise: 1.0,
            background: 20.0,
            background_wander: 0.0,
            led: 150.0,
            saturation: 255.0,
            drop_prob: 0.01,
            duration: 60.0,
            start_phase: None,
            start_epoch: 1_800_000_000,
            seed: 1,
            frame_numbers: false,
            glow: None,
        }
    }
}

/// What the simulator knows to be true, for comparing against an estimate.
#[derive(Debug, Clone)]
pub struct SimTruth {
    pub exposure: f64,
    pub pulse: f64,
    pub frame_period: f64,
    pub start_time: f64,
    pub frames_dropped: usize,
}

impl SimTruth {
    /// The true offset (reference row) at absolute time `t`, ignoring jitter.
    pub fn offset_at(&self, p: &SimParams, t: f64) -> f64 {
        let dt = t - self.start_time;
        p.offset + p.offset_trend * dt + if p.jump != 0.0 && dt >= p.jump_at { p.jump } else { 0.0 }
    }
}

pub fn validate(p: &SimParams) -> Result<(), String> {
    let period = 1.0 / p.fps;
    if !(p.fps > 0.0 && p.fps <= 10000.0) {
        return Err("frame rate must be between 0 and 10000 frames per second".into());
    }
    if let Some(e) = p.exposure {
        if !(e > 0.0 && e <= period * 1.000001) {
            return Err(format!(
                "exposure must be more than 0 and at most one frame period ({:.3} ms)",
                period * 1e3
            ));
        }
    }
    if !(p.pulse > 0.0 && p.pulse < 1.0) {
        return Err("pulse length must be between 0 and 1000 ms".into());
    }
    if !(p.rows > 0.0) || p.patch_row < 0.0 || p.patch_row > p.rows || p.reference_row < 0.0 || p.reference_row > p.rows {
        return Err("patch row and reference row must lie between 0 and the number of rows".into());
    }
    if p.readout < 0.0 || p.readout > 1.0 {
        return Err("readout time must be between 0 and 1000 ms".into());
    }
    if !(p.duration > 0.0 && p.duration <= 86400.0) {
        return Err("duration must be between 0 and 86400 seconds".into());
    }
    if !(0.0..1.0).contains(&p.drop_prob) {
        return Err("dropped-frame fraction must be at least 0 and less than 1".into());
    }
    for (v, n) in [(p.jitter, "jitter"), (p.noise, "noise"), (p.ref_noise, "reference noise"), (p.saturation, "saturation")] {
        if !(v >= 0.0) || !v.is_finite() {
            return Err(format!("{n} must be zero or positive"));
        }
    }
    if p.drift_ppm.abs() > 10000.0 {
        return Err("clock drift must be within +/-10000 ppm".into());
    }
    if let Some(g) = &p.glow {
        if !(g.scale > 0.0 && g.scale.is_finite()) {
            return Err("the glow's output scale must be more than 0".into());
        }
        if !(p.led >= 0.0) || p.background + p.led >= p.saturation {
            return Err("the glow model does not handle saturation: sky plus peak brightness must stay below the saturation level".into());
        }
        if (g.model.spec.height as f64 - p.rows).abs() > 0.5 {
            return Err("the glow picture height must equal the number of rows".into());
        }
    }
    Ok(())
}

/// Run the simulation.
pub fn simulate(p: &SimParams) -> Result<(Vec<Observation>, SimTruth), String> {
    validate(p)?;
    let mut rng = Rng::new(p.seed);
    let nominal = 1.0 / p.fps;
    let period = nominal / (1.0 + p.drift_ppm * 1e-6);
    let e = p.exposure.unwrap_or(period).min(period);
    let phase = match p.start_phase {
        Some(ph) => ph.rem_euclid(1.0),
        None => rng.uniform(),
    };
    // Work relative to the integer start second for precision.
    let base = p.start_epoch as f64;
    let s0 = phase; // row-0 exposure start of frame 0, relative to base
    let shift_patch = p.readout * p.patch_row / p.rows;
    let shift_ref = p.readout * p.reference_row / p.rows;
    let n_frames = (p.duration / period).floor() as usize;
    let mut out = Vec::with_capacity(n_frames);
    let mut dropped = 0usize;
    let truth = SimTruth { exposure: e, pulse: p.pulse, frame_period: period, start_time: base + s0, frames_dropped: 0 };
    for n in 0..n_frames {
        // Draw every random number every frame so the drop setting does not
        // change the other random values.
        let u_drop = rng.uniform();
        let z_jit = rng.normal();
        let z_patch = rng.normal();
        let z_ref = rng.normal();
        if u_drop < p.drop_prob {
            dropped += 1;
            continue;
        }
        let s_n = s0 + n as f64 * period;
        let c_patch = s_n + shift_patch + 0.5 * e;
        let c_ref = s_n + shift_ref + 0.5 * e;
        let off = truth.offset_at(p, base + c_ref);
        let tau = base + c_ref + off + p.jitter * z_jit;
        let bg = p.background
            + p.background_wander * (2.0 * std::f64::consts::PI * (c_ref - s0) / 300.0).sin();
        let (patch, reference) = match &p.glow {
            None => {
                let f = lit_fraction(c_patch, e, p.pulse).f;
                ((bg + p.led * f + p.noise * z_patch).clamp(0.0, p.saturation), (bg + p.ref_noise * z_ref).clamp(0.0, p.saturation))
            }
            Some(g) => {
                // Top row's exposure centre, then each row of the glow later by its readout delay.
                let (lit, shot) = g.model.lit(s_n + 0.5 * e, e, p.pulse, p.readout);
                let (a, b) = g.model.frame(bg, p.led, lit, shot, &mut rng);
                (a * g.scale, b * g.scale)
            }
        };
        out.push(Observation { t: tau, patch, background: Some(reference), frame: if p.frame_numbers { Some(n as i64) } else { None } });
    }
    let mut truth = truth;
    truth.frames_dropped = dropped;
    Ok((out, truth))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic() {
        let p = SimParams::default();
        let (a, _) = simulate(&p).unwrap();
        let (b, _) = simulate(&p).unwrap();
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(x.t, y.t);
            assert_eq!(x.patch, y.patch);
        }
        let mut q = p.clone();
        q.seed = 2;
        let (c, _) = simulate(&q).unwrap();
        assert!(a.iter().zip(&c).any(|(x, y)| x.patch != y.patch));
    }

    #[test]
    fn led_lights_the_right_frames() {
        let p = SimParams { noise: 0.0, jitter: 0.0, drop_prob: 0.0, drift_ppm: 0.0, offset: 0.0, start_phase: Some(0.0), ..Default::default() };
        let (obs, _) = simulate(&p).unwrap();
        // Frame 0 exposes [0, 40 ms): fully lit. Frame 2 exposes [80, 120): half lit.
        assert!((obs[0].patch - 170.0).abs() < 1e-9);
        assert!((obs[2].patch - 95.0).abs() < 1e-9);
        assert!((obs[3].patch - 20.0).abs() < 1e-9);
        assert!((obs[0].t - (1_800_000_000.0 + 0.02)).abs() < 1e-6);
    }
}

/// Summary of many simulate-then-estimate runs.
#[derive(Debug, Clone, Default)]
pub struct TrialSummary {
    pub runs: usize,
    /// Count of each status code.
    pub statuses: Vec<(String, usize)>,
    /// Over runs with status ok: errors (estimate - truth) and stated
    /// uncertainties, seconds.
    pub errors: Vec<f64>,
    pub stated: Vec<f64>,
    /// One line per run: seed, status, error and stated uncertainty (ms).
    pub lines: Vec<String>,
}

impl TrialSummary {
    pub fn ok(&self) -> usize {
        self.errors.len()
    }
    /// Fraction of ok runs whose error is within k times the stated uncertainty.
    pub fn coverage(&self, k: f64) -> f64 {
        if self.errors.is_empty() {
            return f64::NAN;
        }
        self.errors.iter().zip(&self.stated).filter(|(e, s)| e.abs() <= k * **s).count() as f64 / self.errors.len() as f64
    }
    pub fn rms_error(&self) -> f64 {
        if self.errors.is_empty() {
            return f64::NAN;
        }
        (self.errors.iter().map(|e| e * e).sum::<f64>() / self.errors.len() as f64).sqrt()
    }
    fn quantile(v: &[f64], q: f64) -> f64 {
        if v.is_empty() {
            return f64::NAN;
        }
        let mut w: Vec<f64> = v.to_vec();
        w.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        w[((w.len() - 1) as f64 * q).round() as usize]
    }
    pub fn abs_error_quantile(&self, q: f64) -> f64 {
        Self::quantile(&self.errors.iter().map(|e| e.abs()).collect::<Vec<_>>(), q)
    }
    pub fn stated_quantile(&self, q: f64) -> f64 {
        Self::quantile(&self.stated, q)
    }
    pub fn worst_ratio(&self) -> f64 {
        self.errors.iter().zip(&self.stated).map(|(e, s)| e.abs() / s).fold(0.0, f64::max)
    }
    pub fn count(&self, code: &str) -> usize {
        self.statuses.iter().find(|(c, _)| c == code).map_or(0, |x| x.1)
    }
}

/// Apply `f` to every item on all processor cores; results in item order.
/// Each item is independent, so the results are exactly those of a plain loop.
pub fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(items.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<Option<R>> = (0..items.len()).map(|_| None).collect();
    let slots = std::sync::Mutex::new(&mut out);
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= items.len() {
                    break;
                }
                let r = f(&items[i]);
                if let Ok(mut g) = slots.lock() {
                    g[i] = Some(r);
                }
            });
        }
    });
    out.into_iter().map(|r| r.expect("every item is processed")).collect()
}

/// Simulate `runs` recordings (seeds `first_seed..`) and estimate each one.
/// The start phase is random per run unless fixed in `p`. Runs use all cores.
pub fn run_trials(
    p: &SimParams,
    s: &crate::estimate::Settings,
    runs: usize,
    first_seed: u64,
) -> Result<TrialSummary, String> {
    let mut sum = TrialSummary { runs, ..Default::default() };
    let seeds: Vec<u64> = (0..runs as u64).map(|k| first_seed + k).collect();
    let results = par_map(&seeds, |&seed| -> Result<(SimParams, crate::estimate::Estimate, SimTruth), String> {
        let mut q = p.clone();
        q.seed = seed;
        let (obs, truth) = simulate(&q)?;
        let est = crate::estimate::estimate(&obs, s)?;
        Ok((q, est, truth))
    });
    for r in results {
        let (q, est, truth) = r?;
        let code = est.status.code().to_string();
        match sum.statuses.iter_mut().find(|(c, _)| *c == code) {
            Some(e) => e.1 += 1,
            None => sum.statuses.push((code, 1)),
        }
        let true_off = truth.offset_at(&q, est.t_centre);
        if let (Some(o), Some(u)) = (est.offset, est.uncertainty) {
            let err = o - true_off;
            sum.errors.push(err);
            sum.stated.push(u);
        }
        let g = est.best_guess.map_or(f64::NAN, |g| (g - true_off) * 1e3);
        let gu = est.best_guess_uncertainty.map_or(f64::NAN, |u| u * 1e3);
        sum.lines.push(format!(
            "seed {:>6}  {:<26} error {:>9.3} ms  stated {:>8.3} ms  exposure {:>7.3} ms  pulse {:>7.3} ms",
            q.seed,
            est.status.code(),
            g,
            gu,
            est.exposure.unwrap_or(f64::NAN) * 1e3,
            est.pulse.unwrap_or(f64::NAN) * 1e3
        ));
    }
    Ok(sum)
}
