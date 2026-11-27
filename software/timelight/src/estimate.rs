//! The estimator.
//!
//! Model (see README for the full explanation):
//!
//! - The camera makes frames from its own crystal, so the true mid-exposure
//!   time of frame number `n` at the LED patch's row is a straight line,
//!   `c_n = c0 + T * (n - n_mean)`, with `T` the true frame period (which
//!   differs from nominal by the camera clock's drift).
//! - The patch brightness is `B + A * f(c_n; E, P)`, where `f` is the fraction
//!   of the exposure (length `E`) during which the LED (on for `P` at the start
//!   of every UTC second) was lit. Values at the saturation level or at zero
//!   are treated as "at least" / "at most" (censored).
//! - Frame numbers come from the recorded timestamps (rounding the gaps to
//!   whole frame periods), or from a `frame` column if one is supplied.
//! - `c0, T, A, B` and, when not supplied, `E` and `P` are fitted by least
//!   squares (Levenberg-Marquardt) from several starting points found by a
//!   scan. A weak prior ties `T` to the timestamps' own rate.
//! - The offset is the average of (recorded timestamp - true mid-exposure)
//!   over the frames used, corrected from the patch row to the reference row.
//! - The uncertainty of `c0` comes from scanning `c0` and re-fitting all other
//!   parameters at each step (profile likelihood): the half-width of the
//!   region where the misfit rises by less than one unit of noise variance.
//!   This stays honest when the data only bound the answer (for example the
//!   LED edges fell between short exposures). Timestamp jitter adds
//!   `jitter / sqrt(frames)`.
//! - Failure checks: LED invisible, saturated, exposure and pulse length
//!   interchangeable, timestamps unable to count frames, light and timestamps
//!   disagreeing about the frame count, a second solution one or two frames
//!   away, uncertainty too large (phase did not move), and offset too close
//!   to the edge of the allowed whole-second window.

use crate::model::{frac, lit_fraction, lit_fraction_spread};

/// One frame of input.
#[derive(Debug, Clone)]
pub struct Observation {
    /// Recorded timestamp, UTC seconds since 1970.
    pub t: f64,
    /// Mean brightness of the LED patch (0-255 for 8-bit video).
    pub patch: f64,
    /// Mean brightness of a nearby reference patch the LED does not light.
    pub background: Option<f64>,
    /// The camera's own frame counter, if known.
    pub frame: Option<i64>,
}

/// What the user tells the estimator. Times in seconds.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Nominal frame rate, if known (only used as a check and a starting value).
    pub fps: Option<f64>,
    /// Exposure time if known; otherwise estimated.
    pub exposure: Option<f64>,
    /// Pulse (LED on) length if known; otherwise estimated.
    pub pulse: Option<f64>,
    /// Sensor readout time, top row to bottom row (0 = global shutter).
    pub readout: f64,
    /// Row of the centre of the LED patch, the image height in rows, and the
    /// row the reported offset refers to.
    pub patch_row: f64,
    pub rows: f64,
    pub reference_row: f64,
    /// Highest value a pixel can record (values at or above this are clipped).
    pub saturation: f64,
    /// Lowest value (values at or below this are clipped).
    pub floor: f64,
    /// Subtract the reference patch's changes from the LED patch.
    pub use_background: bool,
    /// The offset is assumed to lie in this range (seconds). The light repeats
    /// every second, so it cannot tell offsets a whole second apart.
    pub offset_min: f64,
    pub offset_max: f64,
    /// Results less precise than this are reported as undetermined.
    pub max_uncertainty: f64,
    /// How closely (parts per million) the recording computer's clock rate is
    /// assumed to match GPS. Used as a soft constraint on the frame period.
    pub rate_prior_ppm: f64,
    /// The camera's brightness encoding: recorded = full * (light / full)^(1/gamma).
    /// 1 = linear (no gamma). Values are converted back to linear light
    /// before fitting. The method depends on knowing this; see README.
    pub gamma: f64,
    /// Whether the brightness response (`gamma`) was actually stated by the
    /// user. When false the fit still runs (assuming `gamma`), but no offset
    /// is given: status `brightness_response_unknown`.
    pub response_known: bool,
    /// Allowance for systematic brightness errors that do not average away,
    /// such as video compression, as a fraction of the light's full
    /// brightness. It adds `fraction x exposure` (in quadrature) to the
    /// stated uncertainty. 0 for uncompressed input.
    pub systematic_fraction: f64,
    /// Optional: the light's brightness is a weighted sum over many rows
    /// (a tall glow summed whole), given as (row, weight) pairs. With a
    /// rolling shutter each row is exposed `readout x row / rows` later, so
    /// the summed light switches on gradually; when this list is not empty
    /// the fit models that spread around `patch_row` (which should be the
    /// weighted mean row). Empty (the default) = one row, as before.
    pub row_profile: Vec<(f64, f64)>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            fps: None,
            exposure: None,
            pulse: None,
            readout: 0.0,
            patch_row: 0.0,
            rows: 2160.0,
            reference_row: 0.0,
            saturation: 255.0,
            floor: 0.0,
            use_background: true,
            offset_min: -0.5,
            offset_max: 0.5,
            max_uncertainty: 0.010,
            rate_prior_ppm: 20.0,
            gamma: 1.0,
            response_known: true,
            systematic_fraction: 0.0,
            row_profile: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    TooFewFrames,
    BadTimestamps,
    LedNotVisible,
    Saturated,
    ExposurePulseAmbiguous,
    PhaseStatic,
    AmbiguousFrames,
    AmbiguousSeconds,
    OffsetJumped,
    ResponseUnknown,
    ResponseMismatch,
}

impl Status {
    pub fn code(&self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::TooFewFrames => "too_few_frames",
            Status::BadTimestamps => "bad_timestamps",
            Status::LedNotVisible => "led_not_visible",
            Status::Saturated => "saturated",
            Status::ExposurePulseAmbiguous => "exposure_pulse_ambiguous",
            Status::PhaseStatic => "phase_did_not_move",
            Status::AmbiguousFrames => "ambiguous_whole_frames",
            Status::AmbiguousSeconds => "ambiguous_whole_seconds",
            Status::OffsetJumped => "offset_jumped",
            Status::ResponseUnknown => "brightness_response_unknown",
            Status::ResponseMismatch => "brightness_response_mismatch",
        }
    }
    pub fn is_ok(&self) -> bool {
        *self == Status::Ok
    }
    /// One-sentence advice for a person.
    pub fn advice(&self) -> &'static str {
        match self {
            Status::Ok => "",
            Status::TooFewFrames => "Record for longer: at least 10 seconds, ideally a minute or more.",
            Status::BadTimestamps => "Check the timestamp column: it must be the recording computer's time for each frame, in order, in UTC.",
            Status::LedNotVisible => "Check that the LED is lit by the GPS pulse, that the patch rectangle is on the LED's light, and that the camera is not adjusting exposure or gain automatically.",
            Status::Saturated => "Make the LED dimmer (or the patch larger and fainter) so that a fully lit frame reads about half to two thirds of full scale, not 255.",
            Status::ExposurePulseAmbiguous => "Tell the program either the pulse length (--pulse-ms) or the exposure time (--exposure-ms); with a pulse shorter than one frame the two cannot be told apart.",
            Status::PhaseStatic => "The frames did not drift across the pulse edges enough. Use a longer exposure (ideally the whole frame period), record for longer, give the exposure (--exposure-ms) and pulse length (--pulse-ms) if known, or see the README for a better light pattern.",
            Status::AmbiguousFrames => "The timestamps cannot be trusted to count frames (large jitter, or a jump of whole frames during the recording). Supply the camera's frame counter as a 'frame' column, or split the recording at the jump.",
            Status::OffsetJumped => "The offset changed suddenly during the recording (the recording computer's delay is not steady). Split the recording at the change and measure each part, and find out what changed.",
            Status::ResponseUnknown => "State the camera's brightness response: --gamma 1 if it records brightness linearly (gamma off), or the measured gamma. A wrong or unstated response gives a confidently wrong answer of a few milliseconds.",
            Status::ResponseMismatch => "Check the camera's brightness response (--gamma; is gamma, contrast or 'wide dynamic range' really off?), that automatic exposure and gain are off, and that the light rectangle is short (few rows) so a rolling shutter does not blur it.",
            Status::AmbiguousSeconds => "The light repeats every second, so it cannot tell offsets a whole second apart. Give the range the offset must lie in with --offset-min-ms / --offset-max-ms (less than 1000 ms wide), chosen so the answer is not near either end.",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Estimate {
    pub status: Status,
    /// Why the status is what it is (empty when ok).
    pub reasons: Vec<String>,
    /// Things worth knowing that do not invalidate the result.
    pub warnings: Vec<String>,
    /// Offset (recorded timestamp minus true mid-exposure of the reference
    /// row), seconds, and its standard uncertainty. `None` unless status ok.
    pub offset: Option<f64>,
    pub uncertainty: Option<f64>,
    /// The fit's best value even when the status is not ok (not to be trusted).
    pub best_guess: Option<f64>,
    pub best_guess_uncertainty: Option<f64>,
    pub exposure: Option<f64>,
    pub exposure_uncertainty: Option<f64>,
    pub exposure_supplied: bool,
    pub pulse: Option<f64>,
    pub pulse_uncertainty: Option<f64>,
    pub pulse_supplied: bool,
    pub frames_in: usize,
    pub frames_used: usize,
    pub frames_missing: i64,
    pub frames_saturated: usize,
    /// UTC time (seconds) the offset refers to: the middle of the frames used.
    pub t_centre: f64,
    pub duration: f64,
    /// True frame period measured by the light, and its uncertainty.
    pub frame_period: Option<f64>,
    pub frame_period_uncertainty: Option<f64>,
    /// Camera clock error against GPS relative to the nominal rate, ppm.
    pub camera_ppm: Option<f64>,
    /// How fast the offset changes, seconds per second, and uncertainty.
    pub offset_trend: Option<f64>,
    pub offset_trend_uncertainty: Option<f64>,
    /// Scatter of the recorded timestamps about the fitted true times.
    pub timestamp_jitter: Option<f64>,
    pub led_amplitude: Option<f64>,
    pub background: Option<f64>,
    pub noise: Option<f64>,
    /// Added to the patch-row offset to refer it to the reference row.
    pub readout_correction: f64,
    /// The part of the uncertainty allowed for systematic brightness errors
    /// (`Settings::systematic_fraction` x exposure), seconds.
    pub systematic_allowance: f64,
    pub settings: Settings,
}

impl Estimate {
    fn empty(n: usize, s: &Settings) -> Self {
        Estimate {
            status: Status::Ok,
            reasons: vec![],
            warnings: vec![],
            offset: None,
            uncertainty: None,
            best_guess: None,
            best_guess_uncertainty: None,
            exposure: s.exposure,
            exposure_uncertainty: None,
            exposure_supplied: s.exposure.is_some(),
            pulse: s.pulse,
            pulse_uncertainty: None,
            pulse_supplied: s.pulse.is_some(),
            frames_in: n,
            frames_used: 0,
            frames_missing: 0,
            frames_saturated: 0,
            t_centre: f64::NAN,
            duration: 0.0,
            frame_period: None,
            frame_period_uncertainty: None,
            camera_ppm: None,
            offset_trend: None,
            offset_trend_uncertainty: None,
            timestamp_jitter: None,
            led_amplitude: None,
            background: None,
            noise: None,
            readout_correction: 0.0,
            systematic_allowance: 0.0,
            settings: s.clone(),
        }
    }
    fn fail(mut self, st: Status, why: String) -> Self {
        if self.status == Status::Ok {
            self.status = st;
        }
        self.reasons.push(why);
        self.offset = None;
        self.uncertainty = None;
        self
    }
}

// ---------------------------------------------------------------------------
// Small numerical helpers

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        0.5 * (v[n / 2 - 1] + v[n / 2])
    }
}

