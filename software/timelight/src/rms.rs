//! The files GMN's station software (RMS) writes, as read from its source
//! (CroatianMeteorNetwork/RMS, branch `prerelease`, commit
//! b680dd842370634647d46870444caab6ca57d5b9; see README "RMS file formats").
//!
//! - **FT files** (`RMS/Formats/FTfile.py`): binary, native byte order (little
//!   endian on every machine RMS runs on): a 32-bit unsigned count, then per
//!   frame a 32-bit unsigned frame counter and a 64-bit float Unix time, packed
//!   with no padding (12 bytes per frame). One file per block of up to 256
//!   frames, named `FT_<station>_YYYYMMDD_HHMMSS.bin` after the time of its
//!   first frame, under `<data_dir>/TimeFiles/YYYY/YYYYMMDD-DDD/YYYYMMDD-DDD_HH/`.
//! - **Raw video segments** (`RMS/BufferedCapture.py`, `moveSegment`): the
//!   camera's H.264 copied into Matroska by GStreamer's `splitmuxsink` with
//!   `matroskamux`, named `<station>_YYYYMMDD_HHMMSS_ffffff_video.mkv` after
//!   the time of its first frame, under
//!   `<data_dir>/VideoFiles/YYYY/YYYYMMDD-DDD/YYYYMMDD-DDD_HH/`.
//! - **Matching** (`RMS/Formats/FrameTimes.py`, `snapCaptureTimes`): a video
//!   frame's time is the time in the file name plus its presentation time
//!   from the first frame; it takes the FT time within half a frame period
//!   (the median FT spacing) of that, and frames without one were not
//!   processed by RMS.

use crate::timefmt::format_time;
use std::path::{Path, PathBuf};

/// One FT entry: RMS's frame counter and the Unix time it gave the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FtEntry {
    pub frame: u32,
    pub t: f64,
}

/// Parse the bytes of an FT file.
pub fn parse_ft(data: &[u8]) -> Result<Vec<FtEntry>, String> {
    if data.len() < 4 {
        return Err("the FT file is shorter than its 4-byte frame count".into());
    }
    let n = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
    let need = 4usize.checked_add(n.checked_mul(12).ok_or("the FT file's frame count is impossible")?).ok_or("the FT file's frame count is impossible")?;
    if data.len() < need {
        return Err(format!(
            "the FT file says it holds {n} frames but is only {} bytes long (needs {need}); it is damaged or cut short",
            data.len()
        ));
    }
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let p = 4 + 12 * k;
        let frame = u32::from_le_bytes(data[p..p + 4].try_into().unwrap_or([0; 4]));
        let t = f64::from_le_bytes(data[p + 4..p + 12].try_into().unwrap_or([0; 8]));
        if !t.is_finite() {
            return Err(format!("entry {} of the FT file has a time that is not a number", k + 1));
        }
        out.push(FtEntry { frame, t });
    }
    Ok(out)
}

/// The bytes of an FT file (as `FTfile.write` makes them).
pub fn ft_bytes(entries: &[FtEntry]) -> Vec<u8> {
    let mut v = Vec::with_capacity(4 + 12 * entries.len());
    v.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for e in entries {
        v.extend_from_slice(&e.frame.to_le_bytes());
        v.extend_from_slice(&e.t.to_le_bytes());
    }
    v
}

fn civil(t: f64) -> (i64, i64, i64, i64, i64, i64, i64, i64) {
    // (year, month, day, hour, min, sec, microseconds, day of year)
    let us_total = (t * 1e6).floor() as i64;
    let secs = us_total.div_euclid(1_000_000);
    let us = us_total.rem_euclid(1_000_000);
    let iso = format_time(secs as f64);
    let num = |a: usize, b: usize| iso[a..b].parse::<i64>().unwrap_or(0);
    let (y, mo, d) = (num(0, 4), num(5, 7), num(8, 10));
    let jan1 = crate::timefmt::parse_time(&format!("{y:04}-01-01T00:00:00Z")).unwrap_or(0.0);
    let doy = ((secs as f64 - jan1) / 86400.0).floor() as i64 + 1;
    (y, mo, d, num(11, 13), num(14, 16), num(17, 19), us, doy)
}

