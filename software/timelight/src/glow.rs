//! The timing light as a large, soft, out-of-focus glow (study model).
//!
//! The light sits a few centimetres in front of the lens, so the camera sees
//! it as a blurred disc hundreds of pixels across, centred on or above the
//! top edge of the picture and cut off by that edge. This module describes
//! that disc, chooses how the analyser would sum it (a weighted sum over the
//! whole glow, or a plain rectangle), and works out the brightness and noise
//! of that sum frame by frame without drawing every pixel. It is used by the
//! brightness-list simulator ([`crate::sim`]) when `SimParams::glow` is set,
//! and is off otherwise, so the earlier behaviour is unchanged.
//!
//! It also imitates, pixel by pixel, how GMN's station software (RMS) packs
//! 256 frames into its four-image FF file and thresholds them for meteors and
//! fireballs ([`ff_compress`], [`RmsThresholds`]). That is our own
//! re-implementation from reading RMS's source (see the glow study write-up
//! for the file and commit); RMS itself is not run here.
//!
//! Glow shape: a uniform disc of diameter `diameter` (the lens pupil seen out
//! of focus) whose edge is blurred by a Gaussian of standard deviation
//! `edge_sigma` pixels (fibre end size, aberrations). `g` is the brightness
//! relative to the middle of the disc, 0..1.

use crate::extract::Rect;
use crate::model::lit_fraction;
use crate::rng::Rng;

