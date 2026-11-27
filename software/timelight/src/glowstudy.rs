//! The `glow-study` command: how large and how bright may the timing light's
//! out-of-focus glow be, what timing precision does it give, and what does it
//! cost RMS's meteor and star detection. Writes CSV tables, a generated
//! Markdown summary of them (`tables.md`) and example pictures (PNG).
//!
//! Everything here is simulation. RMS is not run: its FF statistics and
//! thresholds are re-implemented per pixel in [`crate::glow`].

use crate::estimate::Settings;
use crate::glow::{pixel_cost, render_frame, FlashPattern, GlowModel, GlowNoise, GlowSim, GlowSpec, PixelCost, Reference, Region, RmsThresholds};
use crate::extract::Rect;
use crate::rng::Rng;
use crate::sim::{par_map, run_trials, SimParams, TrialSummary};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const WIDTH: usize = 3840;
pub const HEIGHT: usize = 2160;
pub const DIAMETERS: [f64; 4] = [300.0, 500.0, 800.0, 1300.0];
/// Peak brightness the write-up recommends (counts above the sky).
pub const RECOMMENDED_PEAK: f64 = 6.0;

/// Everything assumed, in one place (the study's baseline).
#[derive(Debug, Clone)]
pub struct Baseline {
    /// Night-sky level, counts (8-bit).
    pub sky: f64,
    pub noise: GlowNoise,
    pub fps: f64,
    pub pulse: f64,
    /// Sensor readout time (top to bottom row), seconds; told to the estimator.
    pub readout: f64,
    /// Edge blur as a fraction of the diameter.
    pub edge_frac: f64,
    /// Glow centre column.
    pub centre_col: f64,
    /// RMS timestamp scatter, camera clock error, dropped frames.
    pub jitter: f64,
    pub drift_ppm: f64,
    pub drop: f64,
    /// Matched region: pixels at least this fraction of the peak.
    pub min_g: f64,
    /// Tell the estimator how the summed light is spread over rows (so it
    /// models the rolling shutter across a tall glow). False = the estimator
    /// assumes one row, the signal-weighted mean row.
    pub model_spread: bool,
}

impl Default for Baseline {
    fn default() -> Self {
        Baseline {
            sky: 25.0,
            noise: GlowNoise::default(),
            fps: 25.0,
            pulse: 0.100,
            readout: 0.030,
            edge_frac: 0.05,
            centre_col: WIDTH as f64 / 2.0,
            jitter: 0.002,
            drift_ppm: 30.0,
            drop: 0.01,
            min_g: 0.05,
            model_spread: true,
        }
    }
}

/// Where the glow's centre sits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// Centre on the top edge of the picture.
    OnEdge,
    /// Centre half a radius above the picture.
    HalfRadiusAbove,
}

impl Place {
    pub fn row(&self, d: f64) -> f64 {
        match self {
            Place::OnEdge => 0.0,
            Place::HalfRadiusAbove => -d / 4.0,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            Place::OnEdge => "on edge",
            Place::HalfRadiusAbove => "r/2 above",
        }
    }
}

/// Which pixels the analyser sums.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RegionKind {
    /// The whole glow, weighted by its own shape.
    Whole,
    /// A rectangle `rows` tall from the top edge, as wide as the part of the
    /// glow at least half as bright as its peak (what `rms --light` does).
    Strip(usize),
}

impl RegionKind {
    pub fn label(&self) -> String {
        match self {
            RegionKind::Whole => "whole glow".into(),
            RegionKind::Strip(h) => format!("strip {h} rows"),
        }
    }
}

pub fn spec(b: &Baseline, d: f64, place: Place) -> GlowSpec {
    GlowSpec { width: WIDTH, height: HEIGHT, diameter: d, centre_row: place.row(d), centre_col: b.centre_col, edge_sigma: b.edge_frac * d }
}

/// The strip rectangle: rows 0..h, columns where the glow in row h/2 is at
/// least half its peak.
pub fn strip_rect(s: &GlowSpec, h: usize) -> Rect {
    let y = h / 2;
    let xs: Vec<usize> = (0..s.width).filter(|&x| s.g(x, y) >= 0.5).collect();
    match (xs.first(), xs.last()) {
        (Some(&a), Some(&z)) => Rect { x: a, y: 0, w: z - a + 1, h },
        _ => Rect { x: (s.centre_col as usize).saturating_sub(5), y: 0, w: 10, h },
    }
}

pub fn model(b: &Baseline, s: GlowSpec, kind: RegionKind) -> Result<GlowModel, String> {
    let region = match kind {
        RegionKind::Whole => Region::Matched { min_g: b.min_g },
        RegionKind::Strip(h) => Region::Rect(strip_rect(&s, h)),
    };
    GlowModel::new(s, region, b.noise.clone())
}

/// Output scale handed to the estimator. Kept at 1 (counts): scaling the
/// values up by 100 was tried and made the estimator stop converging at very
/// high signal-to-noise (its tolerances are partly absolute).
const SCALE: f64 = 1.0;

/// Simulation parameters for one glow.
pub fn params(b: &Baseline, m: &Arc<GlowSim>, peak: f64, duration: f64) -> SimParams {
    SimParams {
        fps: b.fps,
        exposure: None,
        readout: b.readout,
        patch_row: 0.0,
        rows: HEIGHT as f64,
        reference_row: 0.0,
        pulse: b.pulse,
        offset: 0.120,
        drift_ppm: b.drift_ppm,
        jitter: b.jitter,
        background: b.sky,
        led: peak,
        saturation: 255.0,
        drop_prob: b.drop,
        duration,
        glow: Some(m.clone()),
        ..SimParams::default()
    }
}

/// What the estimator is told: frame rate, exposure (= frame period),
/// pulse length, readout time, and the glow's signal-weighted row.
pub fn settings(p: &SimParams, m: &GlowModel, model_spread: bool) -> Settings {
    let period = 1.0 / p.fps / (1.0 + p.drift_ppm * 1e-6);
    Settings {
        fps: Some(p.fps),
        exposure: Some(p.exposure.unwrap_or(period).min(period)),
        pulse: Some(p.pulse),
        readout: p.readout,
        patch_row: m.centroid_row,
        rows: p.rows,
        reference_row: 0.0,
        // the glow model never clips (sky + peak is kept below 255)
        saturation: 255.0 * SCALE,
        floor: 0.0,
        row_profile: if model_spread { m.row_profile() } else { Vec::new() },
        ..Settings::default()
    }
}

/// Run `runs` recordings at this brightness.
pub fn trial(b: &Baseline, m: &Arc<GlowSim>, peak: f64, duration: f64, runs: usize, seed: u64) -> Result<TrialSummary, String> {
    let p = params(b, m, peak, duration);
    let s = settings(&p, &m.model, b.model_spread);
    run_trials(&p, &s, runs, seed)
}