/// Least-squares line y = a + b x. Returns (a, b, residual sd, sd of b).
fn fit_line(x: &[f64], y: &[f64]) -> (f64, f64, f64, f64) {
    let n = x.len() as f64;
    let mx = x.iter().sum::<f64>() / n;
    let my = y.iter().sum::<f64>() / n;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for (a, b) in x.iter().zip(y) {
        sxx += (a - mx) * (a - mx);
        sxy += (a - mx) * (b - my);
    }
    let b = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    let a = my - b * mx;
    let mut ss = 0.0;
    for (xi, yi) in x.iter().zip(y) {
        let r = yi - a - b * xi;
        ss += r * r;
    }
    let sd = if n > 2.0 { (ss / (n - 2.0)).sqrt() } else { 0.0 };
    let sdb = if sxx > 0.0 { sd / sxx.sqrt() } else { f64::INFINITY };
    (a, b, sd, sdb)
}

/// Solve a small dense linear system by Gaussian elimination with partial
/// pivoting. Returns None if singular.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    let scale = a.iter().flat_map(|r| r.iter()).fold(0.0f64, |m, v| m.max(v.abs()));
    if !(scale > 0.0) || !scale.is_finite() {
        return None;
    }
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| a[i][col].abs().partial_cmp(&a[j][col].abs()).unwrap_or(std::cmp::Ordering::Equal))?;
        if a[piv][col].abs() <= scale * 1e-15 {
            return None;
        }
        a.swap(col, piv);
        b.swap(col, piv);
        for r in col + 1..n {
            let f = a[r][col] / a[col][col];
            if f != 0.0 {
                for c in col..n {
                    a[r][c] -= f * a[col][c];
                }
                b[r] -= f * b[col];
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut s = b[i];
        for j in i + 1..n {
            s -= a[i][j] * x[j];
        }
        x[i] = s / a[i][i];
    }
    if x.iter().all(|v| v.is_finite()) {
        Some(x)
    } else {
        None
    }
}

/// Inverse of a small symmetric matrix via repeated solves, with diagonal
/// scaling for conditioning. None if singular.
fn invert(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let d: Vec<f64> = (0..n).map(|i| if a[i][i] > 0.0 { 1.0 / a[i][i].sqrt() } else { 1.0 }).collect();
    let scaled: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| a[i][j] * d[i] * d[j]).collect()).collect();
    // Treat a scaled matrix with a tiny pivot as singular.
    let mut inv = vec![vec![0.0; n]; n];
    for k in 0..n {
        let mut e = vec![0.0; n];
        e[k] = 1.0;
        let x = solve(scaled.clone(), e)?;
        for i in 0..n {
            inv[i][k] = x[i] * d[i] * d[k];
        }
    }
    // Reject numerically meaningless inverses.
    for i in 0..n {
        if !(inv[i][i] > 0.0) || inv[i][i] * a[i][i] > 1e12 {
            return None;
        }
    }
    Some(inv)
}

// ---------------------------------------------------------------------------
// The fit

const I_C0: usize = 0;
const I_T: usize = 1;
const I_E: usize = 2;
const I_P: usize = 3;
const I_A: usize = 4;
const I_B: usize = 5;
const NP: usize = 6;
type Params = [f64; NP];

#[derive(Clone, Copy, PartialEq)]
enum Cens {
    None,
    /// Recorded at the top of the scale: true value at least this.
    High(f64),
    /// Recorded at the bottom of the scale: true value at most this.
    Low(f64),
}

struct Data {
    /// Frame number minus its mean.
    x: Vec<f64>,
    y: Vec<f64>,
    cens: Vec<Cens>,
    used: Vec<bool>,
}

struct Fitter {
    free: [bool; NP],
    /// Prior on T: centre and weight (1/sd^2).
    t_prior: f64,
    t_prior_w: f64,
    /// Current estimate of the noise variance (sets the prior's scale).
    noise2: f64,
    e_min: f64,
    /// Rolling-shutter spread of a tall light: (time delay from the patch
    /// row, weight), weights summing to 1. Empty = a single row.
    spread: Vec<(f64, f64)>,
}

struct Eval {
    /// Total objective (data + prior).
    s: f64,
    /// Data part only.
    s_data: f64,
    /// Number of observations contributing.
    n_active: usize,
}

impl Fitter {
    fn predict(&self, p: &Params, x: f64) -> (f64, [f64; NP], f64) {
        let c = p[I_C0] + p[I_T] * x;
        let l = lit_fraction_spread(c, p[I_E], p[I_P], &self.spread);
        let a = p[I_A];
        let pred = p[I_B] + a * l.f;
        (pred, [a * l.dc, a * l.dc * x, a * l.de, a * l.dp, l.f, 1.0], l.f)
    }

    /// Residual (observed - predicted) and whether the observation is active.
    fn resid(y: f64, cens: Cens, pred: f64) -> (f64, bool) {
        match cens {
            Cens::None => (y - pred, true),
            Cens::High(s) => {
                if pred >= s {
                    (0.0, false)
                } else {
                    (s - pred, true)
                }
            }
            Cens::Low(l) => {
                if pred <= l {
                    (0.0, false)
                } else {
                    (l - pred, true)
                }
            }
        }
    }

    fn prior_w(&self) -> f64 {
        self.noise2 * self.t_prior_w
    }

    fn eval(&self, d: &Data, p: &Params, mut jac: Option<(&mut [[f64; NP]; NP], &mut [f64; NP])>) -> Eval {
        let mut s = 0.0;
        let mut n_active = 0;
        for i in 0..d.x.len() {
            if !d.used[i] {
                continue;
            }
            let (pred, g, _) = self.predict(p, d.x[i]);
            let (r, active) = Self::resid(d.y[i], d.cens[i], pred);
            if !active {
                continue;
            }
            n_active += 1;
            s += r * r;
            if let Some((jtj, jtr)) = jac.as_mut() {
                for a in 0..NP {
                    jtr[a] += g[a] * r;
                    for b in a..NP {
                        jtj[a][b] += g[a] * g[b];
                    }
                }
            }
        }
        let w = self.prior_w();
        let dt = self.t_prior - p[I_T];
        let total = s + w * dt * dt;
        if let Some((jtj, jtr)) = jac {
            jtj[I_T][I_T] += w;
            jtr[I_T] += w * dt;
            for a in 0..NP {
                for b in 0..a {
                    jtj[a][b] = jtj[b][a];
                }
            }
        }
        Eval { s: total, s_data: s, n_active }
    }