/// Complementary error function (Abramowitz and Stegun 7.1.26, error below
/// 1.5e-7), enough for a picture model.
pub fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.327_591_1 * z);
    let poly = t * (0.254_829_592 + t * (-0.284_496_736 + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let r = poly * (-z * z).exp();
    if x >= 0.0 {
        r
    } else {
        2.0 - r
    }
}

/// Where the glow is and what it looks like.
#[derive(Debug, Clone)]
pub struct GlowSpec {
    /// Picture size in pixels.
    pub width: usize,
    pub height: usize,
    /// Diameter of the disc, pixels.
    pub diameter: f64,
    /// Centre of the disc: row (0 = top edge of the top row; negative = above
    /// the picture) and column.
    pub centre_row: f64,
    pub centre_col: f64,
    /// Softness of the edge: standard deviation of the blur, pixels.
    pub edge_sigma: f64,
}

impl GlowSpec {
    /// Relative brightness (0..1) at the centre of pixel (x, y).
    pub fn g(&self, x: usize, y: usize) -> f64 {
        let dx = x as f64 + 0.5 - self.centre_col;
        let dy = y as f64 + 0.5 - self.centre_row;
        self.g_r((dx * dx + dy * dy).sqrt())
    }
    /// Relative brightness at distance `r` from the centre.
    pub fn g_r(&self, r: f64) -> f64 {
        let s = self.edge_sigma.max(1e-6);
        0.5 * erfc((r - self.diameter / 2.0) / (std::f64::consts::SQRT_2 * s))
    }
    /// Rows that can hold any glow (g above 1e-4), clipped to the picture.
    fn row_span(&self) -> (usize, usize) {
        let reach = self.diameter / 2.0 + 5.0 * self.edge_sigma + 1.0;
        let top = (self.centre_row - reach).floor().max(0.0) as usize;
        let bot = ((self.centre_row + reach).ceil().max(0.0) as usize).min(self.height);
        (top, bot)
    }
    fn col_span(&self) -> (usize, usize) {
        let reach = self.diameter / 2.0 + 5.0 * self.edge_sigma + 1.0;
        let l = (self.centre_col - reach).floor().max(0.0) as usize;
        let r = ((self.centre_col + reach).ceil().max(0.0) as usize).min(self.width);
        (l, r)
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.width < 16 || self.height < 16 {
            return Err("the picture must be at least 16 x 16 pixels".into());
        }
        if !(self.diameter > 0.0 && self.diameter.is_finite()) || !(self.edge_sigma >= 0.0) {
            return Err("the glow's diameter must be more than 0 and its edge softness 0 or more".into());
        }
        if !self.centre_row.is_finite() || !self.centre_col.is_finite() {
            return Err("the glow's centre must be a finite position".into());
        }
        let (t, b) = self.row_span();
        if b <= t || self.centre_row - self.diameter / 2.0 > self.height as f64 || self.centre_row + self.diameter / 2.0 < 0.0 {
            return Err("the glow does not reach into the picture".into());
        }
        Ok(())
    }
}

/// Which pixels the analyser sums, and with what weights.
#[derive(Debug, Clone)]
pub enum Region {
    /// Every pixel where the glow is at least `min_g` of its peak, weighted by
    /// the glow's own shape (the best sum for equal noise everywhere: a
    /// "matched filter").
    Matched { min_g: f64 },
    /// A plain rectangle, all pixels weighted equally (what `timelight rms`
    /// does today with `--light`).
    Rect(Rect),
}

/// Where the analyser takes its "unlit" reference from.
#[derive(Debug, Clone)]
pub enum Reference {
    /// Pixels in the same rows as the glow but outside it (left and right of
    /// it). Cancels noise common to a row and to the whole frame.
    SameRows,
    /// A separate block of `rows` x `cols` pixels elsewhere. Cancels only
    /// noise common to the whole frame.
    Separate { rows: usize, cols: usize },
}

/// Sensor and processing noise, all in 8-bit counts.
#[derive(Debug, Clone)]
pub struct GlowNoise {
    /// Random noise of one pixel in one frame at the night-sky level.
    pub pixel: f64,
    /// Random noise common to all pixels of one row in one frame.
    pub row: f64,
    /// Random noise common to the whole frame (black-level flicker).
    pub frame: f64,
    /// Extra variance per count of glow light (photon noise): counts per
    /// detected photo-electron at the camera's gain.
    pub shot_gain: f64,
    /// Add the rounding of each pixel to whole 8-bit codes (variance 1/12).
    pub quantise: bool,
    pub reference: Reference,
}

impl Default for GlowNoise {
    fn default() -> Self {
        GlowNoise { pixel: 3.0, row: 0.3, frame: 0.5, shot_gain: 0.25, quantise: true, reference: Reference::SameRows }
    }
}

/// One row's share of the analyser's sum.
#[derive(Debug, Clone)]
struct RowShare {
    /// Middle of the row (0.5 = middle of the top row).
    y: f64,
    /// Σ w·g / Σw over the whole region: how much of the light's brightness
    /// this row contributes to the region value.
    signal: f64,
    /// Σ w²·g / (Σw)²: this row's photon-noise coefficient.
    shot: f64,
}

/// The glow, the region the analyser sums and the noise, precomputed.
#[derive(Debug, Clone)]
pub struct GlowModel {
    pub spec: GlowSpec,
    pub region: Region,
    pub noise: GlowNoise,
    rows: Vec<RowShare>,
    /// Pixels in the region (weight above zero).
    pub region_pixels: usize,
    /// Pixels of the picture lit to at least 5 % of the peak.
    pub lit_pixels_5pct: usize,
    /// Σ (w·g)/Σw: region value per count of peak brightness (full exposure).
    pub signal_per_count: f64,
    /// Σw²/(Σw)²: pixel-noise variance coefficient of the region value.
    pix_var: f64,
    /// sqrt(Σ_r W_r²)/Σw: row-noise coefficient.
    row_coeff: f64,
    /// Same-row reference: Σ_r (W_r/Σw)²/n_r, its pixel-noise coefficient.
    ref_pix_var: f64,
    /// Signal-weighted mean row of the region (what the estimator is told as
    /// the light's row).
    pub centroid_row: f64,
    /// Rows the region spans (first, last+1).
    pub first_row: usize,
    pub end_row: usize,
    /// Effective number of pixels: (signal per count / noise coefficient)².
    /// The region value's signal-to-noise for pixel noise alone is
    /// brightness / pixel noise × sqrt(this).
    pub effective_pixels: f64,
    /// Histogram of g over the picture's pixels with g ≥ 0.01: (g bin centre, count).
    pub g_hist: Vec<(f64, usize)>,
}

impl GlowModel {
    pub fn new(spec: GlowSpec, region: Region, noise: GlowNoise) -> Result<GlowModel, String> {
        spec.validate()?;
        if let Region::Rect(r) = &region {
            r.check(spec.width, spec.height, "glow region")?;
        }
        if let Region::Matched { min_g } = &region {
            if !(*min_g > 0.0 && *min_g < 1.0) {
                return Err("the matched region's cut-off must be between 0 and 1".into());
            }
        }
        for (v, n) in [(noise.pixel, "pixel"), (noise.row, "row"), (noise.frame, "frame"), (noise.shot_gain, "photon")] {
            if !(v >= 0.0 && v.is_finite()) {
                return Err(format!("the {n} noise must be zero or positive"));
            }
        }
        let (t, b) = spec.row_span();
        let (l, r) = spec.col_span();
        const BINS: usize = 100;
        let mut hist = vec![0usize; BINS];
        let mut lit5 = 0usize;
        let mut per_row: Vec<(f64, f64, f64, f64, usize)> = Vec::new(); // y, Σwg, Σw, Σw², n_outside
        let mut region_pixels = 0usize;
        let (mut sw, mut sw2) = (0.0, 0.0);
        for y in t..b {
            let (mut swg, mut swr, mut sw2r, mut sw2g) = (0.0, 0.0, 0.0, 0.0);
            let mut inside_glow = 0usize;
            for x in l..r {
                let g = spec.g(x, y);
                if g >= 0.01 {
                    let k = ((g * BINS as f64) as usize).min(BINS - 1);
                    hist[k] += 1;
                    inside_glow += 1;
                }
                if g >= 0.05 {
                    lit5 += 1;
                }
                let w = match &region {
                    Region::Matched { min_g } => {
                        if g >= *min_g {
                            g
                        } else {
                            0.0
                        }
                    }
                    Region::Rect(rc) => {
                        if (rc.x..rc.x + rc.w).contains(&x) && (rc.y..rc.y + rc.h).contains(&y) {
                            1.0
                        } else {
                            0.0
                        }
                    }
                };
                if w > 0.0 {
                    region_pixels += 1;
                    swg += w * g;
                    swr += w;
                    sw2r += w * w;
                    sw2g += w * w * g;
                }
            }
            // Same-row reference: the pixels of the row the glow does not reach.
            let n_out = spec.width - inside_glow;
            if swr > 0.0 {
                per_row.push((y as f64 + 0.5, swg, swr, sw2g, n_out));
                sw += swr;
                sw2 += sw2r;
            }
        }
        // Rectangle rows outside the glow's reach (they still count, unlit).
        if let Region::Rect(rc) = &region {
            for y in rc.y..rc.y + rc.h {
                if y < t || y >= b {
                    region_pixels += rc.w;
                    per_row.push((y as f64 + 0.5, 0.0, rc.w as f64, 0.0, spec.width));
                    sw += rc.w as f64;
                    sw2 += rc.w as f64;
                }
            }
        }
        if sw <= 0.0 {
            return Err("the analyser's region holds no pixels".into());
        }
        let mut rows = Vec::with_capacity(per_row.len());
        let (mut sig, mut cy, mut rowc, mut refv) = (0.0, 0.0, 0.0, 0.0);
        for &(y, swg, swr, sw2g, n_out) in &per_row {
            let s = swg / sw;
            sig += s;
            cy += s * y;
            rowc += swr * swr;
            refv += (swr / sw).powi(2) / n_out.max(1) as f64;
            rows.push(RowShare { y, signal: s, shot: sw2g / (sw * sw) });
        }
        if !(sig > 0.0) {
            return Err("the analyser's region does not overlap the glow".into());
        }
        let pix_var = sw2 / (sw * sw);
        let first_row = per_row.iter().map(|r| r.0 as usize).min().unwrap_or(0);
        let end_row = per_row.iter().map(|r| r.0 as usize + 1).max().unwrap_or(0);
        Ok(GlowModel {
            spec,
            region,
            noise,
            rows,
            region_pixels,
            lit_pixels_5pct: lit5,
            signal_per_count: sig,
            pix_var,
            row_coeff: rowc.sqrt() / sw,
            ref_pix_var: refv,
            centroid_row: cy / sig,
            first_row,
            end_row,
            effective_pixels: sig * sig / pix_var,
            g_hist: hist.iter().enumerate().filter(|(_, &c)| c > 0).map(|(k, &c)| ((k as f64 + 0.5) / BINS as f64, c)).collect(),
        })
    }

    /// The region value's brightness above the sky, per count of peak
    /// brightness, for a frame whose top row's exposure is centred on `c_top`
    /// (seconds within the UTC second scale), and the matching photon-noise
    /// variance coefficient.
    pub fn lit(&self, c_top: f64, exposure: f64, pulse: f64, readout: f64) -> (f64, f64) {
        let h = self.spec.height as f64;
        let (mut s, mut v) = (0.0, 0.0);
        for r in &self.rows {
            let f = lit_fraction(c_top + readout * r.y / h, exposure, pulse).f;
            s += r.signal * f;
            v += r.shot * f;
        }
        (s, v)
    }

    /// The region's light by row: (row middle, share of the signal), for the
    /// estimator's `Settings::row_profile`.
    pub fn row_profile(&self) -> Vec<(f64, f64)> {
        self.rows.iter().filter(|r| r.signal > 0.0).map(|r| (r.y, r.signal)).collect()
    }

    /// Standard deviation of the region value from pixel noise alone (incl.
    /// rounding), counts.
    pub fn pixel_noise_of_mean(&self) -> f64 {
        let q = if self.noise.quantise { 1.0 / 12.0 } else { 0.0 };
        ((self.noise.pixel.powi(2) + q) * self.pix_var).sqrt()
    }

    /// One frame: (region value, reference value), in counts, before any
    /// scaling. `sky` is the background at this moment, `peak` the light's
    /// peak brightness (whole exposure lit), `lit` and `shot` from [`Self::lit`].
    pub fn frame(&self, sky: f64, peak: f64, lit: f64, shot: f64, rng: &mut Rng) -> (f64, f64) {
        let q = if self.noise.quantise { 1.0 / 12.0 } else { 0.0 };
        let px2 = self.noise.pixel.powi(2) + q;
        let z_p = rng.normal();
        let z_row = rng.normal();
        let z_frame = rng.normal();
        let z_ref = rng.normal();
        let z_ref_row = rng.normal();
        let patch_pix = (px2 * self.pix_var + self.noise.shot_gain * peak.max(0.0) * shot).sqrt() * z_p;
        let row_common = self.noise.row * self.row_coeff * z_row;
        let frame_common = self.noise.frame * z_frame;
        let patch = sky + peak * lit + patch_pix + row_common + frame_common;
        let reference = match &self.noise.reference {
            Reference::SameRows => sky + row_common + frame_common + (px2 * self.ref_pix_var).sqrt() * z_ref,
            Reference::Separate { rows, cols } => {
                let (nr, nc) = ((*rows).max(1) as f64, (*cols).max(1) as f64);
                sky + frame_common + self.noise.row / nr.sqrt() * z_ref_row + (px2 / (nr * nc)).sqrt() * z_ref
            }
        };
        (patch, reference)
    }
}

/// The glow as used by the brightness-list simulator.
#[derive(Debug, Clone)]
pub struct GlowSim {
    pub model: GlowModel,
    /// The region and reference values are multiplied by this before they are
    /// handed to the estimator. 1 = counts (use 1: the estimator's
    /// convergence tolerances are partly absolute, and values scaled by 100
    /// stopped it converging at very high signal-to-noise).
    pub scale: f64,
}

// ---------------------------------------------------------------------------
// RMS's FF files and thresholds, one pixel at a time.

/// One pixel of an RMS FF file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FfPixel {
    pub max: u8,
    pub max_frame: u8,
    pub ave: u8,
    pub std: u8,
}