/// Does this set of runs reach `target` seconds? At least 90 % of runs must
/// give a result, and both the typical (rms) error and the median stated
/// uncertainty must be within the target.
pub fn meets(t: &TrialSummary, target: f64) -> bool {
    t.ok() as f64 >= 0.9 * t.runs as f64 && t.rms_error() <= target && t.stated_quantile(0.5) <= target
}

/// Faintest peak brightness (counts) meeting `target`, by halving the
/// interval in log brightness. `None` if even `hi` fails.
pub fn faintest(b: &Baseline, m: &Arc<GlowSim>, target: f64, duration: f64, runs: usize, max_b: f64) -> Result<Option<f64>, String> {
    // Step up by factors of two from very faint to the first brightness that
    // works (very bright glows can fail for other reasons, so do not start
    // from the top), then halve the interval.
    // Start well below where the simple scaling (error ~ 1/brightness/
    // sqrt(duration)) would put the answer for a large glow.
    let start = 0.004 * (target / 1e-3).max(0.01) * (60.0 / duration).sqrt();
    let mut lo = start;
    let mut hi = lo * 2.0;
    loop {
        if hi > max_b {
            return Ok(None);
        }
        if meets(&trial(b, m, hi, duration, runs, 1000)?, target) {
            break;
        }
        lo = hi;
        hi *= 2.0;
    }
    for _ in 0..5 {
        let mid = (lo * hi).sqrt();
        if meets(&trial(b, m, mid, duration, runs, 1000)?, target) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Ok(Some(hi))
}

fn sim(m: GlowModel) -> Arc<GlowSim> {
    Arc::new(GlowSim { model: m, scale: SCALE })
}

// ---------------------------------------------------------------------------
// RMS cost tables

/// RMS's per-pixel statistics on a grid of glow brightness, interpolated.
pub struct CostTable {
    pub b: Vec<f64>,
    pub c: Vec<PixelCost>,
}

impl CostTable {
    pub fn new(base: &Baseline, flash: &FlashPattern, th: &RmsThresholds, trials: usize) -> CostTable {
        let max_b = 255.0 - base.sky - 1.0;
        let mut b: Vec<f64> = vec![0.0];
        let mut v = 0.01;
        while v < max_b {
            b.push(v);
            v *= 1.15;
        }
        b.push(max_b);
        let c = par_map(&b, |&x| pixel_cost(x, base.sky, base.noise.pixel, base.noise.shot_gain, flash, th, trials, 77));
        CostTable { b, c }
    }
    /// Linear interpolation of a field.
    pub fn at(&self, x: f64, f: impl Fn(&PixelCost) -> f64) -> f64 {
        if x <= 0.0 {
            return f(&self.c[0]);
        }
        let k = self.b.partition_point(|&v| v < x);
        if k == 0 {
            return f(&self.c[0]);
        }
        if k >= self.b.len() {
            return f(&self.c[self.c.len() - 1]);
        }
        let (x0, x1) = (self.b[k - 1], self.b[k]);
        let t = (x - x0) / (x1 - x0);
        f(&self.c[k - 1]) * (1.0 - t) + f(&self.c[k]) * t
    }
}

/// The sky cost of one glow at one brightness.
#[derive(Debug, Clone, Default)]
pub struct SkyCost {
    pub ave_raise: f64,
    pub std_with: f64,
    pub std_without: f64,
    pub max_raise: f64,
    pub mag_loss_centre: f64,
    /// Fraction of the picture where meteors must be at least 0.1 / 0.5 mag brighter.
    pub frac_loss_01: f64,
    pub frac_loss_05: f64,
    /// Glow pixels expected to pass the meteor / fireball threshold per FF
    /// block, beyond the ordinary noise rate, and as a fraction of the picture.
    pub extra_det_pixels: f64,
    pub extra_fb_pixels: f64,
    pub p_det_centre: f64,
    pub p_fb_centre: f64,
}

pub fn sky_cost(m: &GlowModel, peak: f64, t: &CostTable) -> SkyCost {
    let total = (m.spec.width * m.spec.height) as f64;
    let mut c = SkyCost {
        ave_raise: t.at(peak, |c| c.ave_raise),
        std_with: t.at(peak, |c| c.std_with),
        std_without: t.at(0.0, |c| c.std_without),
        max_raise: t.at(peak, |c| c.max_raise),
        mag_loss_centre: t.at(peak, |c| c.magnitude_loss()),
        p_det_centre: t.at(peak, |c| c.p_det),
        p_fb_centre: t.at(peak, |c| c.p_fb),
        ..Default::default()
    };
    let (d0, f0) = (t.at(0.0, |c| c.p_det0), t.at(0.0, |c| c.p_fb0));
    for &(g, n) in &m.g_hist {
        let x = peak * g;
        let loss = t.at(x, |c| c.magnitude_loss());
        if loss >= 0.1 {
            c.frac_loss_01 += n as f64 / total;
        }
        if loss >= 0.5 {
            c.frac_loss_05 += n as f64 / total;
        }
        c.extra_det_pixels += n as f64 * (t.at(x, |c| c.p_det) - d0).max(0.0);
        c.extra_fb_pixels += n as f64 * (t.at(x, |c| c.p_fb) - f0).max(0.0);
    }
    c
}

// ---------------------------------------------------------------------------
// Output helpers

fn csv(path: &Path, header: &str, rows: &[Vec<String>]) -> Result<(), String> {
    let mut s = String::from(header);
    s.push('\n');
    for r in rows {
        s.push_str(&r.join(","));
        s.push('\n');
    }
    std::fs::write(path, s).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn md_table(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut s = format!("| {} |\n|{}|\n", header.join(" | "), header.iter().map(|_| "---").collect::<Vec<_>>().join("|"));
    for r in rows {
        let _ = writeln!(s, "| {} |", r.join(" | "));
    }
    s
}

fn f(v: f64, d: usize) -> String {
    if v.is_finite() {
        format!("{v:.d$}")
    } else {
        "-".into()
    }
}

/// Significant-figure formatting for brightness values.
fn sig(v: f64) -> String {
    if !v.is_finite() {
        return "-".into();
    }
    let a = v.abs();
    if a >= 100.0 {
        format!("{v:.0}")
    } else if a >= 10.0 {
        format!("{v:.1}")
    } else if a >= 1.0 {
        format!("{v:.2}")
    } else if a >= 0.1 {
        format!("{v:.3}")
    } else {
        format!("{v:.4}")
    }
}

fn opt_sig(v: Option<f64>) -> String {
    v.map_or("not reached".into(), sig)
}

pub fn write_png(path: &Path, w: usize, h: usize, px: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Grayscale);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| format!("{}: {e}", path.display()))?;
    wr.write_image_data(px).map_err(|e| format!("{}: {e}", path.display()))
}

