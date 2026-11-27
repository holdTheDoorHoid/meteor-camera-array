//! Light curve for a chosen time window, with lamp flicker removed.
//!
//! Method (head-electronics.md 6.8):
//! 1. Convert raw counts to linear photocurrent with the calibration file
//!    (flicker is added light, so it must be removed in linear units).
//! 2. From the "training" seconds before the window, find the flicker
//!    frequency (100 or 120 Hz, refined to a few thousandths of a hertz, so
//!    the template follows the real mains frequency).
//! 3. Build a template: the average flicker waveform as a function of
//!    flicker phase (64 phase bins), measured as the difference between each
//!    sample and a moving average over a whole number of flicker periods.
//! 4. Walk through the window subtracting the template, and keep updating it
//!    slowly, except while an event is in progress (light well above the
//!    sky), when it is frozen.

use std::path::{Path, PathBuf};

use crate::cal::Calibration;
use crate::timefmt::Utc;

const BINS: usize = 64;
/// Template update weight per sample outside events.
const ALPHA: f64 = 0.02;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mains {
    Auto,
    Hz50,
    Hz60,
}

/// Samples with times in seconds after `t0`.
#[derive(Clone, Debug, Default)]
pub struct Series {
    pub t0: Option<Utc>,
    pub t: Vec<f64>,
    pub raw: Vec<Option<i32>>,
    /// Flags seen on the blocks used: any "missing"/"none" pulse flags.
    pub timing_warnings: Vec<String>,
}

/// Read every `lm` record between `from − train_s` and `to` from the JSON
/// Lines files in `dir` (or a single file).
pub fn load_series(path: &Path, from: Utc, to: Utc, train_s: f64) -> Result<Series, String> {
    let start = from.add(-train_s);
    let mut files: Vec<PathBuf> = Vec::new();
    if path.is_dir() {
        let rd = std::fs::read_dir(path).map_err(|e| format!("cannot read the folder {}: {e}", path.display()))?;
        for e in rd.flatten() {
            let p = e.path();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.starts_with("lm-") && name.ends_with(".jsonl") {
                // lm-YYYY-MM-DDTHH.jsonl: keep hours that overlap the window
                let hour = &name[3..name.len() - 6];
                if let Ok(h) = crate::timefmt::parse_utc(&format!("{hour}:00:00Z")) {
                    if h.sec + 3600 < start.sec - 1 || h.sec > to.sec + 1 {
                        continue;
                    }
                }
                files.push(p);
            }
        }
        files.sort();
        if files.is_empty() {
            return Err(format!("no lm-*.jsonl files for that time in {}", path.display()));
        }
    } else {
        files.push(path.to_path_buf());
    }
    let mut blocks: Vec<(Utc, f64, Vec<Option<i32>>, String)> = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).map_err(|e| format!("cannot read {}: {e}", f.display()))?;
        for (n, line) in text.lines().enumerate() {
            if !line.contains("\"type\":\"lm\"") {
                continue;
            }
            let v: serde_json::Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(_) => {
                    // a half-written last line after a power cut is normal
                    eprintln!("note: skipping unreadable line {} of {}", n + 1, f.display());
                    continue;
                }
            };
            let Some(ts) = v["t"].as_str() else { continue };
            let Ok(t) = crate::timefmt::parse_utc(ts) else { continue };
            let rate = v["rate_meas"].as_f64().or(v["rate"].as_f64()).unwrap_or(2000.0);
            if !(rate > 100.0) {
                continue;
            }
            let Some(raw) = v["raw"].as_array() else { continue };
            let dur = raw.len() as f64 / rate;
            if t.add(dur) < start || t > to {
                continue;
            }
            let raw: Vec<Option<i32>> = raw.iter().map(|x| x.as_i64().map(|x| x as i32)).collect();
            let flag = v["pps"].as_str().unwrap_or("ok").to_string();
            blocks.push((t, rate, raw, flag));
        }
    }
    if blocks.is_empty() {
        return Err(format!("no light meter data between {} and {}", start.iso(), to.iso()));
    }
    blocks.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut s = Series { t0: Some(start), ..Default::default() };
    let mut last_t = f64::NEG_INFINITY;
    for (t, rate, raw, flag) in blocks {
        if flag != "ok" {
            s.timing_warnings.push(format!("block at {} has pulse flag \"{flag}\"", t.iso()));
        }
        let base = t.minus(start);
        for (i, v) in raw.into_iter().enumerate() {
            let ts = base + i as f64 / rate;
            if ts < 0.0 || ts > to.minus(start) || ts <= last_t {
                continue; // outside, or overlapping a block already used
            }
            last_t = ts;
            s.t.push(ts);
            s.raw.push(v);
        }
    }
    Ok(s)
}