/// Pack up to 256 values the way RMS's `compressFrames` (CompressionCy.pyx)
/// does: the maximum and its frame; mean and standard deviation over the
/// values left after removing the four largest, in whole numbers (mean
/// rounded down; standard deviation rounded down and at least 1). RMS
/// subtracts `sum x mean` with the already rounded-down mean, which inflates
/// the standard deviation when the true mean is just below a whole number;
/// that is kept here because RMS does it.
pub fn ff_compress(v: &[u8]) -> FfPixel {
    let n = v.len();
    assert!(n >= 6, "an FF block needs at least 6 frames");
    let mut acc: u64 = 0;
    let mut sq: u64 = 0;
    let mut top = [0u8; 4]; // largest first
    let mut max_frame = 0usize;
    for (k, &x) in v.iter().enumerate() {
        acc += x as u64;
        sq += (x as u64) * (x as u64);
        if x > top[0] {
            max_frame = k;
        }
        // keep the four largest
        let mut val = x;
        for t in top.iter_mut() {
            if val > *t {
                std::mem::swap(&mut val, t);
            }
        }
    }
    let top_sum: u64 = top.iter().map(|&t| t as u64).sum();
    let top_sq: u64 = top.iter().map(|&t| (t as u64) * (t as u64)).sum();
    let acc = acc - top_sum;
    let sq = sq - top_sq;
    let mean = acc / (n as u64 - 4);
    let var = sq.saturating_sub(acc * mean);
    let mut sd = ((var / (n as u64 - 5)) as f64).sqrt() as u64;
    if sd == 0 {
        sd = 1;
    }
    FfPixel { max: top[0], max_frame: max_frame.min(255) as u8, ave: mean.min(255) as u8, std: sd.min(255) as u8 }
}