    fn clamp(&self, p: &mut Params) {
        let t = self.t_prior;
        p[I_T] = p[I_T].clamp(t * (1.0 - 2e-3), t * (1.0 + 2e-3));
        p[I_E] = p[I_E].clamp(self.e_min, p[I_T]);
        p[I_P] = p[I_P].clamp(1e-3, 0.995 - p[I_E]);
        p[I_A] = p[I_A].clamp(-1e6, 1e6);
    }

    /// Levenberg-Marquardt. `fix_c0` holds c0 fixed (for the profile scan).
    fn lm(&self, d: &Data, p0: &Params, fix_c0: bool, max_iter: usize) -> (Params, f64) {
        let mut free: Vec<usize> = (0..NP).filter(|&i| self.free[i]).collect();
        if fix_c0 {
            free.retain(|&i| i != I_C0);
        }
        let mut p = *p0;
        self.clamp(&mut p);
        let mut lambda = 1e-3;
        let mut jtj = [[0.0; NP]; NP];
        let mut jtr = [0.0; NP];
        let mut cur = self.eval(d, &p, Some((&mut jtj, &mut jtr))).s;
        let mut iter = 0;
        while iter < max_iter {
            iter += 1;
            let m = free.len();
            if m == 0 {
                break;
            }
            let mut improved = false;
            for _ in 0..12 {
                let mut a = vec![vec![0.0; m]; m];
                let mut b = vec![0.0; m];
                for (ii, &i) in free.iter().enumerate() {
                    b[ii] = jtr[i];
                    for (jj, &j) in free.iter().enumerate() {
                        a[ii][jj] = jtj[i][j];
                    }
                    let dg = jtj[i][i].max(1e-30);
                    a[ii][ii] = jtj[i][i] + lambda * dg;
                }
                let step = match solve(a, b) {
                    Some(s) => s,
                    None => {
                        lambda *= 10.0;
                        continue;
                    }
                };
                let mut q = p;
                for (ii, &i) in free.iter().enumerate() {
                    q[i] += step[ii];
                }
                self.clamp(&mut q);
                let new = self.eval(d, &q, None).s;
                if new < cur {
                    let gain = cur - new;
                    p = q;
                    lambda = (lambda / 4.0).max(1e-9);
                    let small = gain <= 1e-11 * cur.max(1e-300);
                    cur = new;
                    improved = !small;
                    break;
                } else {
                    lambda *= 5.0;
                    if lambda > 1e12 {
                        break;
                    }
                }
            }
            if !improved {
                break;
            }
            jtj = [[0.0; NP]; NP];
            jtr = [0.0; NP];
            cur = self.eval(d, &p, Some((&mut jtj, &mut jtr))).s;
        }
        (p, cur)
    }

    /// Covariance of the free parameters (excluding ones held at a bound),
    /// scaled by the noise variance. Entries for others are NaN.
    fn covariance(&self, d: &Data, p: &Params) -> [[f64; NP]; NP] {
        let mut jtj = [[0.0; NP]; NP];
        let mut jtr = [0.0; NP];
        self.eval(d, p, Some((&mut jtj, &mut jtr)));
        let mut idx: Vec<usize> = (0..NP).filter(|&i| self.free[i]).collect();
        // Parameters pinned at a bound are treated as fixed.
        if p[I_E] >= p[I_T] * (1.0 - 1e-9) || p[I_E] <= self.e_min * (1.0 + 1e-9) {
            idx.retain(|&i| i != I_E);
        }
        let mut out = [[f64::NAN; NP]; NP];
        let m: Vec<Vec<f64>> = idx.iter().map(|&i| idx.iter().map(|&j| jtj[i][j]).collect()).collect();
        if let Some(inv) = invert(&m) {
            for (a, &i) in idx.iter().enumerate() {
                for (b, &j) in idx.iter().enumerate() {
                    out[i][j] = inv[a][b] * self.noise2;
                }
            }
        } else {
            for &i in &idx {
                out[i][i] = f64::INFINITY;
            }
        }
        out
    }
}

/// Assign camera frame numbers. Returns (frame numbers, recorded period).
fn assign_frames(t: &[f64], frames: Option<Vec<i64>>, fps: Option<f64>) -> Result<(Vec<i64>, f64), (Status, String)> {
    let n = t.len();
    for i in 1..n {
        if t[i] <= t[i - 1] {
            return Err((
                Status::BadTimestamps,
                format!(
                    "the timestamps must increase from frame to frame, but data row {} is not later than data row {}",
                    i + 1,
                    i
                ),
            ));
        }
    }
    if let Some(f) = frames {
        for i in 1..n {
            if f[i] <= f[i - 1] {
                return Err((
                    Status::BadTimestamps,
                    format!("the frame numbers must increase, but data row {} is not larger than data row {}", i + 1, i),
                ));
            }
        }
        let x: Vec<f64> = f.iter().map(|&v| v as f64).collect();
        let (_, b, _, _) = fit_line(&x, t);
        if !(b > 0.0) {
            return Err((Status::BadTimestamps, "the frame numbers and timestamps do not go together".into()));
        }
        return Ok((f, b));
    }
    let mut d: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
    let med = median(&mut d);
    let mut period = med;
    if let Some(fps) = fps {
        let nominal = 1.0 / fps;
        if (med / nominal - 1.0).abs() > 0.1 {
            return Err((
                Status::BadTimestamps,
                format!(
                    "the timestamps are about {:.2} ms apart ({:.3} frames per second), but the frame rate given is {} frames per second",
                    med * 1e3,
                    1.0 / med,
                    fps
                ),
            ));
        }
        period = nominal;
    }
    // Count frames against a slowly updated reference line rather than from
    // gap to gap, so that each timestamp's jitter only has to be smaller than
    // half a frame (not the difference of two jitters).
    let mut idx = vec![0i64; n];
    let mut ambiguous = 0usize;
    for _pass in 0..3 {
        ambiguous = 0;
        let mut reference = t[0];
        let mut n_ref = 0i64;
        let mut prev_frac = 0.0;
        for i in 1..n {
            let q = (t[i] - reference) / period + n_ref as f64;
            let mut k = q.round();
            if (q - k).abs() > 0.4 {
                ambiguous += 1;
            }
            if k <= idx[i - 1] as f64 {
                // Two frames claim the same slot: one of them was stamped far
                // off. Move whichever sits further from its slot.
                ambiguous += 1;
                let prev_floor = if i >= 2 { idx[i - 2] } else { i64::MIN };
                if prev_frac < (q - k) && idx[i - 1] - 1 > prev_floor && k as i64 == idx[i - 1] {
                    idx[i - 1] -= 1;
                } else {
                    k = (idx[i - 1] + 1) as f64;
                }
            }
            prev_frac = q - k;
            idx[i] = k as i64;
            // Move the reference line a little towards this frame.
            let resid = t[i] - (reference + period * (idx[i] - n_ref) as f64);
            reference = reference + period * (idx[i] - n_ref) as f64 + 0.05 * resid.clamp(-0.5 * period, 0.5 * period);
            n_ref = idx[i];
        }
        let x: Vec<f64> = idx.iter().map(|&v| v as f64).collect();
        let (_, b, _, _) = fit_line(&x, t);
        period = b;
    }
    if ambiguous > 2.max(n / 50) {
        return Err((
            Status::AmbiguousFrames,
            format!(
                "{ambiguous} of the timestamps are not close to a whole number of frame periods ({:.2} ms) from their neighbours, so they cannot be used to count frames; their scatter is too large",
                period * 1e3
            ),
        ));
    }
    Ok((idx, period))
}

/// Phase-folded bins: (mean phase, mean brightness, count).
fn fold(d: &Data, t_rec: f64, nb: usize) -> Vec<(f64, f64, f64)> {
    let mut sy = vec![0.0; nb];
    let mut sp = vec![0.0; nb];
    let mut cnt = vec![0.0; nb];
    for i in 0..d.x.len() {
        if !d.used[i] {
            continue;
        }
        let psi = frac(t_rec * d.x[i]);
        let b = ((psi * nb as f64) as usize).min(nb - 1);
        sy[b] += d.y[i];
        sp[b] += psi;
        cnt[b] += 1.0;
    }
    (0..nb).filter(|&b| cnt[b] > 0.0).map(|b| (sp[b] / cnt[b], sy[b] / cnt[b], cnt[b])).collect()
}