/// `YYYY/YYYYMMDD-DDD/YYYYMMDD-DDD_HH`, the hour folder RMS files a time under.
pub fn hour_folder(t: f64) -> PathBuf {
    let (y, mo, d, h, _, _, _, doy) = civil(t);
    PathBuf::from(format!("{y:04}")).join(format!("{y:04}{mo:02}{d:02}-{doy:03}")).join(format!("{y:04}{mo:02}{d:02}-{doy:03}_{h:02}"))
}

/// `FT_<station>_YYYYMMDD_HHMMSS.bin` (whole seconds, truncated, as strftime does).
pub fn ft_file_name(station: &str, t: f64) -> String {
    let (y, mo, d, h, mi, s, _, _) = civil(t);
    format!("FT_{station}_{y:04}{mo:02}{d:02}_{h:02}{mi:02}{s:02}.bin")
}

/// `<station>_YYYYMMDD_HHMMSS_ffffff_video.mkv` (microseconds, truncated).
pub fn video_file_name(station: &str, t: f64) -> String {
    let (y, mo, d, h, mi, s, us, _) = civil(t);
    format!("{station}_{y:04}{mo:02}{d:02}_{h:02}{mi:02}{s:02}_{us:06}_video.mkv")
}

fn parse_stamp(date: &str, time: &str, micro: Option<&str>) -> Option<f64> {
    if date.len() != 8 || time.len() != 6 || !date.bytes().chain(time.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let iso = format!("{}-{}-{}T{}:{}:{}Z", &date[0..4], &date[4..6], &date[6..8], &time[0..2], &time[2..4], &time[4..6]);
    let base = crate::timefmt::parse_time(&iso).ok()?;
    match micro {
        None => Some(base),
        Some(m) if m.len() == 6 && m.bytes().all(|b| b.is_ascii_digit()) => Some(base + m.parse::<f64>().ok()? * 1e-6),
        _ => None,
    }
}

/// Time (Unix seconds) in an FT file name, `None` if it is not one.
pub fn ft_name_time(name: &str) -> Option<f64> {
    let stem = name.strip_prefix("FT_")?.strip_suffix(".bin")?;
    let parts: Vec<&str> = stem.rsplitn(3, '_').collect();
    if parts.len() != 3 || parts[2].is_empty() {
        return None;
    }
    parse_stamp(parts[1], parts[0], None)
}

/// Station and time (Unix seconds) in a raw video segment name, `None` if it is not one.
pub fn video_name_time(name: &str) -> Option<(String, f64)> {
    let dot = name.rfind('.')?;
    let ext = &name[dot + 1..];
    if ext.is_empty() || !ext.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    let stem = name[..dot].strip_suffix("_video")?;
    let parts: Vec<&str> = stem.rsplitn(4, '_').collect();
    if parts.len() != 4 || parts[3].is_empty() {
        return None;
    }
    Some((parts[3].to_string(), parse_stamp(parts[2], parts[1], Some(parts[0]))?))
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) -> Result<(), String> {
    if depth > 8 {
        return Ok(());
    }
    let rd = std::fs::read_dir(dir).map_err(|e| format!("cannot read the folder {}: {e}", dir.display()))?;
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out, depth + 1)?;
        } else {
            out.push(p);
        }
    }
    Ok(())
}

/// The FT files and raw video segments found under the given folders
/// (searched recursively), each sorted by the time in its name.
#[derive(Debug, Default)]
pub struct Found {
    pub ft: Vec<(f64, PathBuf)>,
    pub video: Vec<(f64, String, PathBuf)>,
}