/// Study options.
#[derive(Debug, Clone)]
pub struct StudyOptions {
    pub out: PathBuf,
    /// Fewer runs per point (for a quick look; the tables in the write-up use the full setting).
    pub quick: bool,
    /// Leave out the video-compression check.
    pub skip_compression: bool,
    /// Only these of the slow parts: "precision", "faintest", "sensitivity",
    /// "compression" (None = all). The rest always runs.
    pub only: Option<Vec<String>>,
}

impl StudyOptions {
    pub fn want(&self, part: &str) -> bool {
        self.only.as_ref().map_or(true, |v| v.iter().any(|x| x == part))
    }
}

struct Runs {
    short: usize,
    long: usize,
    bisect_short: usize,
    bisect_long: usize,
    cost_trials: usize,
}

/// Run the whole study.
pub fn run_study(o: &StudyOptions) -> Result<(), String> {
    std::fs::create_dir_all(&o.out).map_err(|e| format!("cannot create {}: {e}", o.out.display()))?;
    let runs = if o.quick {
        Runs { short: 8, long: 3, bisect_short: 10, bisect_long: 4, cost_trials: 150 }
    } else {
        Runs { short: 24, long: 6, bisect_short: 24, bisect_long: 6, cost_trials: 1500 }
    };
    let base = Baseline::default();
    let th = RmsThresholds::default();
    let places = [Place::OnEdge, Place::HalfRadiusAbove];
    let mut md = String::new();
    let started = std::time::Instant::now();
    let _ = writeln!(md, "# Glow study: generated tables\n");
    let _ = writeln!(
        md,
        "Written by `timelight glow-study --out {}`{}. Simulation only; RMS was not run. Assumptions: see STUDY-timing-light-glow.md section 2.\n",
        o.out.display(),
        if o.quick { " --quick (FEW RUNS: rough numbers)" } else { "" }
    );
    let _ = writeln!(
        md,
        "Baseline: {}x{} px, {} fps, exposure = frame period, pulse {} ms (told), readout {} ms (told; the estimator models the spread of the summed light over rows), sky {} counts, pixel noise {} counts, row noise {}, frame noise {}, photon-noise gain {} counts/e-, rounding to whole codes, reference in the same rows, edge blur sigma {} x D, RMS timestamp scatter {} ms, camera clock {} ppm, {}% frames dropped.\n",
        WIDTH, HEIGHT, base.fps, base.pulse * 1e3, base.readout * 1e3, base.sky, base.noise.pixel, base.noise.row, base.noise.frame,
        base.noise.shot_gain, base.edge_frac, base.jitter * 1e3, base.drift_ppm, base.drop * 100.0
    );

    // ---- 1. geometry
    eprintln!("glow-study: geometry");
    let mut geo_rows = Vec::new();
    let mut models: Vec<(f64, Place, Arc<GlowSim>, Arc<GlowSim>)> = Vec::new();
    for &d in &DIAMETERS {
        for &pl in &places {
            let s = spec(&base, d, pl);
            let whole = model(&base, s.clone(), RegionKind::Whole)?;
            let strip = model(&base, s.clone(), RegionKind::Strip(8))?;
            let total = (WIDTH * HEIGHT) as f64;
            let mask_px: usize = whole.g_hist.iter().map(|x| x.1).sum();
            let sr = strip_rect(&s, 8);
            geo_rows.push(vec![
                f(d, 0),
                pl.label().into(),
                f(s.centre_row, 0),
                whole.lit_pixels_5pct.to_string(),
                f(whole.lit_pixels_5pct as f64 / total * 100.0, 2),
                mask_px.to_string(),
                f(mask_px as f64 / total * 100.0, 2),
                whole.end_row.to_string(),
                f(whole.centroid_row, 0),
                f(whole.effective_pixels, 0),
                format!("{}x{}", sr.w, sr.h),
                f(strip.effective_pixels, 0),
            ]);
            models.push((d, pl, sim(whole), sim(strip)));
        }
    }
    let geo_head = "diameter_px,place,centre_row,pixels_lit_5pct,picture_pct_lit_5pct,pixels_lit_1pct,picture_pct_lit_1pct,rows_reached,signal_row,effective_pixels_whole,strip_rect,effective_pixels_strip";
    csv(&o.out.join("geometry.csv"), geo_head, &geo_rows)?;
    let _ = writeln!(md, "## 1. Geometry\n\nPixels lit to at least 5 % (1 %) of the peak; *effective pixels* E: the summed glow's signal-to-noise for pixel noise alone is (peak / pixel noise) x sqrt(E).\n");
    md.push_str(&md_table(&geo_head.split(',').collect::<Vec<_>>(), &geo_rows));

    // ---- 2. precision vs brightness
    if o.want("precision") {
    eprintln!("glow-study: precision against brightness ({:.0} s so far)", started.elapsed().as_secs_f64());
    let grid: Vec<f64> = (0..15).map(|k| 0.01 * 2f64.powi(k)).filter(|&b| b + base.sky < 255.0).collect();
    let mut prec_rows = Vec::new();
    for (d, pl, whole, strip) in &models {
        for (kind, m) in [(RegionKind::Whole, whole), (RegionKind::Strip(8), strip)] {
            for &dur in &[60.0, 600.0] {
                if kind != RegionKind::Whole && dur > 100.0 {
                    continue;
                }
                let n = if dur > 100.0 { runs.long } else { runs.short };
                for (gi, &bv) in grid.iter().enumerate() {
                    // 10-minute runs: every other brightness (they are slow).
                    if dur > 100.0 && gi % 2 == 1 {
                        continue;
                    }
                    let t = trial(&base, m, bv, dur, n, 1)?;
                    prec_rows.push(vec![
                        f(*d, 0),
                        pl.label().into(),
                        kind.label(),
                        f(dur, 0),
                        sig(bv),
                        f(bv / base.noise.pixel, 4),
                        t.runs.to_string(),
                        t.ok().to_string(),
                        f(t.rms_error() * 1e3, 4),
                        f(t.abs_error_quantile(0.95) * 1e3, 4),
                        f(t.stated_quantile(0.5) * 1e3, 4),
                    ]);
                }
            }
        }
    }
    let prec_head = "diameter_px,place,region,duration_s,peak_counts,peak_over_pixel_noise,runs,ok,rms_error_ms,p95_error_ms,median_stated_ms";
    csv(&o.out.join("precision.csv"), prec_head, &prec_rows)?;
    // Compact Markdown: whole glow, rms error by brightness.
    let _ = writeln!(md, "\n## 2. Timing error against peak brightness (whole glow summed)\n\nTypical (rms) error in ms over the runs that gave a result; `x/y` = results out of runs where not all succeeded. Full table with the 8-row strip: precision.csv.\n");
    for &dur in &[60.0, 600.0] {
        let mut head: Vec<String> = vec!["D px".into(), "place".into()];
        head.extend(grid.iter().map(|b| format!("B={}", sig(*b))));
        let mut rows = Vec::new();
        for (d, pl, _, _) in &models {
            let mut r = vec![f(*d, 0), pl.label().into()];
            for &bv in &grid {
                let row = prec_rows.iter().find(|x| x[0] == f(*d, 0) && x[1] == pl.label() && x[2] == "whole glow" && x[3] == f(dur, 0) && x[4] == sig(bv));
                r.push(match row {
                    Some(x) if x[6] == x[7] => x[8].clone(),
                    Some(x) if x[7] == "0" => format!("0/{}", x[6]),
                    Some(x) => format!("{} ({}/{})", x[8], x[7], x[6]),
                    None => "-".into(),
                });
            }
            rows.push(r);
        }
        let _ = writeln!(md, "### {} s\n", dur);
        md.push_str(&md_table(&head.iter().map(|s| s.as_str()).collect::<Vec<_>>(), &rows));
        md.push('\n');
    }

    }

    // ---- 3. faintest workable glow
    let max_b = 255.0 - base.sky - 1.0;
    let mut thr: Vec<(f64, Place, Option<f64>, Option<f64>, Option<f64>)> = Vec::new(); // whole: 0.1 ms/60 s, 1 ms/60 s, 0.1 ms/600 s
    if o.want("faintest") {
    eprintln!("glow-study: faintest workable glow ({:.0} s so far)", started.elapsed().as_secs_f64());
    let mut thr_rows = Vec::new();
    for (d, pl, whole, strip) in &models {
        let w01 = faintest(&base, whole, 1e-4, 60.0, runs.bisect_short, max_b)?;
        let w1 = faintest(&base, whole, 1e-3, 60.0, runs.bisect_short, max_b)?;
        let w01l = faintest(&base, whole, 1e-4, 600.0, runs.bisect_long, max_b)?;
        let s01 = faintest(&base, strip, 1e-4, 60.0, runs.bisect_short, max_b)?;
        let s1 = faintest(&base, strip, 1e-3, 60.0, runs.bisect_short, max_b)?;
        let fr = |v: Option<f64>| v.map_or("-".to_string(), |x| f(x / base.noise.pixel, 3));
        thr_rows.push(vec![
            f(*d, 0),
            pl.label().into(),
            opt_sig(w01),
            fr(w01),
            opt_sig(w1),
            fr(w1),
            opt_sig(w01l),
            opt_sig(s01),
            opt_sig(s1),
        ]);
        thr.push((*d, *pl, w01, w1, w01l));
    }
    let thr_head = "diameter_px,place,whole_0.1ms_60s_counts,whole_0.1ms_60s_x_pixel_noise,whole_1ms_60s_counts,whole_1ms_60s_x_pixel_noise,whole_0.1ms_600s_counts,strip8_0.1ms_60s_counts,strip8_1ms_60s_counts";
    csv(&o.out.join("faintest.csv"), thr_head, &thr_rows)?;
    let _ = writeln!(md, "\n## 3. Faintest workable glow (peak counts above sky, 8-bit; and as a multiple of the pixel noise {})\n\nCriterion: at least 90 % of runs give a result, typical error and median stated uncertainty both within the target. Brightness found by doubling from well below the expected answer to the first that works, then halving the interval 5 times (about 2 % resolution); {} runs per point for 60 s, {} for 600 s.\n", base.noise.pixel, runs.bisect_short, runs.bisect_long);
    md.push_str(&md_table(&thr_head.split(',').collect::<Vec<_>>(), &thr_rows));
    }

    // ---- 4. sky cost
    eprintln!("glow-study: RMS cost tables ({:.0} s so far)", started.elapsed().as_secs_f64());
    let flash_all = FlashPattern { fps: base.fps, exposure: 1.0 / base.fps, pulse: base.pulse, first: 0, end: 256 };
    let table = CostTable::new(&base, &flash_all, &th, runs.cost_trials);
    // per-pixel table
    let mut pix_rows = Vec::new();
    for (k, &bv) in table.b.iter().enumerate() {
        if k % 3 != 0 && k + 1 != table.b.len() {
            continue;
        }
        let c = &table.c[k];
        pix_rows.push(vec![
            sig(bv),
            f(bv / base.noise.pixel, 3),
            f(c.ave_raise, 3),
            f(c.std_with, 2),
            f(c.std_without, 2),
            f(c.max_raise, 2),
            f(c.p_det, 4),
            f(c.p_det0, 4),
            f(c.p_fb, 4),
            f(c.p_fb0, 4),
            f(c.meteor_needed, 2),
            f(c.meteor_needed0, 2),
            f(c.magnitude_loss(), 3),
        ]);
    }
    let pix_head = "glow_counts,glow_x_pixel_noise,ff_ave_raise,ff_std_with,ff_std_without,ff_max_raise,p_meteor_threshold,p_meteor_threshold_no_glow,p_fireball_threshold,p_fireball_threshold_no_glow,meteor_needed_counts,meteor_needed_no_glow,meteor_mag_loss";
    csv(&o.out.join("rms-pixel.csv"), pix_head, &pix_rows)?;
    let _ = writeln!(md, "\n## 4. What RMS's FF statistics do at one pixel (light flashing all the time)\n\nRe-implementation of RMS `compressFrames` and its two thresholds, {} FF blocks of 256 frames per brightness. `p_*`: fraction of blocks in which the pixel passes the threshold by itself. Meteor loss: how much brighter (magnitudes) a meteor must be to pass at this pixel.\n", runs.cost_trials);
    md.push_str(&md_table(&pix_head.split(',').collect::<Vec<_>>(), &pix_rows));

    let mut cost_rows = Vec::new();
    for (d, pl, whole, _) in &models {
        let th_for = thr.iter().find(|x| x.0 == *d && x.1 == *pl);
        let mut list: Vec<(String, f64)> = Vec::new();
        if let Some(t) = th_for {
            if let Some(v) = t.2 {
                list.push(("faintest for 0.1 ms in 60 s".into(), v));
            }
            if let Some(v) = t.3 {
                list.push(("faintest for 1 ms in 60 s".into(), v));
            }
        }
        for v in [1.0, 3.0, 6.0, 10.0, 30.0, 100.0, 200.0] {
            list.push((format!("fixed {v}"), v));
        }
        for (label, bv) in list {
            let c = sky_cost(&whole.model, bv, &table);
            cost_rows.push(vec![
                f(*d, 0),
                pl.label().into(),
                label,
                sig(bv),
                f(c.ave_raise, 3),
                f(c.std_without, 2),
                f(c.std_with, 2),
                f(c.max_raise, 2),
                f(c.mag_loss_centre, 3),
                f(c.frac_loss_01 * 100.0, 3),
                f(c.frac_loss_05 * 100.0, 3),
                f(c.extra_det_pixels, 1),
                f(c.extra_det_pixels / (WIDTH * HEIGHT) as f64 * 100.0, 4),
                f(c.extra_fb_pixels, 1),
            ]);
        }
    }
    let cost_head = "diameter_px,place,case,peak_counts,ave_raise_centre,std_no_glow,std_centre,max_raise_centre,meteor_mag_loss_centre,picture_pct_loss_ge_0.1mag,picture_pct_loss_ge_0.5mag,extra_meteor_threshold_pixels_per_block,white_ratio_added_pct,extra_fireball_threshold_pixels_per_block";
    csv(&o.out.join("sky-cost.csv"), cost_head, &cost_rows)?;
    let _ = writeln!(md, "\n## 5. Sky cost of each glow, unmasked, flashing all the time\n\nRMS's `max_white_ratio` (template .config) is 5 % of the picture; the ordinary noise rate is subtracted from the extra-pixel counts.\n");
    md.push_str(&md_table(&cost_head.split(',').collect::<Vec<_>>(), &cost_rows));

    // ---- 5. short calibration runs: blocks with only part flashing
    eprintln!("glow-study: calibration runs and pulse lengths ({:.0} s so far)", started.elapsed().as_secs_f64());
    let mut burst_rows = Vec::new();
    let secs = [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 10.24];
    let burst_b = [1.0, 3.0, 10.0, 15.0, 20.0, 30.0, 60.0];
    let combos: Vec<(f64, f64)> = burst_b.iter().flat_map(|&bv| secs.iter().map(move |&s| (bv, s))).collect();
    let res = par_map(&combos, |&(bv, s)| {
        let frames = ((s * base.fps).round() as usize).min(256);
        let fl = FlashPattern { first: 256 - frames, ..flash_all };
        pixel_cost(bv, base.sky, base.noise.pixel, base.noise.shot_gain, &fl, &th, runs.cost_trials / 2, 91)
    });
    for ((bv, s), c) in combos.iter().zip(&res) {
        burst_rows.push(vec![sig(*bv), f(*s, 2), f(c.p_det, 4), f(c.p_det0, 4), f(c.p_fb, 4), f(c.p_fb0, 4), f(c.std_with, 2), f(c.magnitude_loss(), 3)]);
    }
    let burst_head = "glow_counts,seconds_flashing_in_block,p_meteor_threshold,p_meteor_threshold_no_glow,p_fireball_threshold,p_fireball_threshold_no_glow,ff_std,meteor_mag_loss";
    csv(&o.out.join("burst-edges.csv"), burst_head, &burst_rows)?;
    let _ = writeln!(md, "\n## 6. Short calibration runs: the FF block where flashing starts or stops\n\nThe light flashes only for the last N seconds of a 256-frame (10.24 s) block. One pixel at the given glow brightness.\n");
    md.push_str(&md_table(&burst_head.split(',').collect::<Vec<_>>(), &burst_rows));

    // ---- 6. pulse length
    let pulses = [0.060, 0.100, 0.180, 0.340, 0.500];
    let (d_ref, pl_ref) = (800.0, Place::OnEdge);
    let m_ref = models.iter().find(|x| x.0 == d_ref && x.1 == pl_ref).map(|x| x.2.clone()).ok_or("internal: reference glow")?;
    let b_ref = thr.iter().find(|x| x.0 == d_ref && x.1 == pl_ref).and_then(|x| x.2).unwrap_or(1.0);
    let mut pulse_rows = Vec::new();
    for &pu in &pulses {
        let bq = Baseline { pulse: pu, ..base.clone() };
        let t = trial(&bq, &m_ref, b_ref, 60.0, runs.short, 1)?;
        let t2 = trial(&bq, &m_ref, b_ref / 4.0, 60.0, runs.short, 1)?;
        let fl = FlashPattern { pulse: pu, ..flash_all };
        let ct = CostTable::new(&bq, &fl, &th, runs.cost_trials / 3);
        // brightest pixel value that stays "unnoticed": meteor-threshold rate
        // at most the noise rate + 0.01 and loss under 0.1 mag
        let p0 = ct.at(0.0, |c| c.p_det0);
        let mut quiet = 0.0;
        for (k, &bv) in ct.b.iter().enumerate() {
            let c = &ct.c[k];
            if c.p_det <= p0 + 0.01 && c.magnitude_loss() < 0.1 {
                quiet = bv;
            } else {
                break;
            }
        }
        let peak_det = ct.c.iter().map(|c| c.p_det).fold(0.0, f64::max);
        let peak_fb = ct.c.iter().map(|c| c.p_fb).fold(0.0, f64::max);
        pulse_rows.push(vec![
            f(pu * 1e3, 0),
            f(pu * base.fps, 2),
            sig(b_ref),
            format!("{}/{}", t.ok(), t.runs),
            f(t.rms_error() * 1e3, 4),
            f(t.stated_quantile(0.5) * 1e3, 4),
            format!("{}/{}", t2.ok(), t2.runs),
            f(t2.rms_error() * 1e3, 4),
            sig(quiet),
            f(peak_det, 3),
            f(peak_fb, 3),
            f(ct.at(10.0, |c| c.magnitude_loss()), 3),
        ]);
    }
    let pulse_head = "pulse_ms,pulse_frames,peak_counts,ok_at_peak,rms_error_ms,median_stated_ms,ok_at_quarter_peak,rms_error_quarter_ms,brightest_unnoticed_pixel_counts,worst_p_meteor_threshold_any_brightness,worst_p_fireball_threshold_any_brightness,meteor_mag_loss_at_10_counts";
    csv(&o.out.join("pulse-length.csv"), pulse_head, &pulse_rows)?;
    let _ = writeln!(md, "\n## 7. Pulse length (frames lit per second), D = {d_ref} px on the edge, at the faintest 0.1 ms brightness for 100 ms ({})\n", sig(b_ref));
    md.push_str(&md_table(&pulse_head.split(',').collect::<Vec<_>>(), &pulse_rows));

    // ---- 7. sensitivity
    if o.want("sensitivity") {
    eprintln!("glow-study: sensitivity ({:.0} s so far)", started.elapsed().as_secs_f64());
    let mut sens_rows = Vec::new();
    let variants: Vec<(String, Baseline, Option<RegionKind>)> = vec![
        ("baseline".into(), base.clone(), None),
        ("pixel noise 1.5".into(), Baseline { noise: GlowNoise { pixel: 1.5, ..base.noise.clone() }, ..base.clone() }, None),
        ("pixel noise 6".into(), Baseline { noise: GlowNoise { pixel: 6.0, ..base.noise.clone() }, ..base.clone() }, None),
        ("global shutter (readout 0)".into(), Baseline { readout: 0.0, ..base.clone() }, None),
        ("rolling shutter NOT modelled (one row assumed)".into(), Baseline { model_spread: false, ..base.clone() }, None),
        ("readout 15 ms".into(), Baseline { readout: 0.015, ..base.clone() }, None),
        ("sharp edge (0.02 D)".into(), Baseline { edge_frac: 0.02, ..base.clone() }, None),
        ("soft edge (0.15 D)".into(), Baseline { edge_frac: 0.15, ..base.clone() }, None),
        ("no row noise".into(), Baseline { noise: GlowNoise { row: 0.0, ..base.noise.clone() }, ..base.clone() }, None),
        ("row noise 1.0".into(), Baseline { noise: GlowNoise { row: 1.0, ..base.noise.clone() }, ..base.clone() }, None),
        (
            "row noise 1.0 and reference 100 rows elsewhere".into(),
            Baseline { noise: GlowNoise { row: 1.0, reference: Reference::Separate { rows: 100, cols: WIDTH }, ..base.noise.clone() }, ..base.clone() },
            None,
        ),
        ("reference 100 rows elsewhere".into(), Baseline { noise: GlowNoise { reference: Reference::Separate { rows: 100, cols: WIDTH }, ..base.noise.clone() }, ..base.clone() }, None),
        ("timestamp scatter 1 ms".into(), Baseline { jitter: 0.001, ..base.clone() }, None),
        ("timestamp scatter 4 ms".into(), Baseline { jitter: 0.004, ..base.clone() }, None),
        ("in the top-left corner (centre column 0)".into(), Baseline { centre_col: 0.0, ..base.clone() }, None),
        ("strip 32 rows".into(), base.clone(), Some(RegionKind::Strip(32))),
    ];
    for (label, bv, kind) in &variants {
        let s = spec(bv, d_ref, pl_ref);
        let m = sim(model(bv, s, kind.unwrap_or(RegionKind::Whole))?);
        let n_s = (runs.bisect_short * 2 / 3).max(4);
        let v01 = faintest(bv, &m, 1e-4, 60.0, n_s, max_b)?;
        let v1 = faintest(bv, &m, 1e-3, 60.0, n_s, max_b)?;
        sens_rows.push(vec![
            label.clone(),
            opt_sig(v01),
            v01.map_or("-".into(), |x| f(x / bv.noise.pixel, 3)),
            opt_sig(v1),
            v1.map_or("-".into(), |x| f(x / bv.noise.pixel, 3)),
            f(m.model.effective_pixels, 0),
        ]);
    }
    let sens_head = "variant (D=800 on edge),0.1ms_60s_counts,0.1ms_60s_x_pixel_noise,1ms_60s_counts,1ms_60s_x_pixel_noise,effective_pixels";
    csv(&o.out.join("sensitivity.csv"), sens_head, &sens_rows)?;
    let _ = writeln!(md, "\n## 8. Sensitivity of the faintest workable glow to the assumptions (D = 800 px, centre on the top edge, whole glow)\n");
    md.push_str(&md_table(&sens_head.split(',').collect::<Vec<_>>(), &sens_rows));
    }

    // ---- 8. compression check
    if !o.skip_compression && o.want("compression") {
        eprintln!("glow-study: video compression check ({:.0} s so far)", started.elapsed().as_secs_f64());
        let rows = compression_check(&base, if o.quick { 12.0 } else { 60.0 })?;
        let head = "bitrate_label,bitrate_bps_small_picture,equivalent_4k_mbit_s,peak_counts,peak_x_pixel_noise,gain_uncompressed,gain_compressed,noise_uncompressed,noise_compressed,status_uncompressed,error_uncompressed_ms,status_compressed,error_compressed_ms,stated_compressed_ms";
        csv(&o.out.join("compression.csv"), head, &rows)?;
        let _ = writeln!(md, "\n## 9. Does a faint glow survive H.264? (openh264, small picture, indicative only)\n\n{} x {} picture with a glow of diameter {} px on the top edge (4K scaled down by 6), {} s, encoded with the openh264 encoder built into timelight, decoded, then summed exactly as at 4K. Bit rate is scaled from 4K by pixel count. *gain*: how much of the light's true brightness change survives (1 = all); *noise*: scatter of the summed value per frame, counts. The camera's own encoder will differ.\n", SMALL_W, SMALL_H, SMALL_D, if o.quick { 12 } else { 60 });
        md.push_str(&md_table(&head.split(',').collect::<Vec<_>>(), &rows));
    }

    // ---- 9. pictures
    eprintln!("glow-study: pictures ({:.0} s so far)", started.elapsed().as_secs_f64());
    // The recommended brightness (see the write-up): 6 counts, twice the
    // pixel noise, above the video encoder's dead band and below RMS's notice.
    let pics = pictures(&o.out, &base, d_ref, pl_ref, RECOMMENDED_PEAK, 120.0, &th)?;
    let _ = writeln!(md, "\n## 10. Pictures\n");
    for p in pics {
        let _ = writeln!(md, "- `{p}`");
    }
    let _ = writeln!(md, "\nRun time: {:.0} s.", started.elapsed().as_secs_f64());
    std::fs::write(o.out.join("tables.md"), md).map_err(|e| format!("cannot write tables.md: {e}"))?;
    eprintln!("glow-study: done in {:.0} s; tables in {}", started.elapsed().as_secs_f64(), o.out.join("tables.md").display());
    Ok(())
}

