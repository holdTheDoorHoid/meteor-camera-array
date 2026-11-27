//! `stationkit stamps`: RMS's time for every frame of one raw video file, as the
//! `stamps.csv` that `timelight extract --timestamps` reads.
//!
//! Method, as RMS's own `RMS/Formats/FrameTimes.py` (prerelease b680dd84) does it:
//! a raw video frame's time is the time in the video's file name plus the
//! frame's presentation time in the video, snapped to the FT entry within half a
//! frame. FT files: a 32-bit count, then per frame a 32-bit counter and a 64-bit
//! Unix time (`RMS/Formats/FTfile.py`, little-endian on BASE).

use std::path::{Path, PathBuf};

/// Days from 1970-01-01 to a civil date (proleptic Gregorian).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn digits(s: &str) -> Option<i64> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn ymd_hms(date: &str, time: &str) -> Option<f64> {
    if date.len() != 8 || time.len() != 6 {
        return None;
    }
    let (y, mo, d) = (digits(&date[0..4])?, digits(&date[4..6])?, digits(&date[6..8])?);
    let (h, mi, s) = (digits(&time[0..2])?, digits(&time[2..4])?, digits(&time[4..6])?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    Some((days_from_civil(y, mo, d) * 86400 + h * 3600 + mi * 60 + s) as f64)
}

/// Unix time from an RMS raw video name `<station>_YYYYMMDD_HHMMSS_ffffff_video.mkv`.
pub fn video_name_time(name: &str) -> Option<f64> {
    let stem = name.strip_suffix("_video.mkv")?;
    let parts: Vec<&str> = stem.rsplitn(4, '_').collect();
    if parts.len() != 4 || parts[0].len() != 6 {
        return None;
    }
    let micro = digits(parts[0])? as f64 / 1e6;
    Some(ymd_hms(parts[2], parts[1])? + micro)
}

/// Unix time from an FT file name `FT_<station>_YYYYMMDD_HHMMSS.bin`.
pub fn ft_name_time(name: &str) -> Option<f64> {
    let stem = name.strip_prefix("FT_")?.strip_suffix(".bin")?;
    let parts: Vec<&str> = stem.rsplitn(3, '_').collect();
    if parts.len() != 3 {
        return None;
    }
    ymd_hms(parts[1], parts[0])
}

/// Parse an FT file's bytes into (frame counter, Unix time) pairs.
pub fn parse_ft(b: &[u8], source: &str) -> Result<Vec<(u32, f64)>, String> {
    if b.len() < 4 {
        return Err(format!("{source}: too short to be an FT file"));
    }
    let n = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
    if b.len() != 4 + n * 12 {
        return Err(format!(
            "{source}: says it holds {n} frames, which needs {} bytes, but it has {} bytes; not an FT file from this RMS version",
            4 + n * 12,
            b.len()
        ));
    }
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let o = 4 + k * 12;
        let c = u32::from_le_bytes(b[o..o + 4].try_into().unwrap_or([0; 4]));
        let t = f64::from_le_bytes(b[o + 4..o + 12].try_into().unwrap_or([0; 8]));
        out.push((c, t));
    }
    Ok(out)
}

fn collect_ft(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) -> Result<(), String> {
    if depth > 6 {
        return Ok(());
    }
    let rd = std::fs::read_dir(dir).map_err(|e| format!("cannot read folder {}: {e}", dir.display()))?;
    for entry in rd.flatten() {
        let p = entry.path();
        let ft = match entry.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        if ft.is_dir() {
            collect_ft(&p, out, depth + 1)?;
        } else if ft.is_file() {
            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                if name.starts_with("FT_") && name.ends_with(".bin") {
                    out.push(p);
                }
            }
        }
    }
    Ok(())
}

#[derive(Debug)]
pub struct StampResult {
    pub csv: String,
    pub frames: usize,
    pub snapped: usize,
    pub not_snapped: usize,
}

/// Snap video frame times to FT entries. `pts` are the frames' presentation
/// times in seconds (ffprobe), in decoding order; `ft` the FT entries.
pub fn snap(video_start: f64, pts: &[f64], ft: &[(u32, f64)], fps: f64) -> StampResult {
    let mut times: Vec<f64> = ft.iter().map(|e| e.1).collect();
    times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let half = 0.5 / fps;
    let p0 = pts.first().copied().unwrap_or(0.0);
    let mut csv = String::from("t,snapped\n");
    let (mut snapped, mut not) = (0, 0);
    for &p in pts {
        let tv = video_start + (p - p0);
        let i = times.partition_point(|&x| x < tv);
        let mut best: Option<f64> = None;
        for j in [i.wrapping_sub(1), i] {
            if let Some(&c) = times.get(j) {
                if (c - tv).abs() <= half && best.map_or(true, |b: f64| (c - tv).abs() < (b - tv).abs()) {
                    best = Some(c);
                }
            }
        }
        match best {
            Some(c) => {
                snapped += 1;
                csv += &format!("{c:.6},1\n");
            }
            None => {
                not += 1;
                csv += &format!("{tv:.6},0\n");
            }
        }
    }
    StampResult { csv, frames: pts.len(), snapped, not_snapped: not }
}

pub fn parse_pts(text: &str, source: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let l = line.trim().trim_end_matches(',');
        if l.is_empty() || l == "N/A" {
            continue;
        }
        let v: f64 = l.parse().map_err(|_| {
            format!("{source}, line {}: {l:?} is not a time in seconds. Make the file with:\n  ffprobe -v error -select_streams v:0 -show_entries frame=pts_time -of csv=p=0 VIDEO.mkv > pts.txt", i + 1)
        })?;
        out.push(v);
    }
    if out.is_empty() {
        return Err(format!("{source} holds no frame times"));
    }
    Ok(out)
}

pub fn run(video: &str, pts_file: &Path, times_dir: &Path, fps: f64) -> Result<StampResult, String> {
    let name = Path::new(video).file_name().and_then(|n| n.to_str()).unwrap_or(video);
    let start = video_name_time(name).ok_or_else(|| {
        format!("{name:?} is not an RMS raw video name (STATION_YYYYMMDD_HHMMSS_ffffff_video.mkv)")
    })?;
    if !(fps > 0.0) {
        return Err("--fps must be positive".into());
    }
    let pts_text = std::fs::read_to_string(pts_file).map_err(|e| format!("cannot read {}: {e}", pts_file.display()))?;
    let pts = parse_pts(&pts_text, &pts_file.display().to_string())?;
    let span = pts.last().copied().unwrap_or(0.0) - pts[0];
    let mut files = Vec::new();
    collect_ft(times_dir, &mut files, 0)?;
    let mut entries = Vec::new();
    for f in files {
        let n = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // An FT file covers 256 frames from the time in its name.
        let Some(t0) = ft_name_time(n) else { continue };
        if t0 > start + span + 5.0 || t0 + 256.0 / fps + 5.0 < start {
            continue;
        }
        let b = std::fs::read(&f).map_err(|e| format!("cannot read {}: {e}", f.display()))?;
        entries.extend(parse_ft(&b, &f.display().to_string())?);
    }
    if entries.is_empty() {
        return Err(format!(
            "no FT files in {} cover the time of {name}. Is it the right station's TimeFiles folder, and is save_frame_times on?",
            times_dir.display()
        ));
    }
    Ok(snap(start, &pts, &entries, fps))
}