/// Best linear (A, B) and misfit for one trial (c0, E, P) on folded bins.
/// Bins at the saturation level `sat` are left out of the linear fit and
/// only penalised if the prediction falls below `sat`.
fn bin_fit(bins: &[(f64, f64, f64)], c0: f64, e: f64, p: f64, sat: f64) -> Option<(f64, f64, f64)> {
    let (mut sw, mut sf, mut sff, mut syy, mut sfy, mut sy1) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut clipped: Vec<(f64, f64)> = Vec::new();
    for &(psi, y, w) in bins {
        let f = lit_fraction(c0 + psi, e, p).f;
        if y >= sat - 1.0 {
            clipped.push((f, w));
            continue;
        }
        sw += w;
        sf += w * f;
        sff += w * f * f;
        sy1 += w * y;
        sfy += w * f * y;
        syy += w * y * y;
    }
    let det = sw * sff - sf * sf;
    if det <= 1e-12 * sw * sw {
        return None;
    }
    let a = (sw * sfy - sf * sy1) / det;
    let b = (sy1 - a * sf) / sw;
    if a <= 0.0 {
        return None;
    }
    let mut s = syy - 2.0 * a * sfy - 2.0 * b * sy1 + a * a * sff + 2.0 * a * b * sf + b * b * sw;
    for (f, w) in clipped {
        let pred = b + a * f;
        if pred < sat {
            s += w * (sat - pred) * (sat - pred);
        }
    }
    Some((s, a, b))
}

/// Scan for starting points: a coarse scan of the whole second (1 ms steps)
/// over a grid of exposures and pulse lengths, then a fine scan (0.25 ms)
/// around the best few. Returns candidate parameter sets, best first.
fn starting_points(d: &Data, t_rec: f64, e_fix: Option<f64>, p_fix: Option<f64>, sat: f64) -> Vec<Params> {
    let coarse = fold(d, t_rec, 1000);
    let fine = fold(d, t_rec, 4000);
    let e_list: Vec<f64> = match e_fix {
        Some(e) => vec![e],
        None => [1.0, 0.8, 0.6, 0.4, 0.2, 0.08].iter().map(|k| k * t_rec).collect(),
    };
    let p_list: Vec<f64> = match p_fix {
        Some(p) => vec![p],
        None => {
            let mut v = Vec::new();
            let mut q = 0.02f64.max(0.25 * t_rec);
            while q <= 0.9 {
                v.push(q);
                q *= 1.25;
            }
            v
        }
    };
    let distinct = |out: &[Params], c: &Params, tol: f64| {
        out.iter().all(|o| {
            let dc = (c[I_C0] - o[I_C0] + 0.5).rem_euclid(1.0) - 0.5;
            dc.abs() > tol || (c[I_E] - o[I_E]).abs() > 0.004 || (c[I_P] - o[I_P]).abs() > 0.004
        })
    };
    let mut cands: Vec<(f64, Params)> = Vec::new();
    for &e in &e_list {
        for &p in &p_list {
            if p + e >= 0.995 {
                continue;
            }
            for k in 0..1000 {
                let c0 = k as f64 * 0.001;
                if let Some((sv, a, b)) = bin_fit(&coarse, c0, e, p, sat) {
                    cands.push((sv, [c0, t_rec, e, p, a, b]));
                }
            }
        }
    }
    cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut seeds: Vec<Params> = Vec::new();
    for (_, c) in &cands {
        if distinct(&seeds, c, 0.004) {
            seeds.push(*c);
        }
        if seeds.len() >= 4 {
            break;
        }
    }
    // Fine scan around each seed.
    let mut refined: Vec<(f64, Params)> = Vec::new();
    for sd in &seeds {
        for k in -8..=8 {
            let c0 = sd[I_C0] + k as f64 * 0.00025;
            if let Some((sv, a, b)) = bin_fit(&fine, c0, sd[I_E], sd[I_P], sat) {
                refined.push((sv, [c0, t_rec, sd[I_E], sd[I_P], a, b]));
            }
        }
    }
    refined.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut out: Vec<Params> = Vec::new();
    for (_, c) in refined {
        if distinct(&out, &c, 0.0015) {
            out.push(c);
        }
        if out.len() >= 6 {
            break;
        }
    }
    if out.is_empty() {
        let mean = fine.iter().map(|b| b.1 * b.2).sum::<f64>() / fine.iter().map(|b| b.2).sum::<f64>().max(1.0);
        out.push([0.0, t_rec, e_list[0], p_list[0], 1.0, mean]);
    }
    out
}

/// Result of the profile scan over c0.
struct Profile {
    /// Mean and standard deviation of c0 - best under the weight
    /// exp(-delta_chi2 / 2) (a flat prior on c0), from the scanned points.
    shift: f64,
    sd: f64,
    /// True if the misfit was still low (delta chi2 < 9) at the scan limit.
    open: bool,
    /// A better solution found during the scan, if any.
    better: Option<(Params, f64)>,
}

/// Scan c0 away from the best fit in both directions, re-fitting every other
/// parameter at each step, out to `limit`. The profile need not be a single
/// smooth bowl: with short exposures it can have flat valleys and side
/// valleys, so the whole scan is integrated rather than reading off the first
/// place where the misfit rises by one.
fn profile(f: &Fitter, d: &Data, best: &Params, s_best: f64, sigma_hint: f64, limit: f64) -> Profile {
    let debug = std::env::var_os("TIMELIGHT_DEBUG").is_some();
    let mut res = Profile { shift: 0.0, sd: limit, open: false, better: None };
    let h0 = if sigma_hint.is_finite() { (sigma_hint / 4.0).clamp(2e-6, 2.5e-4) } else { 2.5e-4 };
    let hmax = 1e-3;
    // (signed distance, delta chi2)
    let mut pts: Vec<(f64, f64)> = vec![(0.0, 0.0)];
    for dir in [-1.0f64, 1.0] {
        let mut p = *best;
        let mut dist = 0.0;
        let mut h = h0;
        let mut prev = 0.0;
        let mut high = 0;
        loop {
            dist += h;
            if dist > limit {
                if prev < 9.0 {
                    res.open = true;
                }
                break;
            }
            p[I_C0] = best[I_C0] + dir * dist;
            let (q, s) = f.lm(d, &p, true, 30);
            p = q;
            let dchi = (s - s_best) / f.noise2;
            if debug {
                eprintln!("profile dir {dir} dist {:.4} ms dchi {dchi:.3} E {:.3} T {:.9} P {:.3}", dist * 1e3, p[I_E] * 1e3, p[I_T], p[I_P] * 1e3);
            }
            if dchi < -0.5 {
                // The scan found a better solution: let the caller restart.
                let (q2, s2) = f.lm(d, &p, false, 200);
                res.better = Some((q2, s2));
                return res;
            }
            pts.push((dir * dist, dchi));
            let change = (dchi - prev).abs();
            if change > 1.0 && h > h0 {
                h = (h * 0.5).max(h0);
            } else if dchi > 16.0 || change < 0.05 {
                h = (h * 1.5).min(hmax);
            }
            prev = dchi;
            // Far up the walls: further points carry no weight. (Separate
            // solutions whole frames away are checked elsewhere.)
            if dchi > 25.0 {
                high += 1;
                if high >= 6 {
                    break;
                }
            } else {
                high = 0;
            }
        }
    }
    pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    // Trapezoid integration of the weight over distance.
    let (mut w0, mut m1, mut m2) = (0.0, 0.0, 0.0);
    for k in 0..pts.len() {
        let left = if k > 0 { pts[k].0 - pts[k - 1].0 } else { 0.0 };
        let right = if k + 1 < pts.len() { pts[k + 1].0 - pts[k].0 } else { 0.0 };
        let w = (-0.5 * pts[k].1.max(0.0)).exp() * 0.5 * (left + right);
        w0 += w;
        m1 += w * pts[k].0;
        m2 += w * pts[k].0 * pts[k].0;
    }
    if w0 > 0.0 {
        // Spread about the best fit (not about the weighted mean), because
        // the best fit is what is reported.
        res.shift = m1 / w0;
        res.sd = (m2 / w0).max(0.0).sqrt();
    }
    res
}

/// True if starting a fit from `p` itself does better than `sv`.
fn k_local_better(f: &Fitter, d: &Data, p: &Params, sv: f64) -> bool {
    f.lm(d, p, false, 100).1 < sv
}