const SMALL_W: usize = 640;
const SMALL_H: usize = 360;
const SMALL_D: f64 = 217.0;

/// Encode a small picture with a faint flashing glow, decode it, sum the glow
/// and compare with the same frames uncompressed.
pub fn compression_check(base: &Baseline, duration: f64) -> Result<Vec<Vec<String>>, String> {
    use crate::estimate::{estimate, Observation};
    use crate::model::lit_fraction;
    let s = GlowSpec { width: SMALL_W, height: SMALL_H, diameter: SMALL_D, centre_row: 0.0, centre_col: SMALL_W as f64 / 2.0, edge_sigma: base.edge_frac * SMALL_D };
    let g: Vec<f64> = (0..SMALL_H).flat_map(|y| (0..SMALL_W).map(move |x| (x, y))).map(|(x, y)| s.g(x, y)).collect();
    let w: Vec<f64> = g.iter().map(|&v| if v >= base.min_g { v } else { 0.0 }).collect();
    let sw: f64 = w.iter().sum();
    // same-row reference: pixels in rows the glow reaches but where g < 0.01
    let rows_with: Vec<usize> = (0..SMALL_H).filter(|&y| (0..SMALL_W).any(|x| w[y * SMALL_W + x] > 0.0)).collect();
    let fps = base.fps;
    let period = 1.0 / fps;
    let n = (duration * fps) as usize;
    let readout = base.readout; // same readout time, top row to bottom row
    let px4k = (WIDTH * HEIGHT) as f64;
    let small = (SMALL_W * SMALL_H) as f64;
    let rates: Vec<(String, Option<u32>, f64)> = vec![
        ("4 Mbit/s at 4K".into(), Some((4e6 * small / px4k) as u32), 4.0),
        ("8 Mbit/s at 4K".into(), Some((8e6 * small / px4k) as u32), 8.0),
        ("16 Mbit/s at 4K".into(), Some((16e6 * small / px4k) as u32), 16.0),
        ("32 Mbit/s at 4K".into(), Some((32e6 * small / px4k) as u32), 32.0),
        ("fixed quality QP 10-24".into(), None, f64::NAN),
    ];
    let peaks = [0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0];
    let jobs: Vec<(usize, f64)> = (0..rates.len()).flat_map(|r| peaks.iter().map(move |&b| (r, b))).collect();
    let out = par_map(&jobs, |&(ri, peak)| -> Result<Vec<String>, String> {
        let (label, rate, eq) = &rates[ri];
        let mut rng = Rng::new(500 + (peak * 100.0) as u64);
        let phase = rng.uniform();
        let offset = 0.120;
        let mut frames: Vec<Vec<u8>> = Vec::with_capacity(n);
        let mut truth = Vec::with_capacity(n);
        let mut times = Vec::with_capacity(n);
        for k in 0..n {
            let s_top = phase + k as f64 * period;
            let row_lit: Vec<f64> = (0..SMALL_H).map(|y| lit_fraction(s_top + 0.5 * period + readout * (y as f64 + 0.5) / SMALL_H as f64, period, base.pulse).f).collect();
            let mut px = vec![0u8; SMALL_W * SMALL_H];
            let mut sig = 0.0;
            for y in 0..SMALL_H {
                let rn = base.noise.row * rng.normal();
                for x in 0..SMALL_W {
                    let i = y * SMALL_W + x;
                    let light = peak * g[i] * row_lit[y];
                    sig += w[i] * light;
                    let sd = (base.noise.pixel.powi(2) + base.noise.shot_gain * light).sqrt();
                    let v = base.sky + light + rn + sd * rng.normal();
                    px[i] = v.round().clamp(0.0, 255.0) as u8;
                }
            }
            truth.push(sig / sw);
            times.push(1_800_000_000.0 + s_top + 0.5 * period + offset + base.jitter * rng.normal());
            frames.push(px);
        }
        let sum_frame = |px: &[u8]| -> (f64, f64) {
            let mut a = 0.0;
            for (i, &v) in px.iter().enumerate() {
                if w[i] > 0.0 {
                    a += w[i] * v as f64;
                }
            }
            // reference: same rows, unlit pixels, weighted per row like the region
            let mut rf = 0.0;
            let mut rw = 0.0;
            for &y in &rows_with {
                let wr: f64 = (0..SMALL_W).map(|x| w[y * SMALL_W + x]).sum();
                let (mut s, mut c) = (0.0, 0.0);
                for x in 0..SMALL_W {
                    if g[y * SMALL_W + x] < 0.01 {
                        s += px[y * SMALL_W + x] as f64;
                        c += 1.0;
                    }
                }
                if c > 0.0 {
                    rf += wr * s / c;
                    rw += wr;
                }
            }
            (a / sw, rf / rw.max(1e-9))
        };
        let raw: Vec<(f64, f64)> = frames.iter().map(|p| sum_frame(p)).collect();
        let enc = crate::video::encode_grey_at(SMALL_W, SMALL_H, fps, frames.into_iter(), true, 50, *rate)?;
        let mut info = crate::h264::StreamInfo::default();
        let mut packets = Vec::new();
        let mut bytes = 0usize;
        for (k, (key, d)) in enc.into_iter().enumerate() {
            for nal in crate::h264::split_annexb(&d) {
                info.note_nal(nal);
            }
            info.frames += 1;
            bytes += d.len();
            packets.push(crate::video::Packet { ts: k as f64 / fps, keyframe: key, data: d });
        }
        let dm = crate::video::Demuxed { info, width: SMALL_W, height: SMALL_H, packets, muxing_app: String::new() };
        let mut dec: Vec<(f64, f64)> = Vec::with_capacity(n);
        crate::video::decode_luma(&dm, |p| {
            dec.push(sum_frame(p));
            Ok(())
        })?;
        if dec.len() != raw.len() {
            return Err(format!("decoder gave {} of {} frames", dec.len(), raw.len()));
        }
        // gain: regression of (region - reference) on the true signal
        let fit = |v: &[(f64, f64)]| -> (f64, f64) {
            let y: Vec<f64> = v.iter().map(|(a, b)| a - b).collect();
            let mx = truth.iter().sum::<f64>() / n as f64;
            let my = y.iter().sum::<f64>() / n as f64;
            let (mut sxy, mut sxx) = (0.0, 0.0);
            for k in 0..n {
                sxy += (truth[k] - mx) * (y[k] - my);
                sxx += (truth[k] - mx).powi(2);
            }
            let k = sxy / sxx;
            let res: f64 = (0..n).map(|i| (y[i] - my - k * (truth[i] - mx)).powi(2)).sum::<f64>() / (n as f64 - 2.0);
            (k, res.sqrt())
        };
        let (g_raw, n_raw) = fit(&raw);
        let (g_dec, n_dec) = fit(&dec);
        let settings = Settings {
            fps: Some(fps),
            exposure: Some(period),
            pulse: Some(base.pulse),
            readout,
            patch_row: {
                // signal-weighted row
                let (mut a, mut b) = (0.0, 0.0);
                for y in 0..SMALL_H {
                    let r: f64 = (0..SMALL_W).map(|x| w[y * SMALL_W + x] * g[y * SMALL_W + x]).sum();
                    a += r * (y as f64 + 0.5);
                    b += r;
                }
                a / b
            },
            rows: SMALL_H as f64,
            saturation: 255.0 * SCALE,
            floor: 0.0,
            // the summed light's spread over rows (rolling shutter), as at 4K
            row_profile: (0..SMALL_H)
                .map(|y| (y as f64 + 0.5, (0..SMALL_W).map(|x| w[y * SMALL_W + x] * g[y * SMALL_W + x]).sum::<f64>()))
                .filter(|r| r.1 > 0.0)
                .collect(),
            ..Settings::default()
        };
        let run = |v: &[(f64, f64)]| -> (String, f64) {
            let obs: Vec<Observation> = v.iter().zip(&times).map(|((a, b), &t)| Observation { t, patch: a * SCALE, background: Some(b * SCALE), frame: None }).collect();
            match estimate(&obs, &settings) {
                Ok(e) => (e.status.code().to_string(), e.offset.map_or(f64::NAN, |o| (o - offset) * 1e3)),
                Err(er) => (format!("error: {er}"), f64::NAN),
            }
        };
        let (st_r, er_r) = run(&raw);
        let (st_c, er_c) = run(&dec);
        let stated = {
            let obs: Vec<Observation> = dec.iter().zip(&times).map(|((a, b), &t)| Observation { t, patch: a * SCALE, background: Some(b * SCALE), frame: None }).collect();
            estimate(&obs, &settings).ok().and_then(|e| e.uncertainty).map_or(f64::NAN, |u| u * 1e3)
        };
        let actual_bps = bytes as f64 * 8.0 / duration;
        Ok(vec![
            label.clone(),
            f(actual_bps, 0),
            if eq.is_finite() { f(*eq, 0) } else { f(actual_bps * px4k / small / 1e6, 1) },
            sig(peak),
            f(peak / base.noise.pixel, 3),
            f(g_raw, 3),
            f(g_dec, 3),
            f(n_raw, 4),
            f(n_dec, 4),
            st_r,
            f(er_r, 3),
            st_c,
            f(er_c, 3),
            f(stated, 3),
        ])
    });
    out.into_iter().collect()
}