/// Detection thresholds of RMS (the values in its template `.config` on the
/// `prerelease` branch; the fireball `j1` is not set there, so the code
/// default is used).
#[derive(Debug, Clone, Copy)]
pub struct RmsThresholds {
    /// Faint-meteor detection on FF files: `[MeteorDetection] k1`, `j1`.
    pub k1_det: f64,
    pub j1_det: f64,
    /// Fireball / bright-event detector: `[FireballDetection] k1`, `j1`,
    /// `minimal_level`.
    pub k1_fb: f64,
    pub j1_fb: f64,
    pub min_level: f64,
}

impl Default for RmsThresholds {
    fn default() -> Self {
        RmsThresholds { k1_det: 3.5, j1_det: 12.0, k1_fb: 7.0, j1_fb: 5.0, min_level: 40.0 }
    }
}

impl RmsThresholds {
    /// Faint-meteor threshold (RMS `applyImgThreshold`): max − ave must be
    /// more than int(k1·std + j1).
    pub fn det_threshold(&self, p: &FfPixel) -> f64 {
        (self.k1_det * p.std as f64 + self.j1_det).trunc()
    }
    pub fn passes_det(&self, p: &FfPixel) -> bool {
        (p.max as f64 - p.ave as f64) > self.det_threshold(p)
    }
    /// Fireball detector (RMS `thresholdAndSubsample`): max > minimal_level
    /// and max ≥ int(int(ave + k1·std) + j1), capped at 255.
    pub fn fb_level(&self, p: &FfPixel) -> f64 {
        ((p.ave as f64 + self.k1_fb * p.std as f64).trunc() + self.j1_fb).trunc().clamp(0.0, 255.0)
    }
    pub fn passes_fb(&self, p: &FfPixel) -> bool {
        (p.max as f64) > self.min_level && (p.max as f64) >= self.fb_level(p)
    }
}