/// Re-fit with the exposure (and, if free, the pulse length) held at each
/// value of a grid across its whole possible range. With short exposures the
/// misfit can have separate valleys at quite different exposures that a local
/// scan never reaches. Returns a better solution if one is found, and the
/// spread of c0 among the grid solutions weighted by exp(-delta_chi2 / 2).
fn nuisance_scan(f: &Fitter, d: &Data, best: &Params, s_best: f64) -> (Option<(Params, f64)>, f64) {
    // Each grid point fixes some parameters at given values.
    let mut grid: Vec<Vec<(usize, f64)>> = Vec::new();
    let t = best[I_T];
    let p_vals = |step: f64| {
        let mut v = Vec::new();
        let mut q = (best[I_P] - 2.0 * t).max(0.002);
        while q <= (best[I_P] + 2.0 * t).min(0.98) {
            v.push(q);
            q += step;
        }
        v
    };
    match (f.free[I_E], f.free[I_P]) {
        (true, true) => {
            // Exposure, pulse length and timing can trade off jointly, in
            // narrow valleys: scan each alone (the other re-fitted) and both
            // together.
            for k in 1..=16 {
                grid.push(vec![(I_E, t * k as f64 / 16.0)]);
            }
            for q in p_vals(t / 8.0) {
                grid.push(vec![(I_P, q)]);
            }
            for k in 1..=8 {
                for q in p_vals(t / 4.0) {
                    grid.push(vec![(I_E, t * k as f64 / 8.0), (I_P, q)]);
                    // Along the diagonal where both grow together.
                    grid.push(vec![(I_E, t * k as f64 / 8.0), (I_P, q + t * k as f64 / 8.0 - best[I_E])]);
                }
            }
        }
        (true, false) => {
            for k in 1..=16 {
                grid.push(vec![(I_E, t * k as f64 / 16.0)]);
            }
        }
        (false, true) => {
            for q in p_vals(t / 8.0) {
                grid.push(vec![(I_P, q)]);
            }
        }
        (false, false) => {}
    }
    if grid.is_empty() {
        return (None, 0.0);
    }
    let mut sub = Fitter { free: f.free, t_prior: f.t_prior, t_prior_w: f.t_prior_w, noise2: f.noise2, e_min: f.e_min, spread: f.spread.clone() };
    let (mut w0, mut m2) = (1.0, 0.0);
    let mut better: Option<(Params, f64)> = None;
    for point in grid {
        sub.free = f.free;
        let mut p = *best;
        for (which, v) in point {
            sub.free[which] = false;
            p[which] = v;
        }
        if p[I_E] + p[I_P] >= 0.995 || p[I_E] > p[I_T] {
            continue;
        }
        // The timing that best suits these values may be far from the
        // current best: try starts across a frame period either side.
        let mut start = p;
        let mut s_start = f64::INFINITY;
        for k in -16..=16 {
            let mut q = p;
            q[I_C0] = best[I_C0] + k as f64 * t / 16.0;
            let v = sub.eval(d, &q, None).s;
            if v < s_start {
                s_start = v;
                start = q;
            }
        }
        let (q, sv) = sub.lm(d, &start, false, 100);
        let (q, sv) = if k_local_better(&sub, d, &p, sv) { sub.lm(d, &p, false, 100) } else { (q, sv) };
        let dchi = (sv - s_best) / f.noise2;
        if dchi < -0.5 && better.as_ref().map_or(true, |b| sv < b.1) {
            better = Some((q, sv));
        }
        let dc = (q[I_C0] - best[I_C0] + 0.5).rem_euclid(1.0) - 0.5;
        let w = (-0.5 * dchi.max(0.0)).exp();
        w0 += w;
        m2 += w * dc * dc;
    }
    if let Some((q, _)) = better {
        let (q2, s2) = f.lm(d, &q, false, 200);
        return (Some((q2, s2)), 0.0);
    }
    (None, (m2 / w0).sqrt())
}

/// Estimate the offset. Errors are returned only for unusable input (bad
/// settings, non-finite numbers); data that cannot determine the answer give
/// an `Estimate` with a non-ok status and an explanation.
/// The rolling-shutter spread of a tall light, from `Settings::row_profile`:
/// rows grouped into steps of at most 1 ms of readout delay, each step
/// given its weighted mean delay relative to `patch_row`. Empty when the
/// profile is empty or the shutter is global.
fn row_spread(s: &Settings) -> Vec<(f64, f64)> {
    let tot: f64 = s.row_profile.iter().map(|r| r.1.max(0.0)).sum();
    if s.row_profile.is_empty() || !(tot > 0.0) || s.readout <= 0.0 || !(s.rows > 0.0) {
        return Vec::new();
    }
    let step = 1.0e-3;
    let mut bins: std::collections::BTreeMap<i64, (f64, f64)> = std::collections::BTreeMap::new();
    for &(row, w) in &s.row_profile {
        if !(w > 0.0) || !row.is_finite() {
            continue;
        }
        let delay = s.readout * (row - s.patch_row) / s.rows;
        let e = bins.entry((delay / step).floor() as i64).or_insert((0.0, 0.0));
        e.0 += w * delay;
        e.1 += w;
    }
    bins.values().map(|&(wd, w)| (wd / w, w / tot)).collect()
}