/// Example pictures: one lit frame at the recommended and a too-bright
/// brightness (top half of the picture, every second pixel), a contrast-
/// stretched copy of the faint one, and RMS's FF standard-deviation and
/// maximum images for the bright one.
pub fn pictures(dir: &Path, base: &Baseline, d: f64, place: Place, faint: f64, bright: f64, _th: &RmsThresholds) -> Result<Vec<String>, String> {
    let s = spec(base, d, place);
    let mut names = Vec::new();
    let rows = HEIGHT / 2;
    for (label, peak) in [("recommended", faint), ("too-bright", bright)] {
        let mut rng = Rng::new(9);
        let (w, h, px) = render_frame(&s, base.sky, peak, 1.0, &base.noise, rows, 2, &mut rng);
        let name = format!("glow-D{}-{}-{}counts-frame.png", d as usize, label, sig(peak));
        write_png(&dir.join(&name), w, h, &px)?;
        names.push(name);
        if label == "recommended" {
            // Average 64 lit frames (what a summing analyser effectively sees), stretched.
            let mut acc = vec![0.0f64; w * h];
            let k = 64;
            for _ in 0..k {
                let (_, _, p2) = render_frame(&s, base.sky, peak, 1.0, &base.noise, rows, 2, &mut rng);
                for (a, &v) in acc.iter_mut().zip(&p2) {
                    *a += v as f64 / k as f64;
                }
            }
            // 8x8 block average then stretch so the peak sits at about 180
            let bs = 8;
            let gain = (120.0 / peak.max(1e-3)).min(400.0);
            let (wb, hb) = (w / bs, h / bs);
            let mut out = vec![0u8; wb * hb];
            for yb in 0..hb {
                for xb in 0..wb {
                    let mut sacc = 0.0;
                    for y in 0..bs {
                        for x in 0..bs {
                            sacc += acc[(yb * bs + y) * w + xb * bs + x];
                        }
                    }
                    let v = (sacc / (bs * bs) as f64 - base.sky) * gain + 60.0;
                    out[yb * wb + xb] = v.round().clamp(0.0, 255.0) as u8;
                }
            }
            let name = format!("glow-D{}-{}-{}counts-averaged-stretched.png", d as usize, label, sig(peak));
            write_png(&dir.join(&name), wb, hb, &out)?;
            names.push(name);
        } else {
            // FF statistics over one 256-frame block, every 4th pixel.
            let step = 4;
            let (w, h) = (WIDTH / step, rows / step);
            let flash = FlashPattern { fps: base.fps, exposure: 1.0 / base.fps, pulse: base.pulse, first: 0, end: 256 };
            let coords: Vec<usize> = (0..w * h).collect();
            let phase = 0.37;
            let stats = par_map(&coords, |&i| {
                let (x, y) = ((i % w) * step, (i / w) * step);
                let mut r = Rng::new(1000 + i as u64);
                let v = crate::glow::pixel_block(256, base.sky, peak * s.g(x, y), base.noise.pixel, base.noise.shot_gain, &flash, phase, None, &mut r);
                crate::glow::ff_compress(&v)
            });
            let std_img: Vec<u8> = stats.iter().map(|p| (p.std as f64 * 4.0).min(255.0) as u8).collect();
            let max_img: Vec<u8> = stats.iter().map(|p| p.max).collect();
            let n1 = format!("glow-D{}-{}-{}counts-ff-stdpixel-x4.png", d as usize, label, sig(peak));
            let n2 = format!("glow-D{}-{}-{}counts-ff-maxpixel.png", d as usize, label, sig(peak));
            write_png(&dir.join(&n1), w, h, &std_img)?;
            write_png(&dir.join(&n2), w, h, &max_img)?;
            names.push(n1);
            names.push(n2);
        }
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summing_a_large_glow_allows_a_faint_one() {
        // A 1300 px glow 0.5 counts bright (a sixth of the pixel noise) still
        // times to well under a millisecond in 60 s; an 8-row strip on the
        // same glow does not.
        let b = Baseline::default();
        let s = spec(&b, 1300.0, Place::OnEdge);
        let whole = sim(model(&b, s.clone(), RegionKind::Whole).unwrap());
        let strip = sim(model(&b, s, RegionKind::Strip(8)).unwrap());
        let t = trial(&b, &whole, 0.5, 60.0, 6, 1).unwrap();
        assert_eq!(t.ok(), 6, "{:?}", t.statuses);
        assert!(t.rms_error() < 0.3e-3, "whole glow error {} ms", t.rms_error() * 1e3);
        assert!(t.coverage(3.0) >= 0.8);
        let u = trial(&b, &strip, 0.5, 60.0, 6, 1).unwrap();
        assert!(u.ok() < 6 || u.rms_error() > 3.0 * t.rms_error(), "strip {} ms with {} results", u.rms_error() * 1e3, u.ok());
    }

    #[test]
    fn rolling_shutter_across_a_tall_glow_is_handled() {
        // Whole-glow sum over ~700 rows with a 30 ms readout, told the
        // signal-weighted row: no bias beyond the stated uncertainty.
        let b = Baseline::default();
        let m = sim(model(&b, spec(&b, 1300.0, Place::OnEdge), RegionKind::Whole).unwrap());
        let t = trial(&b, &m, 20.0, 60.0, 8, 11).unwrap();
        assert_eq!(t.ok(), 8);
        let mean: f64 = t.errors.iter().sum::<f64>() / t.errors.len() as f64;
        assert!(mean.abs() < 0.05e-3, "mean error {} ms", mean * 1e3);
        assert!(t.coverage(3.0) >= 0.85);
    }

    #[test]
    fn faint_glow_costs_little_sky_and_bright_one_costs_more() {
        let b = Baseline::default();
        let flash = FlashPattern { fps: 25.0, exposure: 0.04, pulse: 0.1, first: 0, end: 256 };
        let t = CostTable::new(&b, &flash, &RmsThresholds::default(), 120);
        let m = model(&b, spec(&b, 800.0, Place::OnEdge), RegionKind::Whole).unwrap();
        let faint = sky_cost(&m, 0.5, &t);
        let bright = sky_cost(&m, 100.0, &t);
        assert!(faint.frac_loss_01 < 1e-6 && faint.mag_loss_centre.abs() < 0.05);
        assert!(bright.mag_loss_centre > 0.5 && bright.frac_loss_01 > 0.01);
        assert!(bright.std_with > 5.0 * bright.std_without);
    }
}