pub fn find_files(dirs: &[PathBuf]) -> Result<Found, String> {
    let mut all = Vec::new();
    for d in dirs {
        if !d.is_dir() {
            return Err(format!("{} is not a folder", d.display()));
        }
        walk(d, &mut all, 0)?;
    }
    all.sort();
    all.dedup();
    let mut f = Found::default();
    for p in all {
        let name = match p.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        if let Some(t) = ft_name_time(&name) {
            f.ft.push((t, p));
        } else if let Some((st, t)) = video_name_time(&name) {
            f.video.push((t, st, p));
        }
    }
    f.ft.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
    f.video.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal).then(a.2.cmp(&b.2)));
    Ok(f)
}

/// Read FT files in order (by the time in their names, then within each file
/// as written). Entries with time 0 or below are dropped, as RMS does; an
/// entry repeated exactly (the same file given twice) is kept once.
pub fn read_ft_files(files: &[(f64, PathBuf)]) -> Result<(Vec<FtEntry>, Vec<String>), String> {
    let mut out: Vec<FtEntry> = Vec::new();
    let mut notes = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (_, p) in files {
        let data = std::fs::read(p).map_err(|e| format!("cannot read {}: {e}", p.display()))?;
        let entries = match parse_ft(&data) {
            Ok(v) => v,
            Err(e) => {
                notes.push(format!("{} was skipped: {e}", p.display()));
                continue;
            }
        };
        for e in entries {
            if e.t > 0.0 && seen.insert((e.frame, e.t.to_bits())) {
                out.push(e);
            }
        }
    }
    Ok((out, notes))
}

/// A stretch of FT entries with one RMS time origin.
#[derive(Debug, Clone)]
pub struct Session {
    pub entries: Vec<FtEntry>,
    /// Why this session starts where it does.
    pub began: String,
}

impl Session {
    pub fn start(&self) -> f64 {
        self.entries.first().map_or(f64::NAN, |e| e.t)
    }
    pub fn end(&self) -> f64 {
        self.entries.last().map_or(f64::NAN, |e| e.t)
    }
}

/// Split FT entries into sessions. RMS re-reads its time origin from the
/// computer clock every time it (re)connects to the camera, so the offset can
/// change there. A new session starts where:
/// - the frame counter does not go up by exactly one (RMS was restarted, or
///   an FT file is missing);
/// - the time goes backwards or does not advance;
/// - the time jumps forward by more than `max_gap` seconds (a reconnection:
///   RMS keeps counting frames across one, but the time jumps).
pub fn split_sessions(entries: &[FtEntry], max_gap: f64) -> Vec<Session> {
    let mut out: Vec<Session> = Vec::new();
    let mut cur: Vec<FtEntry> = Vec::new();
    let mut began = "start of the files".to_string();
    for (i, &e) in entries.iter().enumerate() {
        if i > 0 {
            let p = entries[i - 1];
            let dt = e.t - p.t;
            let why = if e.frame != p.frame.wrapping_add(1) {
                Some(format!("RMS's frame counter went from {} to {} at {} (RMS restarted, or an FT file is missing)", p.frame, e.frame, format_time(e.t)))
            } else if dt <= 0.0 {
                Some(format!("the frame time went back by {:.3} s at {}", -dt, format_time(e.t)))
            } else if dt > max_gap {
                Some(format!("a {:.2} s gap in the frames at {} (RMS reconnected to the camera, or capture paused)", dt, format_time(p.t)))
            } else {
                None
            };
            if let Some(w) = why {
                out.push(Session { entries: std::mem::take(&mut cur), began: std::mem::replace(&mut began, w) });
            }
        }
        cur.push(e);
    }
    if !cur.is_empty() {
        out.push(Session { entries: cur, began });
    }
    out
}

/// Median spacing of consecutive times, as RMS's `framePeriod` (all
/// consecutive differences, including gaps).
pub fn frame_period(times: &[f64]) -> f64 {
    let mut d: Vec<f64> = times.windows(2).map(|w| w[1] - w[0]).collect();
    if d.is_empty() {
        return f64::NAN;
    }
    d.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = d.len();
    if n % 2 == 1 {
        d[n / 2]
    } else {
        0.5 * (d[n / 2 - 1] + d[n / 2])
    }
}