pub fn estimate(obs: &[Observation], s: &Settings) -> Result<Estimate, String> {
    // ---- validate settings
    if let Some(f) = s.fps {
        if !(f > 0.0 && f <= 10000.0) {
            return Err("the frame rate must be between 0 and 10000 frames per second".into());
        }
    }
    if let Some(e) = s.exposure {
        if !(e > 0.0 && e < 1.0) {
            return Err("the exposure time must be more than 0 and less than 1000 ms".into());
        }
    }
    if let Some(p) = s.pulse {
        if !(p > 0.0 && p < 0.99) {
            return Err("the pulse length must be more than 0 and less than 990 ms".into());
        }
    }
    if !(s.rows > 0.0) || !(0.0..=s.rows).contains(&s.patch_row) || !(0.0..=s.rows).contains(&s.reference_row) {
        return Err("the patch row and reference row must lie between 0 and the number of rows".into());
    }
    if !(0.0..=1.0).contains(&s.readout) {
        return Err("the readout time must be between 0 and 1000 ms".into());
    }
    if !(s.offset_max > s.offset_min) {
        return Err("the largest allowed offset must be greater than the smallest".into());
    }
    if !(s.gamma >= 0.2 && s.gamma <= 5.0) {
        return Err("gamma must be between 0.2 and 5 (1 = linear)".into());
    }
    if !(0.0..=0.1).contains(&s.systematic_fraction) {
        return Err("the systematic (compression) allowance must be between 0 and 0.1 of the light's brightness".into());
    }
    if !(s.max_uncertainty > 0.0) || !(s.rate_prior_ppm > 0.0) || !(s.saturation > s.floor) {
        return Err("max uncertainty and rate prior must be positive, and saturation above the floor".into());
    }
    for (i, o) in obs.iter().enumerate() {
        if !o.t.is_finite() || !o.patch.is_finite() || o.background.map_or(false, |b| !b.is_finite()) {
            return Err(format!("data row {} contains a value that is not a finite number", i + 1));
        }
    }

    // Undo the camera's brightness encoding, if any.
    let linearised: Vec<Observation>;
    let obs: &[Observation] = if s.gamma != 1.0 {
        let full = s.saturation;
        let lin = |v: f64| full * (v.max(0.0) / full).powf(s.gamma);
        linearised = obs
            .iter()
            .map(|o| Observation { t: o.t, patch: if o.patch >= full - 0.5 { o.patch } else { lin(o.patch) }, background: o.background.map(lin), frame: o.frame })
            .collect();
        &linearised
    } else {
        obs
    };
    let n = obs.len();
    let mut est = Estimate::empty(n, s);
    est.readout_correction = s.readout * (s.patch_row - s.reference_row) / s.rows;
    if n < 2 {
        return Ok(est.fail(Status::TooFewFrames, format!("only {n} frame(s) were supplied")));
    }
    let span = obs[n - 1].t - obs[0].t;
    est.duration = span.max(0.0);
    est.t_centre = 0.5 * (obs[0].t + obs[n - 1].t);
    if n < 100 || span < 4.0 {
        return Ok(est.fail(
            Status::TooFewFrames,
            format!("{n} frames covering {span:.1} s were supplied; at least 100 frames and 4 seconds are needed"),
        ));
    }

    // ---- frame numbers
    let t: Vec<f64> = obs.iter().map(|o| o.t).collect();
    let n_frame = obs.iter().filter(|o| o.frame.is_some()).count();
    let frames = if n_frame == n {
        Some(obs.iter().map(|o| o.frame.unwrap_or(0)).collect())
    } else if n_frame == 0 {
        None
    } else {
        return Err("the frame column is filled in on some rows but not others; fill it on all rows or leave it out".into());
    };
    let (idx, t_rec) = match assign_frames(&t, frames, s.fps) {
        Ok(v) => v,
        Err((st, why)) => return Ok(est.fail(st, why)),
    };
    est.frames_missing = idx[n - 1] - idx[0] + 1 - n as i64;
    if est.frames_missing > 0 {
        let pct = 100.0 * est.frames_missing as f64 / (idx[n - 1] - idx[0] + 1) as f64;
        if pct > 5.0 {
            est.warnings.push(format!("{} frames ({pct:.1}%) are missing from the recording", est.frames_missing));
        }
    }
    if let Some(e) = s.exposure {
        if e > t_rec * 1.02 {
            return Err(format!(
                "the exposure given ({:.2} ms) is longer than the frame period ({:.2} ms), which is impossible",
                e * 1e3,
                t_rec * 1e3
            ));
        }
    }
    if let (Some(e), Some(p)) = (s.exposure, s.pulse) {
        if e + p >= 0.99 {
            return Err("exposure plus pulse length must be less than one second".into());
        }
    }

    // ---- brightness, background correction and clipping
    let have_bg = s.use_background && obs.iter().all(|o| o.background.is_some());
    let bg_med = if have_bg {
        median(&mut obs.iter().map(|o| o.background.unwrap_or(0.0)).collect::<Vec<_>>())
    } else {
        0.0
    };
    let mut y = Vec::with_capacity(n);
    let mut cens = Vec::with_capacity(n);
    for o in obs {
        let corr = if have_bg { o.background.unwrap_or(bg_med) - bg_med } else { 0.0 };
        y.push(o.patch - corr);
        cens.push(if o.patch >= s.saturation - 0.5 {
            Cens::High(s.saturation - corr)
        } else if o.patch <= s.floor + 0.5 {
            Cens::Low(s.floor - corr)
        } else {
            Cens::None
        });
    }
    let nbar = idx.iter().map(|&v| v as f64).sum::<f64>() / n as f64;
    let x: Vec<f64> = idx.iter().map(|&v| v as f64 - nbar).collect();
    let tbar = t.iter().sum::<f64>() / n as f64;
    let t_base = tbar.floor();
    let tau: Vec<f64> = t.iter().map(|v| v - t_base).collect();
    let mut data = Data { x, y, cens, used: vec![true; n] };

    // ---- fit
    let e_min = 5e-5;
    let mut fitter = Fitter {
        free: [true, true, s.exposure.is_none(), s.pulse.is_none(), true, true],
        t_prior: t_rec,
        t_prior_w: 1.0 / (s.rate_prior_ppm * 1e-6 * t_rec).powi(2),
        noise2: 1.0,
        e_min,
        spread: row_spread(s),
    };
    let starts = starting_points(&data, t_rec, s.exposure, s.pulse, s.saturation);
    // Initial noise level from the best starting point.
    {
        let e0 = fitter.eval(&data, &starts[0], None);
        fitter.noise2 = (e0.s_data / e0.n_active.max(1) as f64).max(1e-6);
    }
    let mut best = starts[0];
    let mut s_best = f64::INFINITY;
    for st in &starts {
        let (p, sv) = fitter.lm(&data, st, false, 200);
        if sv < s_best {
            s_best = sv;
            best = p;
        }
    }
    let n_free = fitter.free.iter().filter(|&&f| f).count();
    let update_noise = |fitter: &mut Fitter, data: &Data, p: &Params| {
        let e = fitter.eval(data, p, None);
        fitter.noise2 = (e.s_data / (e.n_active as f64 - n_free as f64).max(1.0)).max(1e-6);
    };
    update_noise(&mut fitter, &data, &best);
    // Outlier rejection (e.g. a meteor, aircraft or insect crossing the patch).
    for _ in 0..2 {
        let sd = fitter.noise2.sqrt();
        let mut flagged = Vec::new();
        for i in 0..n {
            if !data.used[i] {
                continue;
            }
            let (pred, _, _) = fitter.predict(&best, data.x[i]);
            let (r, active) = Fitter::resid(data.y[i], data.cens[i], pred);
            if active && r.abs() > 6.0 * sd {
                flagged.push(i);
            }
        }
        if flagged.is_empty() || flagged.len() > n / 50 {
            break;
        }
        for i in flagged {
            data.used[i] = false;
        }
        let (p, _) = fitter.lm(&data, &best, false, 200);
        best = p;
        update_noise(&mut fitter, &data, &best);
    }
    let rejected = data.used.iter().filter(|u| !**u).count();
    if rejected > 0 {
        est.warnings.push(format!("{rejected} frame(s) did not fit the pattern at all and were left out (something crossing the patch?)"));
    }
    s_best = fitter.eval(&data, &best, None).s;
    if std::env::var_os("TIMELIGHT_DEBUG").is_some() {
        let mut v: Vec<(f64, usize)> = (0..n)
            .filter(|&i| data.used[i])
            .map(|i| {
                let (pred, _, _) = fitter.predict(&best, data.x[i]);
                (Fitter::resid(data.y[i], data.cens[i], pred).0, i)
            })
            .collect();
        v.sort_by(|a, b| b.0.abs().partial_cmp(&a.0.abs()).unwrap());
        for (r, i) in v.iter().take(8) {
            let (pred, _, f) = fitter.predict(&best, data.x[*i]);
            eprintln!("resid {r:.2} y {:.2} pred {pred:.2} f {f:.3} cens {}", data.y[*i], !matches!(data.cens[*i], Cens::None));
        }
    }
    let mut cov = fitter.covariance(&data, &best);

    let sd = fitter.noise2.sqrt();
    let used_n = data.used.iter().filter(|u| **u).count();
    est.frames_used = used_n;
    est.noise = Some(sd);
    est.led_amplitude = Some(best[I_A]);
    est.background = Some(best[I_B]);
    let sat_lit = (0..n)
        .filter(|&i| data.used[i] && matches!(data.cens[i], Cens::High(_)))
        .count();
    let lit_frames = (0..n)
        .filter(|&i| data.used[i] && fitter.predict(&best, data.x[i]).2 > 0.5)
        .count()
        .max(1);
    est.frames_saturated = sat_lit;
    // Frames the LED lit for only part of the exposure carry the timing
    // information. If most of those are clipped, it is lost.
    let partial: Vec<usize> = (0..n)
        .filter(|&i| {
            let f = fitter.predict(&best, data.x[i]).2;
            data.used[i] && f > 0.02 && f < 0.98
        })
        .collect();
    let partial_clipped = partial.iter().filter(|&&i| matches!(data.cens[i], Cens::High(_))).count();
    // Independent of the fit: of the frames visibly brighter than the
    // background, how many are clipped?
    let lit_level = {
        let mut v: Vec<f64> = (0..n).filter(|&i| data.used[i]).map(|i| data.y[i]).collect();
        let med = median(&mut v);
        let mut dev: Vec<f64> = v.iter().map(|y| (y - med).abs()).collect();
        let mad = median(&mut dev) * 1.4826;
        med + (5.0 * mad).max(10.0)
    };
    let visibly_lit = (0..n).filter(|&i| data.used[i] && data.y[i] > lit_level).count();
    let visibly_clipped = (0..n).filter(|&i| data.used[i] && data.y[i] > lit_level && matches!(data.cens[i], Cens::High(_))).count();
    let partial_sat = (partial.len() >= 10 && partial_clipped * 2 > partial.len())
        || (visibly_lit >= 20 && visibly_clipped * 4 > visibly_lit * 3);
    if sat_lit > 0 {
        est.warnings.push(format!(
            "{sat_lit} frame(s) reached the saturation level ({}); the LED is too bright for best results",
            s.saturation
        ));
    }

    // ---- LED visible? Compare with "the patch is just constant": a flash
    // must explain far more of the variation than noise could by chance.
    let (mut sum_y, mut cnt_y) = (0.0f64, 0.0f64);
    for i in 0..n {
        if data.used[i] {
            sum_y += data.y[i];
            cnt_y += 1.0;
        }
    }
    let mean_y = sum_y / cnt_y.max(1.0);
    let s_const: f64 = (0..n).filter(|&i| data.used[i]).map(|i| (data.y[i] - mean_y).powi(2)).sum();
    let s_fit = fitter.eval(&data, &best, None).s_data;
    let improvement = (s_const - s_fit) / fitter.noise2;
    let visible_by_saturation = sat_lit as f64 >= 0.3 * lit_frames as f64 && sat_lit >= 10;
    if !visible_by_saturation && (!(best[I_A] > 0.0) || !(improvement > 100.0)) {
        return Ok(est.fail(
            Status::LedNotVisible,
            format!(
                "the LED patch shows no clear once-a-second flash: the best-fitting flash is {:.2} brightness units against noise of {:.2} per frame, and explains too little of the variation (score {:.0}, needs 100)",
                best[I_A], sd, improvement
            ),
        ));
    }

    // ---- profile scan for an honest uncertainty, restarting if it finds better
    let limit = 0.75 * t_rec;
    let mut prof;
    let mut restarts = 0;
    let mut sig_nuisance = 0.0;
    loop {
        let sig_c0 = cov[I_C0][I_C0].sqrt();
        prof = profile(&fitter, &data, &best, s_best, sig_c0, limit);
        if prof.better.is_none() {
            let (b, sd) = nuisance_scan(&fitter, &data, &best, s_best);
            prof.better = b;
            sig_nuisance = sd;
        }
        match prof.better.take() {
            Some((p, _sv)) if restarts < 4 => {
                best = p;
                update_noise(&mut fitter, &data, &best);
                s_best = fitter.eval(&data, &best, None).s;
                cov = fitter.covariance(&data, &best);
                restarts += 1;
            }
            _ => break,
        }
    }
    let sig_fisher = cov[I_C0][I_C0].sqrt();
    let sig_prof = prof.sd.max(sig_nuisance);
    let sig_c0 = if sig_fisher.is_finite() { sig_fisher.max(sig_prof) } else { sig_prof };
    if std::env::var_os("TIMELIGHT_DEBUG").is_some() {
        eprintln!("fisher {:.4} ms profile sd {:.4} shift {:.4} ms open {} best {:?}", sig_fisher * 1e3, prof.sd * 1e3, prof.shift * 1e3, prof.open, best);
    }
    let c0_report = best[I_C0];

    // ---- reporting values
    est.led_amplitude = Some(best[I_A]);
    est.background = Some(best[I_B]);
    est.exposure = Some(best[I_E]);
    est.pulse = Some(best[I_P]);
    if !est.exposure_supplied {
        let v = cov[I_E][I_E];
        est.exposure_uncertainty = Some(if v.is_nan() { 0.0 } else { v.sqrt() });
    }
    if !est.pulse_supplied {
        est.pulse_uncertainty = Some(cov[I_P][I_P].sqrt());
    }
    est.frame_period = Some(best[I_T]);
    est.frame_period_uncertainty = Some(cov[I_T][I_T].sqrt());
    let nominal = match s.fps {
        Some(f) => Some(1.0 / f),
        None => {
            let f = 1.0 / best[I_T];
            if (f - f.round()).abs() < 0.01 * f {
                Some(1.0 / f.round())
            } else {
                None
            }
        }
    };
    est.camera_ppm = nominal.map(|nom| (nom / best[I_T] - 1.0) * 1e6);

    // Offset at the patch row, per frame: tau - c.
    let mut dvals = Vec::with_capacity(used_n);
    let mut tvals = Vec::with_capacity(used_n);
    for i in 0..n {
        if data.used[i] {
            let c = c0_report + best[I_T] * data.x[i];
            dvals.push(tau[i] - c);
            tvals.push(tau[i]);
        }
    }
    let m = dvals.len() as f64;
    let mean_d = dvals.iter().sum::<f64>() / m;
    let tmean = tvals.iter().sum::<f64>() / m;
    est.t_centre = t_base + tmean;
    let (_, slope, jit, sd_slope) = fit_line(&tvals, &dvals);
    est.timestamp_jitter = Some(jit);
    est.offset_trend = Some(slope);
    let sig_t_rel = cov[I_T][I_T].sqrt() / best[I_T];
    est.offset_trend_uncertainty = Some((sd_slope * sd_slope + sig_t_rel * sig_t_rel).sqrt());
    let sys = s.systematic_fraction * best[I_E];
    est.systematic_allowance = sys;
    let unc = (sig_c0 * sig_c0 + jit * jit / m + sys * sys).sqrt();
    let off_patch = mean_d;
    let off_ref = off_patch + est.readout_correction;
    // Whole seconds: put the answer in the allowed window.
    let o = s.offset_min + (off_ref - s.offset_min).rem_euclid(1.0);
    est.best_guess = Some(o);
    est.best_guess_uncertainty = Some(unc);

    if slope.abs() * 60.0 > 0.002 {
        est.warnings.push(format!(
            "the offset is changing by {:.2} ms per minute during the recording; the result is the value at the middle",
            slope * 60e3
        ));
    }
    if s.exposure.is_none() && s.pulse.is_none() && best[I_E] < 0.9 * best[I_T] {
        est.warnings.push(
            "the exposure looks shorter than a frame and neither it nor the pulse length was given; in this situation the two can trade off against the timing, so giving --pulse-ms (measured once on the GPS pulse) makes the result much more robust".into(),
        );
    }
    if jit > 0.25 * t_rec {
        est.warnings.push(format!("the timestamps scatter by {:.1} ms, which is large", jit * 1e3));
    }

    // ---- brightness response check. Under the model, the residuals of the
    // partly lit frames average to zero whatever their lit fraction. A camera
    // that encodes brightness non-linearly (gamma not what we were told) makes
    // partly lit frames systematically too bright or too dark for their lit
    // fraction, which the timing parameters can only partly absorb.
    let response_chi2 = {
        let mut bins = [(0.0f64, 0usize); 4];
        for i in 0..n {
            if !data.used[i] || !matches!(data.cens[i], Cens::None) {
                continue;
            }
            let (pred, _, f) = fitter.predict(&best, data.x[i]);
            if f > 0.03 && f < 0.97 {
                let b = (((f - 0.03) / 0.94) * 4.0).floor().clamp(0.0, 3.0) as usize;
                bins[b].0 += data.y[i] - pred;
                bins[b].1 += 1;
            }
        }
        // Deviations below 0.3% of the light's brightness are ignored: they
        // move the timing by well under 0.1 ms, and compression alone causes
        // that much when the patch average is nearly noise-free.
        let floor2 = (0.003 * best[I_A].abs()).powi(2);
        let mut chi2 = 0.0;
        let mut dof = 0;
        let mut worst = (0.0f64, 0.0f64);
        for (k, &(sum, cnt)) in bins.iter().enumerate() {
            if cnt >= 5 {
                let mean = sum / cnt as f64;
                chi2 += mean * mean / (fitter.noise2 / cnt as f64 + floor2);
                dof += 1;
                if mean.abs() > worst.1.abs() {
                    worst = ((k as f64 + 0.5) / 4.0 * 0.94 + 0.03, mean);
                }
            }
        }
        (chi2, dof, worst)
    };
    if std::env::var_os("TIMELIGHT_DEBUG").is_some() {
        eprintln!("response check: chi2 {:.1} over {} bins, worst {:?}", response_chi2.0, response_chi2.1, response_chi2.2);
    }

    // ---- failure checks, in order of how fundamental they are
    let mut est = est;
    if partial_sat {
        est = est.fail(
            Status::Saturated,
            format!(
                "{visibly_clipped} of the {visibly_lit} frames lit by the LED are clipped at {}; the frames the LED lit for only part of their exposure carry the timing, and clipping hides how much of the exposure that was, so the result cannot be trusted",
                s.saturation
            ),
        );
    }
    if s.exposure.is_none() && s.pulse.is_none() && best[I_P] <= best[I_T] * 1.05 {
        est = est.fail(
            Status::ExposurePulseAmbiguous,
            format!(
                "the fitted pulse ({:.1} ms) is not longer than one frame ({:.1} ms); a pulse shorter than the exposure looks exactly like an exposure shorter than the pulse, and the two choices give offsets {:.1} ms apart",
                best[I_P] * 1e3,
                best[I_T] * 1e3,
                (best[I_P] - best[I_E]).abs() * 0.5e3
            ),
        );
    }

    if response_chi2.1 >= 2 && response_chi2.0 > 12.0 + 4.0 * response_chi2.1 as f64 {
        est = est.fail(
            Status::ResponseMismatch,
            format!(
                "the partly lit frames do not follow a {} brightness response: frames lit for about {:.0}% of their exposure read {:+.1} brightness units off on average (noise {:.2} per frame; misfit score {:.0}, at most {:.0} expected by chance); the camera's brightness response (gamma) is probably not what was given, and a wrong response biases the timing by milliseconds",
                if s.gamma == 1.0 { "linear".to_string() } else { format!("gamma {}", s.gamma) },
                response_chi2.2 .0 * 100.0,
                response_chi2.2 .1,
                sd,
                response_chi2.0,
                12.0 + 4.0 * response_chi2.1 as f64
            ),
        );
    }

    // Split the recording into parts, fit each part on its own, and compare
    // the offsets. A sudden change (a buffer added, a frame stamped with the
    // wrong count) shows up as parts that disagree.
    let n_seg = if span >= 40.0 { 4 } else if span >= 20.0 { 2 } else { 1 };
    if n_seg > 1 {
        let mut seg_off: Vec<(f64, f64, f64)> = Vec::new(); // (time, offset, sd)
        for k in 0..n_seg {
            let lo = tau[0] + span * k as f64 / n_seg as f64;
            let hi = tau[0] + span * (k + 1) as f64 / n_seg as f64 + 1e-9;
            let members: Vec<usize> = (0..n).filter(|&i| data.used[i] && tau[i] >= lo && tau[i] < hi).collect();
            if members.len() < 100 {
                continue;
            }
            let sub = Data {
                x: members.iter().map(|&i| data.x[i]).collect(),
                y: members.iter().map(|&i| data.y[i]).collect(),
                cens: members.iter().map(|&i| data.cens[i]).collect(),
                used: vec![true; members.len()],
            };
            let mut starts = starting_points(&sub, best[I_T], s.exposure, s.pulse, s.saturation);
            starts.push(best);
            let mut sb = best;
            let mut sv_best = f64::INFINITY;
            for st in &starts {
                let (q, sv) = fitter.lm(&sub, st, false, 200);
                if sv < sv_best {
                    sv_best = sv;
                    sb = q;
                }
            }
            let cv = fitter.covariance(&sub, &sb);
            // Honest per-part uncertainty: a part sees less of the clock
            // walk than the whole, so its misfit valley can be wide.
            let s_sub = fitter.eval(&sub, &sb, None).s;
            let pr = profile(&fitter, &sub, &sb, s_sub, cv[I_C0][I_C0].sqrt(), limit);
            let (_, nsd) = nuisance_scan(&fitter, &sub, &sb, s_sub);
            let fis = cv[I_C0][I_C0].sqrt();
            let mut sd_k = pr.sd.max(nsd);
            if fis.is_finite() {
                sd_k = sd_k.max(fis);
            }
            if pr.open {
                sd_k = f64::INFINITY;
            }
            let mut acc = 0.0;
            let mut tm = 0.0;
            for &i in &members {
                acc += tau[i] - (sb[I_C0] + sb[I_T] * data.x[i]);
                tm += tau[i];
            }
            let mm = members.len() as f64;
            seg_off.push((tm / mm, acc / mm, sd_k));
        }
        // Allow for the slow trend found overall.
        let floor_sd = unc * (n_seg as f64).sqrt();
        for a in 0..seg_off.len() {
            for b in a + 1..seg_off.len() {
                let (ta, oa, sa) = seg_off[a];
                let (tb, ob, sb) = seg_off[b];
                let raw = (ob - oa) - slope * (tb - ta);
                // Offsets are only defined modulo whole seconds.
                let diff = (raw + 0.5).rem_euclid(1.0) - 0.5;
                let sa = if sa.is_finite() { sa.max(floor_sd) } else { f64::INFINITY };
                let sb = if sb.is_finite() { sb.max(floor_sd) } else { f64::INFINITY };
                let comb = (sa * sa + sb * sb).sqrt();
                if comb.is_finite() && diff.abs() > 5.0 * comb && diff.abs() > 0.001 {
                    let frames = diff / best[I_T];
                    let whole = frames.round();
                    let when = crate::timefmt::format_time(t_base + 0.5 * (ta + tb));
                    if whole != 0.0 && (frames - whole).abs() < 0.2 {
                        est = est.fail(
                            Status::AmbiguousFrames,
                            format!(
                                "the offset in one part of the recording differs from another by {:.1} ms, about {} whole frame(s) (between the parts centred near {} and later); the timestamps probably jump by whole frames, or frames are missing that the timestamps hide",
                                diff * 1e3,
                                whole,
                                when
                            ),
                        );
                    } else {
                        est = est.fail(
                            Status::OffsetJumped,
                            format!(
                                "the offset in one part of the recording differs from another by {:.1} ms (+/- {:.1} ms), around {}; a single offset does not describe this recording",
                                diff * 1e3,
                                comb * 1e3,
                                when
                            ),
                        );
                    }
                    break;
                }
            }
            if est.status != Status::Ok {
                break;
            }
        }
    }

    // Light versus timestamps: does any stretch of the recording fit better
    // with its frames moved by a whole frame?
    let chunk_len = 10.0;
    let t_first = tau[0];
    let n_chunks = (((tau[n - 1] - t_first) / chunk_len).floor() as usize + 1).max(1);
    let mut chunk_bad: Vec<(f64, i32)> = Vec::new();
    for ch in 0..n_chunks {
        let lo = t_first + ch as f64 * chunk_len;
        let hi = lo + chunk_len;
        let members: Vec<usize> = (0..n).filter(|&i| data.used[i] && tau[i] >= lo && tau[i] < hi).collect();
        if members.len() < 50 {
            continue;
        }
        let mut sc = [0.0f64; 5];
        for (k, sh) in (-2..=2).enumerate() {
            let mut p = best;
            p[I_C0] += sh as f64 * best[I_T];
            let mut ssum = 0.0;
            for &i in &members {
                let (pred, _, _) = fitter.predict(&p, data.x[i]);
                let (r, _) = Fitter::resid(data.y[i], data.cens[i], pred);
                ssum += r * r;
            }
            sc[k] = ssum;
        }
        let (kmin, smin) = sc.iter().enumerate().fold((2, sc[2]), |a, (k, &v)| if v < a.1 { (k, v) } else { a });
        if kmin != 2 && (sc[2] - smin) / fitter.noise2 > 25.0 {
            chunk_bad.push((t_base + lo, kmin as i32 - 2));
        }
    }
    if !chunk_bad.is_empty() {
        let (when, k) = chunk_bad[0];
        est = est.fail(
            Status::AmbiguousFrames,
            format!(
                "the light and the timestamps disagree about how many frames have passed: from about {} the light fits better with frames shifted by {k} (in {} of the 10-second stretches); the recording probably has a jump of whole frames in its timestamps, or frames missing that the timestamps hide",
                crate::timefmt::format_time(when),
                chunk_bad.len()
            ),
        );
    }

    // A second solution one or two frames away?
    for k in [-2.0, -1.0, 1.0, 2.0] {
        let mut p = best;
        p[I_C0] += k * best[I_T];
        let (q, sv) = fitter.lm(&data, &p, false, 200);
        let dc = (q[I_C0] - best[I_C0] + 0.5).rem_euclid(1.0) - 0.5;
        if dc.abs() > 0.5 * best[I_T] && (sv - s_best) / fitter.noise2 < 9.0 {
            est = est.fail(
                Status::AmbiguousFrames,
                format!(
                    "a second answer {:.1} ms away fits almost as well (misfit worse by only {:.1} noise units); the data cannot decide between them",
                    dc * 1e3,
                    (sv - s_best) / fitter.noise2
                ),
            );
            break;
        }
    }

    if prof.open || unc > s.max_uncertainty {
        let sat_frac = sat_lit as f64 / lit_frames as f64;
        let why = format!(
            "the data only pin the offset to within about +/-{:.1} ms{}, worse than the {:.1} ms allowed",
            unc * 1e3,
            if prof.open { " (or worse)" } else { "" },
            s.max_uncertainty * 1e3
        );
        if sat_frac > 0.2 || partial_sat {
            est = est.fail(
                Status::Saturated,
                format!("{why}; {:.0}% of the lit frames are saturated, which hides how much of each frame the LED was on for", sat_frac * 100.0),
            );
        } else {
            est = est.fail(
                Status::PhaseStatic,
                format!(
                    "{why}; the start and end of the flash fell where too few frames could see them (the frame timing hardly moved relative to the second, by {:.2} ms over the recording{})",
                    (best[I_T] - nominal.unwrap_or(t_rec)).abs() / best[I_T] * span * 1e3,
                    if s.exposure.is_none() && s.pulse.is_none() { ", and neither the exposure nor the pulse length was given" } else { "" }
                ),
            );
            if best[I_P] < best[I_E] + best[I_T] {
                est.reasons.push(format!(
                    "the pulse ({:.0} ms) is too short for any frame to be lit for its whole exposure, so the LED's full brightness cannot be measured; a pulse of at least two frame periods plus the exposure ({:.0} ms here) is needed unless the exposure is given",
                    best[I_P] * 1e3,
                    (2.0 * best[I_T] + best[I_E]) * 1e3
                ));
            }
        }
    }

    if s.offset_max - s.offset_min > 1.0 {
        est = est.fail(
            Status::AmbiguousSeconds,
            format!(
                "the allowed range for the offset ({:.0} to {:.0} ms) is wider than one second, so it contains more than one answer: {:.1} ms, {:.1} ms, ...",
                s.offset_min * 1e3,
                s.offset_max * 1e3,
                o * 1e3,
                (o + 1.0) * 1e3
            ),
        );
    } else {
        let margin = 0.05 + 3.0 * unc;
        if o > s.offset_max || o - s.offset_min < margin || s.offset_max - o < margin {
            est = est.fail(
                Status::AmbiguousSeconds,
                format!(
                    "the measured offset is {:.1} ms (or that plus or minus whole seconds), which is at or beyond the edge of the allowed range {:.0} to {:.0} ms, so it could just as well be {:.1} ms",
                    o * 1e3,
                    s.offset_min * 1e3,
                    s.offset_max * 1e3,
                    if o - s.offset_min < s.offset_max - o { (o + 1.0) * 1e3 } else { (o - 1.0) * 1e3 }
                ),
            );
        }
    }

    if !s.response_known {
        est = est.fail(
            Status::ResponseUnknown,
            format!(
                "the camera's brightness response was not stated; the fit assumed {} but a camera applying gamma 2.2 that is not declared gives a confident error of about 3 ms",
                if s.gamma == 1.0 { "linear (gamma 1)".to_string() } else { format!("gamma {}", s.gamma) }
            ),
        );
    }

    if est.status == Status::Ok {
        est.offset = Some(o);
        est.uncertainty = Some(unc);
    }
    Ok(est)
}