/// How the light flashes during one FF block, for the pixel model.
#[derive(Debug, Clone, Copy)]
pub struct FlashPattern {
    pub fps: f64,
    pub exposure: f64,
    pub pulse: f64,
    /// The light flashes only during frames `first..end` of the block (a
    /// short calibration run starting or ending inside the block); use
    /// `0..256` for "flashing all the time".
    pub first: usize,
    pub end: usize,
}

/// Values of one pixel over one FF block of `n` frames: sky + glow·lit
/// fraction + noise (pixel noise and photon noise), rounded to whole codes
/// and clipped to 0..255, plus an optional meteor adding `meteor` counts in
/// frame `meteor_frame`.
#[allow(clippy::too_many_arguments)]
pub fn pixel_block(n: usize, sky: f64, glow: f64, noise: f64, shot_gain: f64, flash: &FlashPattern, phase: f64, meteor: Option<(usize, f64)>, rng: &mut Rng) -> Vec<u8> {
    let period = 1.0 / flash.fps;
    (0..n)
        .map(|k| {
            let f = if k >= flash.first && k < flash.end { lit_fraction(phase + k as f64 * period + 0.5 * flash.exposure, flash.exposure, flash.pulse).f } else { 0.0 };
            let light = glow * f;
            let sd = (noise * noise + shot_gain * light).sqrt();
            let mut v = sky + light + sd * rng.normal();
            if let Some((mf, m)) = meteor {
                if mf == k {
                    v += m;
                }
            }
            v.round().clamp(0.0, 255.0) as u8
        })
        .collect()
}