/// Result of flicker removal.
#[derive(Clone, Debug)]
pub struct Cleaned {
    /// Flicker fundamental found (Hz), or None if removal was skipped.
    pub flicker_hz: Option<f64>,
    pub amps: Vec<f64>,
    pub clean: Vec<f64>,
    /// Sky level (median of the training part after cleaning).
    pub background: f64,
    pub in_event: Vec<bool>,
    /// RMS of the flicker in the training part before and after removal.
    pub flicker_rms_before: f64,
    pub flicker_rms_after: f64,
}

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        0.5 * (v[n / 2 - 1] + v[n / 2])
    }
}

/// Fill missing values by straight lines between neighbours.
fn fill_gaps(x: &mut [f64]) {
    let n = x.len();
    let mut last: Option<usize> = None;
    let mut i = 0;
    while i < n {
        if x[i].is_finite() {
            last = Some(i);
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && !x[j].is_finite() {
            j += 1;
        }
        for k in i..j {
            x[k] = match (last, j < n) {
                (Some(a), true) => x[a] + (x[j] - x[a]) * (k - a) as f64 / (j - a) as f64,
                (Some(a), false) => x[a],
                (None, true) => x[j],
                (None, false) => 0.0,
            };
        }
        i = j;
    }
}

/// Centred moving average of width `w`.
fn moving_average(x: &[f64], w: usize) -> Vec<f64> {
    let n = x.len();
    let w = w.max(1);
    let mut pre = vec![0.0; n + 1];
    for i in 0..n {
        pre[i + 1] = pre[i] + x[i];
    }
    (0..n)
        .map(|i| {
            let a = i.saturating_sub(w / 2);
            let b = (a + w).min(n);
            let a = b.saturating_sub(w);
            (pre[b] - pre[a]) / (b - a).max(1) as f64
        })
        .collect()
}

fn amplitude_at(t: &[f64], x: &[f64], mean: f64, f: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (ti, xi) in t.iter().zip(x) {
        let ph = 2.0 * std::f64::consts::PI * f * ti;
        re += (xi - mean) * ph.cos();
        im -= (xi - mean) * ph.sin();
    }
    (re * re + im * im).sqrt() / t.len().max(1) as f64
}

/// Window (in samples) spanning a near-whole number of flicker periods.
fn period_window(rate: f64, f: f64) -> usize {
    let mut best = (f64::MAX, 1usize);
    for k in 1..=10 {
        let w = k as f64 * rate / f;
        let err = (w - w.round()).abs();
        if err < best.0 - 1e-9 {
            best = (err, w.round() as usize);
        }
        if err < 0.02 {
            break;
        }
    }
    best.1.max(2)
}

/// Remove lamp flicker. `train_end` is the index of the first sample of the
/// window of interest; samples before it are the training part.
pub fn remove_flicker(t: &[f64], amps_in: &[f64], train_end: usize, mains: Mains) -> Cleaned {
    let n = amps_in.len();
    let mut x = amps_in.to_vec();
    fill_gaps(&mut x);
    let rate = if n > 1 { (n - 1) as f64 / (t[n - 1] - t[0]).max(1e-9) } else { 2000.0 };
    let train_end = train_end.min(n);
    if train_end < (0.5 * rate) as usize {
        let bg = median(&mut x[..train_end.max(1).min(n)].to_vec());
        return Cleaned {
            flicker_hz: None,
            clean: x.clone(),
            amps: x,
            background: bg,
            in_event: vec![false; n],
            flicker_rms_before: f64::NAN,
            flicker_rms_after: f64::NAN,
        };
    }
    let tt = &t[..train_end];
    let xt = &x[..train_end];
    let mean = xt.iter().sum::<f64>() / train_end as f64;
    let f0 = match mains {
        Mains::Hz50 => 100.0,
        Mains::Hz60 => 120.0,
        Mains::Auto => {
            if amplitude_at(tt, xt, mean, 100.0) > amplitude_at(tt, xt, mean, 120.0) {
                100.0
            } else {
                120.0
            }
        }
    };
    // refine within ±0.25 Hz
    let mut best = (0.0, f0);
    let mut f = f0 - 0.25;
    while f <= f0 + 0.25 {
        let a = amplitude_at(tt, xt, mean, f);
        if a > best.0 {
            best = (a, f);
        }
        f += 0.0025;
    }
    let fl = best.1;
    let w = period_window(rate, fl);
    let base = moving_average(&x, w);
    let bin = |ti: f64| {
        let ph = (fl * ti).rem_euclid(1.0);
        ((ph * BINS as f64) as usize).min(BINS - 1)
    };

    // initial template from the training part
    let mut sum = [0.0; BINS];
    let mut cnt = [0usize; BINS];
    for i in 0..train_end {
        let b = bin(t[i]);
        sum[b] += x[i] - base[i];
        cnt[b] += 1;
    }
    let mut tmpl = [0.0; BINS];
    for b in 0..BINS {
        if cnt[b] > 0 {
            tmpl[b] = sum[b] / cnt[b] as f64;
        }
    }

    // events: smoothed light well above the training sky level
    let mut tb: Vec<f64> = base[..train_end].to_vec();
    let m0 = median(&mut tb);
    let mut dev: Vec<f64> = base[..train_end].iter().map(|v| (v - m0).abs()).collect();
    let mad = median(&mut dev) * 1.4826;
    let thr = m0 + (8.0 * mad).max(0.03 * m0.abs());
    let mut in_event = vec![false; n];
    let hold_after = (0.25 * rate) as usize;
    let hold_before = (0.05 * rate) as usize;
    let mut i = 0;
    while i < n {
        if base[i] > thr {
            let a = i.saturating_sub(hold_before);
            let mut j = i;
            while j < n && base[j] > thr {
                j += 1;
            }
            let b = (j + hold_after).min(n);
            for k in a..b {
                in_event[k] = true;
            }
            i = b.max(i + 1);
        } else {
            i += 1;
        }
    }

    let mut clean = vec![0.0; n];
    for i in 0..n {
        let b = bin(t[i]);
        clean[i] = x[i] - tmpl[b];
        if i >= train_end && !in_event[i] {
            tmpl[b] += ALPHA * ((x[i] - base[i]) - tmpl[b]);
        }
    }
    let mut cb: Vec<f64> = clean[..train_end].iter().zip(&in_event).filter(|(_, e)| !**e).map(|(v, _)| *v).collect();
    let background = median(&mut cb);

    // flicker before/after in the quiet training part
    let cbase = moving_average(&clean, w);
    let rms = |v: &[f64], b: &[f64]| {
        let mut s = 0.0;
        let mut k = 0;
        for i in 0..train_end {
            if !in_event[i] {
                s += (v[i] - b[i]).powi(2);
                k += 1;
            }
        }
        (s / k.max(1) as f64).sqrt()
    };
    let before = rms(&x, &base);
    let after = rms(&clean, &cbase);
    Cleaned {
        flicker_hz: Some(fl),
        amps: x,
        clean,
        background,
        in_event,
        flicker_rms_before: before,
        flicker_rms_after: after,
    }
}

/// Peak, time of peak and rise time of the light above the background.
#[derive(Clone, Debug)]
pub struct Summary {
    pub peak_amps: f64,
    pub peak_t: f64,
    /// 10 % to 90 % of the peak, on the last rise before the peak.
    pub rise_s: Option<f64>,
    /// Time spent above 10 % of the peak around the peak.
    pub duration_s: Option<f64>,
    pub t10: Option<f64>,
    pub t90: Option<f64>,
}

fn crossing(t: &[f64], s: &[f64], i: usize, level: f64) -> f64 {
    // s[i] < level <= s[i+1]
    let (a, b) = (s[i], s[i + 1]);
    let f = if (b - a).abs() > 0.0 { (level - a) / (b - a) } else { 0.0 };
    t[i] + f.clamp(0.0, 1.0) * (t[i + 1] - t[i])
}

pub fn summarise(t: &[f64], signal: &[f64], from_idx: usize) -> Option<Summary> {
    let n = signal.len();
    if from_idx >= n {
        return None;
    }
    let s = moving_average(signal, 5);
    let (mut pk, mut pv) = (from_idx, f64::NEG_INFINITY);
    for i in from_idx..n {
        if s[i] > pv {
            pv = s[i];
            pk = i;
        }
    }
    if !(pv > 0.0) {
        return Some(Summary { peak_amps: pv, peak_t: t[pk], rise_s: None, duration_s: None, t10: None, t90: None });
    }
    let (mut t10, mut t90) = (None, None);
    let mut i = pk;
    while i > 0 {
        i -= 1;
        if t90.is_none() && s[i] < 0.9 * pv {
            t90 = Some(crossing(t, &s, i, 0.9 * pv));
        }
        if s[i] < 0.1 * pv {
            t10 = Some(crossing(t, &s, i, 0.1 * pv));
            break;
        }
    }
    let mut end = None;
    for j in pk..n.saturating_sub(1) {
        if s[j + 1] < 0.1 * pv {
            end = Some(t[j + 1]);
            break;
        }
    }
    let rise_s = match (t10, t90) {
        (Some(a), Some(b)) => Some(b - a),
        _ => None,
    };
    let duration_s = match (t10, end) {
        (Some(a), Some(b)) => Some(b - a),
        _ => None,
    };
    Some(Summary { peak_amps: pv, peak_t: t[pk], rise_s, duration_s, t10, t90 })
}

/// Everything the `curve` command produces.
pub struct CurveOutput {
    pub csv: String,
    pub report: String,
    pub summary: Option<Summary>,
    pub cleaned: Cleaned,
}

pub fn make_curve(series: &Series, from: Utc, cal: &Calibration, mains: Mains, have_cal_file: bool) -> Result<CurveOutput, String> {
    let t0 = series.t0.ok_or("no data")?;
    let from_rel = from.minus(t0);
    let amps: Vec<f64> = series.raw.iter().map(|r| r.map_or(f64::NAN, |v| cal.amps(v))).collect();
    let train_end = series.t.iter().position(|&x| x >= from_rel).unwrap_or(series.t.len());
    if train_end >= series.t.len() {
        return Err("no samples inside the chosen window".into());
    }
    let c = remove_flicker(&series.t, &amps, train_end, mains);
    let signal: Vec<f64> = c.clean.iter().map(|v| v - c.background).collect();
    let summary = summarise(&series.t, &signal, train_end);

    let mut csv = String::from("utc,t_s,raw,amps,amps_clean,signal_amps");
    let lux = cal.lux_per_amp.is_some();
    let mag = lux && cal.zero_magnitude_lux.is_some();
    if lux {
        csv.push_str(",signal_lux");
    }
    if mag {
        csv.push_str(",signal_magnitude");
    }
    csv.push('\n');
    for i in train_end..series.t.len() {
        let ut = t0.add(series.t[i]);
        let raw = series.raw[i].map_or(String::new(), |v| v.to_string());
        csv.push_str(&format!(
            "{},{:.6},{},{:.6e},{:.6e},{:.6e}",
            ut.iso(),
            series.t[i] - from_rel,
            raw,
            c.amps[i],
            c.clean[i],
            signal[i]
        ));
        if lux {
            csv.push_str(&format!(",{:.6e}", cal.lux(signal[i]).unwrap_or(f64::NAN)));
        }
        if mag {
            match cal.magnitude(signal[i]) {
                Some(m) => csv.push_str(&format!(",{m:.3}")),
                None => csv.push(','),
            }
        }
        csv.push('\n');
    }

    let mut r = String::new();
    r.push_str("# Light curve summary\n\n");
    r.push_str(&format!("Window: {} to {}\n\n", from.iso(), t0.add(*series.t.last().unwrap_or(&0.0)).iso()));
    if !have_cal_file {
        r.push_str("**No calibration file was given.** The built-in example calibration (which matches the simulator, not a real unit) was used, so the amperes below are only indicative.\n\n");
    }
    match c.flicker_hz {
        Some(f) => r.push_str(&format!(
            "Lamp flicker: found at {f:.3} Hz ({}). In the quiet seconds before the window its strength fell from {:.3e} A to {:.3e} A RMS after removal ({:.0}% removed).\n\n",
            if f < 110.0 { "50 Hz mains" } else { "60 Hz mains" },
            c.flicker_rms_before,
            c.flicker_rms_after,
            100.0 * (1.0 - c.flicker_rms_after / c.flicker_rms_before.max(1e-300))
        )),
        None => r.push_str("Lamp flicker: NOT removed, because there was less than half a second of data before the window to learn it from. Start the window later or use --train-seconds.\n\n"),
    }
    r.push_str(&format!("Sky background (before the window): {:.4e} A\n\n", c.background));
    if let Some(s) = &summary {
        let tp = t0.add(s.peak_t);
        r.push_str(&format!("- Peak: {:.4e} A above the sky", s.peak_amps));
        if let Some(l) = cal.lux(s.peak_amps) {
            r.push_str(&format!(", {l:.4e} lux"));
        }
        if let Some(m) = cal.magnitude(s.peak_amps) {
            r.push_str(&format!(", magnitude {m:.2}"));
        }
        r.push('\n');
        r.push_str(&format!("- Time of peak: {}\n", tp.iso()));
        match s.rise_s {
            Some(x) => r.push_str(&format!("- Rise time (10% to 90% of the peak, last rise before it): {:.1} ms\n", x * 1000.0)),
            None => r.push_str("- Rise time: not found (the light was already above 10% of the peak at the window start)\n"),
        }
        if let Some(d) = s.duration_s {
            r.push_str(&format!("- Time above 10% of the peak: {:.3} s\n", d));
        }
        let ev = c.in_event.iter().skip(train_end).filter(|e| **e).count();
        r.push_str(&format!(
            "- Samples treated as \"event in progress\" (flicker template frozen): {ev} of {}\n",
            series.t.len() - train_end
        ));
    }
    let lost = series.raw.iter().skip(train_end).filter(|v| v.is_none()).count();
    if lost > 0 {
        r.push_str(&format!("\n{lost} samples were missing in the window and were filled by straight lines.\n"));
    }
    if !series.timing_warnings.is_empty() {
        r.push_str(&format!(
            "\nTiming warning: {} one-second blocks in this window were not timed by measured GPS pulses (first: {}).\n",
            series.timing_warnings.len(),
            series.timing_warnings[0]
        ));
    }
    r.push_str("\nNote: the light meter's amplifier responds more slowly at low light; a slow tail after a flare may be the amplifier, not the meteor (head-electronics.md 6.3).\n");
    Ok(CurveOutput { csv, report: r, summary, cleaned: c })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_for_whole_periods() {
        assert_eq!(period_window(2000.0, 120.0), 50);
        assert_eq!(period_window(2000.0, 100.0), 20);
    }

    #[test]
    fn gaps_filled() {
        let mut x = [f64::NAN, 1.0, f64::NAN, f64::NAN, 4.0, f64::NAN];
        fill_gaps(&mut x);
        assert_eq!(x, [1.0, 1.0, 2.0, 3.0, 4.0, 4.0]);
    }
}