/// How the frames of one video segment were matched to FT times.
#[derive(Debug, Clone)]
pub struct Match {
    /// For each video frame (display order): the index into the FT times it
    /// took, or `None` if no FT time was within half a frame.
    pub ft_index: Vec<Option<usize>>,
    /// The common difference between the FT times and the segment's own
    /// times (name time plus presentation time), seconds. RMS's method
    /// assumes it is small; it is measured here and taken out before snapping.
    pub name_error: f64,
    /// Spread (rms) of the differences after taking out `name_error`.
    pub scatter: f64,
}

/// Match a segment's frames to FT times, as RMS's `snapCaptureTimes` does:
/// frame time = name time + (presentation time - first presentation time),
/// snapped to the nearest FT time if it is within half the FT frame period.
///
/// One addition: the segment's name time comes from GStreamer's raw arrival
/// time of its first frame, while FT times are smoothed; if the two differ by
/// a sizeable part of a frame, per-frame snapping can pick the neighbouring FT
/// entry for some frames. The common difference is therefore measured first
/// (circular mean of each frame's distance to its nearest FT time) and taken
/// out before snapping. When it is small this is identical to RMS's method.
pub fn match_segment(name_time: f64, pts: &[f64], ft: &[f64], period: f64) -> Match {
    let n = pts.len();
    let mut out = Match { ft_index: vec![None; n], name_error: 0.0, scatter: f64::NAN };
    if n == 0 || ft.len() < 2 || !(period > 0.0) {
        return out;
    }
    let p0 = pts[0];
    let nearest = |t: f64| -> usize {
        let i = ft.partition_point(|&x| x < t);
        if i == 0 {
            0
        } else if i >= ft.len() {
            ft.len() - 1
        } else if (t - ft[i - 1]).abs() <= (ft[i] - t).abs() {
            i - 1
        } else {
            i
        }
    };
    let own: Vec<f64> = pts.iter().map(|p| name_time + (p - p0)).collect();
    // Common difference, from the frames that have an FT time within a period.
    let (mut sx, mut sy, mut cnt) = (0.0, 0.0, 0);
    for &t in &own {
        let j = nearest(t);
        let d = ft[j] - t;
        if d.abs() <= period {
            let a = 2.0 * std::f64::consts::PI * d / period;
            sx += a.cos();
            sy += a.sin();
            cnt += 1;
        }
    }
    if cnt > 0 {
        out.name_error = sy.atan2(sx) * period / (2.0 * std::f64::consts::PI);
    }
    let mut ss = 0.0;
    let mut m = 0;
    for (k, &t) in own.iter().enumerate() {
        let tt = t + out.name_error;
        let j = nearest(tt);
        let d = ft[j] - tt;
        if d.abs() <= period / 2.0 {
            out.ft_index[k] = Some(j);
            ss += d * d;
            m += 1;
        }
    }
    if m > 0 {
        out.scatter = (ss / m as f64).sqrt();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ft_roundtrip_and_damage() {
        let e = vec![FtEntry { frame: 7, t: 1_800_000_000.04 }, FtEntry { frame: 8, t: 1_800_000_000.08 }];
        let b = ft_bytes(&e);
        assert_eq!(b.len(), 4 + 24);
        assert_eq!(parse_ft(&b).unwrap(), e);
        assert!(parse_ft(&b[..20]).unwrap_err().contains("cut short"));
        assert!(parse_ft(&[1, 0]).is_err());
        let mut nan = b.clone();
        nan[8..16].copy_from_slice(&f64::NAN.to_le_bytes());
        assert!(parse_ft(&nan).unwrap_err().contains("not a number"));
        // Extra bytes after the stated count are ignored, as RMS does.
        let mut extra = b.clone();
        extra.extend_from_slice(&[1, 2, 3]);
        assert_eq!(parse_ft(&extra).unwrap().len(), 2);
    }

    #[test]
    fn names() {
        let t = crate::timefmt::parse_time("2026-11-26T03:14:15.926417Z").unwrap();
        assert_eq!(ft_file_name("US0001", t), "FT_US0001_20261126_031415.bin");
        assert_eq!(video_file_name("US0001", t), "US0001_20261126_031415_926417_video.mkv");
        assert_eq!(hour_folder(t), PathBuf::from("2026/20261126-330/20261126-330_03"));
        assert_eq!(ft_name_time("FT_US0001_20261126_031415.bin"), Some(t.floor()));
        let (st, vt) = video_name_time("US0001_20261126_031415_926417_video.mkv").unwrap();
        assert_eq!(st, "US0001");
        assert!((vt - t).abs() < 2e-6);
        // Station codes with underscores, and the example name from RMS's FrameTimes.py.
        assert!(video_name_time("CAWEA3_20260406_061051_773554_video.mkv").is_some());
        assert_eq!(video_name_time("MY_ST_20260406_061051_773554_video.mkv").unwrap().0, "MY_ST");
        assert!(ft_name_time("FT_20261126_031415.bin").is_none());
        assert!(ft_name_time("FF_US0001_20261126_031415_926_0001.fits").is_none());
        assert!(video_name_time("US0001_20261126_031415_video.mkv").is_none());
        assert!(video_name_time("US0001_20261326_031415_000000_video.mkv").is_none());
    }

    #[test]
    fn sessions_split_at_gaps_restarts_and_backsteps() {
        let mut e = Vec::new();
        let mut fr = 0u32;
        let mut t = 1000.0;
        for _ in 0..100 {
            e.push(FtEntry { frame: fr, t });
            fr += 1;
            t += 0.04;
        }
        // Network drop of 3 frames: same session.
        t += 0.08;
        for _ in 0..50 {
            e.push(FtEntry { frame: fr, t });
            fr += 1;
            t += 0.04;
        }
        // Reconnection: 3 s gap, counter continues.
        t += 3.0;
        for _ in 0..50 {
            e.push(FtEntry { frame: fr, t });
            fr += 1;
            t += 0.04;
        }
        // Small step back in time (new origin earlier), counter continues.
        t -= 0.5;
        for _ in 0..20 {
            e.push(FtEntry { frame: fr, t });
            fr += 1;
            t += 0.04;
        }
        // RMS restarted: counter back to 0.
        for k in 0..30 {
            e.push(FtEntry { frame: k, t });
            t += 0.04;
        }
        let s = split_sessions(&e, 1.0);
        let lens: Vec<usize> = s.iter().map(|x| x.entries.len()).collect();
        assert_eq!(lens, vec![150, 50, 20, 30]);
        assert!(s[1].began.contains("gap"));
        assert!(s[2].began.contains("back"));
        assert!(s[3].began.contains("counter"));
    }

    #[test]
    fn matching_snaps_and_measures_name_error() {
        let ft: Vec<f64> = (0..200).map(|k| 100.0 + k as f64 * 0.04).collect();
        // Video frames 10..60 with presentation times in whole milliseconds,
        // name time 15 ms early (more than RMS's method can absorb safely at
        // half a frame = 20 ms with jitter), one frame missing from FT.
        let pts: Vec<f64> = (10..60).map(|k| ((k - 10) as f64 * 0.04 * 1000.0).round() / 1000.0 + 5.0).collect();
        let name_t = ft[10] - 0.015;
        let mut ft2 = ft.clone();
        ft2.remove(30);
        let m = match_segment(name_t, &pts, &ft2, 0.04);
        assert!((m.name_error - 0.015).abs() < 1e-3, "{}", m.name_error);
        assert_eq!(m.ft_index[0], Some(10));
        assert_eq!(m.ft_index[19], Some(29));
        assert_eq!(m.ft_index[20], None); // FT entry 30 was removed
        assert_eq!(m.ft_index[21], Some(30)); // index shifted by the removal
        assert!(m.scatter < 1e-3);
    }
}