/// What RMS's FF statistics and thresholds do at one pixel lit to `glow`
/// counts at its peak, averaged over `trials` blocks with random light phase.
#[derive(Debug, Clone, Copy, Default)]
pub struct PixelCost {
    /// Glow brightness at this pixel (counts, whole exposure lit).
    pub glow: f64,
    /// Mean of the FF average image minus the same without glow.
    pub ave_raise: f64,
    /// Mean FF standard-deviation image value, with and without glow.
    pub std_with: f64,
    pub std_without: f64,
    /// Mean FF maximum image minus the same without glow.
    pub max_raise: f64,
    /// Fraction of blocks in which the glow pixel alone passes the faint
    /// meteor threshold / the fireball threshold.
    pub p_det: f64,
    pub p_fb: f64,
    /// Same for a pixel without glow (the ordinary false-alarm rate).
    pub p_det0: f64,
    pub p_fb0: f64,
    /// Smallest meteor brightness (counts added in one unlit frame) that this
    /// pixel passes the faint-meteor threshold with, on average; with and
    /// without the glow. Their ratio gives the loss in magnitudes.
    pub meteor_needed: f64,
    pub meteor_needed0: f64,
}

impl PixelCost {
    /// How much brighter a meteor must be to be picked up here, magnitudes
    /// (positive = loses faint meteors).
    pub fn magnitude_loss(&self) -> f64 {
        2.5 * (self.meteor_needed / self.meteor_needed0).log10()
    }
}

/// The meteor brightness needed to pass at one FF pixel: the pixel's max must
/// exceed ave + int(k1·std + j1) and must be the meteor's frame. Computed from
/// the block without the meteor (a meteor in one frame changes ave and std
/// only through the top-four rule, i.e. not at all once it is the maximum).
fn meteor_needed(p: &FfPixel, glow_max: u8, sky: f64, th: &RmsThresholds) -> f64 {
    let level = p.ave as f64 + th.det_threshold(p) + 1.0;
    (level.max(glow_max as f64 + 1.0) - sky).max(1.0)
}

/// Average RMS's FF statistics at a pixel lit to `glow` counts.
pub fn pixel_cost(glow: f64, sky: f64, noise: f64, shot_gain: f64, flash: &FlashPattern, th: &RmsThresholds, trials: usize, seed: u64) -> PixelCost {
    let mut rng = Rng::new(seed);
    let n = 256;
    let mut c = PixelCost { glow, ..Default::default() };
    let t = trials.max(1) as f64;
    for _ in 0..trials.max(1) {
        let phase = rng.uniform();
        // The sky level's fraction of a count matters to RMS's whole-number
        // arithmetic (see `ff_compress`), so spread it over one count.
        let sky = sky + rng.uniform() - 0.5;
        let with = pixel_block(n, sky, glow, noise, shot_gain, flash, phase, None, &mut rng);
        let without = pixel_block(n, sky, 0.0, noise, shot_gain, flash, phase, None, &mut rng);
        let a = ff_compress(&with);
        let b = ff_compress(&without);
        c.ave_raise += (a.ave as f64 - b.ave as f64) / t;
        c.std_with += a.std as f64 / t;
        c.std_without += b.std as f64 / t;
        c.max_raise += (a.max as f64 - b.max as f64) / t;
        c.p_det += th.passes_det(&a) as u8 as f64 / t;
        c.p_fb += th.passes_fb(&a) as u8 as f64 / t;
        c.p_det0 += th.passes_det(&b) as u8 as f64 / t;
        c.p_fb0 += th.passes_fb(&b) as u8 as f64 / t;
        c.meteor_needed += meteor_needed(&a, a.max, sky, th) / t;
        c.meteor_needed0 += meteor_needed(&b, b.max, sky, th) / t;
    }
    c
}

/// Draw one frame of the picture (8-bit), every `step`-th pixel in each
/// direction (step 1 = full size), rows `0..rows_shown` only. The light is
/// lit for fraction `lit` of the exposure in every row (no rolling shutter).
pub fn render_frame(spec: &GlowSpec, sky: f64, peak: f64, lit: f64, noise: &GlowNoise, rows_shown: usize, step: usize, rng: &mut Rng) -> (usize, usize, Vec<u8>) {
    let step = step.max(1);
    let w = spec.width.div_ceil(step);
    let rows_shown = rows_shown.min(spec.height);
    let h = rows_shown.div_ceil(step);
    let mut px = Vec::with_capacity(w * h);
    for yy in 0..h {
        let y = yy * step;
        let row_n = noise.row * rng.normal();
        for xx in 0..w {
            let x = xx * step;
            let light = peak * lit * spec.g(x, y);
            let sd = (noise.pixel.powi(2) + noise.shot_gain * light).sqrt();
            let v = sky + light + row_n + sd * rng.normal();
            px.push(v.round().clamp(0.0, 255.0) as u8);
        }
    }
    (w, h, px)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(d: f64, row: f64) -> GlowSpec {
        GlowSpec { width: 3840, height: 2160, diameter: d, centre_row: row, centre_col: 1920.0, edge_sigma: 0.05 * d }
    }

    #[test]
    fn erfc_values() {
        for &(x, v) in &[(0.0, 1.0), (0.5, 0.479_500_122), (1.0, 0.157_299_207), (2.0, 0.004_677_735), (-1.0, 1.842_700_793)] {
            assert!((erfc(x) - v).abs() < 2e-7, "erfc({x}) = {} not {v}", erfc(x));
        }
    }

    #[test]
    fn disc_is_cut_by_the_top_edge() {
        // Centred on the top edge: about half the disc is in the picture. The
        // 5 % level of a blurred edge lies 1.645 blur widths outside the radius.
        let s = spec(300.0, 0.0);
        let m = GlowModel::new(s.clone(), Region::Matched { min_g: 0.05 }, GlowNoise::default()).unwrap();
        let half = std::f64::consts::PI * (150.0f64 + 1.645 * 15.0).powi(2) / 2.0;
        let lit = m.lit_pixels_5pct as f64;
        assert!((lit / half - 1.0).abs() < 0.12, "lit {lit} vs half disc {half}");
        // Half a radius above: less of it shows.
        let m2 = GlowModel::new(spec(300.0, -75.0), Region::Matched { min_g: 0.05 }, GlowNoise::default()).unwrap();
        assert!(m2.lit_pixels_5pct < m.lit_pixels_5pct);
        assert!(m2.centroid_row < m.centroid_row);
        // Middle is at the peak, far outside is dark.
        assert!((s.g(1920, 0) - 1.0).abs() < 1e-3);
        assert!(s.g(1920, 400) < 1e-6);
        // Entirely above the picture: refused.
        assert!(GlowModel::new(spec(300.0, -400.0), Region::Matched { min_g: 0.05 }, GlowNoise::default()).is_err());
    }

    #[test]
    fn noise_of_the_sum_matches_a_brute_force_picture() {
        // A small picture: draw it pixel by pixel many times and compare the
        // spread of the weighted mean with the model's prediction.
        let s = GlowSpec { width: 64, height: 32, diameter: 40.0, centre_row: 0.0, centre_col: 32.0, edge_sigma: 2.0 };
        let noise = GlowNoise { pixel: 3.0, row: 0.0, frame: 0.0, shot_gain: 0.0, quantise: false, reference: Reference::SameRows };
        let m = GlowModel::new(s.clone(), Region::Matched { min_g: 0.05 }, noise.clone()).unwrap();
        let mut rng = Rng::new(3);
        let (mut a, mut a2) = (0.0, 0.0);
        let n = 4000;
        for _ in 0..n {
            let (mut sw, mut swx) = (0.0, 0.0);
            for y in 0..s.height {
                for x in 0..s.width {
                    let g = s.g(x, y);
                    if g >= 0.05 {
                        let v = 20.0 + 10.0 * g + 3.0 * rng.normal();
                        sw += g;
                        swx += g * v;
                    }
                }
            }
            let mean = swx / sw;
            a += mean / n as f64;
            a2 += mean * mean / n as f64;
        }
        let sd = (a2 - a * a).sqrt();
        let pred = m.pixel_noise_of_mean();
        assert!((sd / pred - 1.0).abs() < 0.06, "brute {sd} model {pred}");
        assert!((a - (20.0 + 10.0 * m.signal_per_count)).abs() < 0.02, "mean {a}");
        // Effective pixels: SNR = peak / pixel noise * sqrt(effective).
        let snr = 10.0 * m.signal_per_count / pred;
        assert!((snr - 10.0 / 3.0 * m.effective_pixels.sqrt()).abs() < 1e-6 * snr);
    }

    #[test]
    fn rolling_shutter_spreads_the_light() {
        let m = GlowModel::new(spec(800.0, 0.0), Region::Matched { min_g: 0.05 }, GlowNoise::default()).unwrap();
        // No readout: lit fraction is the same for every row.
        let (s0, _) = m.lit(0.02, 0.04, 0.1, 0.0);
        assert!((s0 - m.signal_per_count).abs() < 1e-12);
        // Top row's exposure ends 2 ms before the light comes on: no light
        // without readout; with a 30 ms readout the lower rows are exposed
        // later and catch some.
        let (a, _) = m.lit(-0.022, 0.04, 0.1, 0.0);
        let (b, _) = m.lit(-0.022, 0.04, 0.1, 0.030);
        assert!(a.abs() < 1e-12 && b > 0.0);
    }

    #[test]
    fn ff_compress_follows_rms_rules() {
        // 252 values of 20 and four of 200: the four are removed from mean and std.
        let mut v = vec![20u8; 256];
        for k in [3, 50, 100, 200] {
            v[k] = 200;
        }
        let p = ff_compress(&v);
        assert_eq!(p, FfPixel { max: 200, max_frame: 3, ave: 20, std: 1 });
        // A fifth bright value stays in: mean and std rise.
        v[7] = 200;
        let q = ff_compress(&v);
        assert_eq!(q.ave, 20); // (251*20+200)/252 = 20.7 -> 20
        assert!(q.std >= 11, "std {}", q.std);
        let th = RmsThresholds::default();
        // A lone bright frame passes both thresholds; a steady pixel passes neither.
        let mut w = vec![25u8; 256];
        w[10] = 90;
        let f = ff_compress(&w);
        assert!(th.passes_det(&f) && th.passes_fb(&f));
        assert!(!th.passes_det(&ff_compress(&vec![25u8; 256])));
    }

    #[test]
    fn steady_flashing_raises_the_spread_and_a_short_burst_stands_out() {
        let th = RmsThresholds::default();
        let all = FlashPattern { fps: 25.0, exposure: 0.04, pulse: 0.1, first: 0, end: 256 };
        let c = pixel_cost(60.0, 25.0, 3.0, 0.25, &all, &th, 200, 1);
        // Lit ~10 % of the time, far more than the four frames RMS leaves
        // out: its own spread raises the threshold to about its own height.
        assert!(c.std_with > 3.0 * c.std_without, "std {} vs {}", c.std_with, c.std_without);
        assert!(c.magnitude_loss() > 0.5);
        // The same light flashing for only the last second of the block: the
        // few lit frames are mostly removed as the "top four", so it stands out.
        let burst = FlashPattern { first: 231, ..all };
        let b = pixel_cost(60.0, 25.0, 3.0, 0.25, &burst, &th, 200, 1);
        assert!(b.p_det > 0.9 && b.p_fb > 0.9, "burst det {} fb {}", b.p_det, b.p_fb);
        // A faint glow costs little and is not picked out.
        let f = pixel_cost(1.0, 25.0, 3.0, 0.25, &all, &th, 400, 2);
        assert!(f.magnitude_loss().abs() < 0.1, "loss {}", f.magnitude_loss());
        assert!(f.p_det <= f.p_det0 + 0.02 && f.p_fb <= f.p_fb0 + 0.02);
    }
}
