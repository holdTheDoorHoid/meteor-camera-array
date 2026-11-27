//! The `rms` command: measure an RMS station's timing offset per capture
//! session, from its raw video segments and FT files.

use crate::estimate::{estimate, Estimate, Observation, Settings, Status};
use crate::extract::Rect;
use crate::report;
use crate::rms::{find_files, frame_period, match_segment, read_ft_files, split_sessions};
use crate::timefmt::format_time;
use crate::video::{demux_mkv, measure, DecoderChoice, LumaRange};
use std::path::PathBuf;

/// What the user tells the `rms` command.
#[derive(Clone, Debug)]
pub struct StationArgs {
    pub folders: Vec<PathBuf>,
    pub station: Option<String>,
    pub from: Option<f64>,
    pub to: Option<f64>,
    /// The timing light near the top edge, and a background patch near it.
    pub light: Rect,
    pub background: Option<Rect>,
    /// Optional second light near the bottom edge, and its background.
    pub light2: Option<Rect>,
    pub background2: Option<Rect>,
    /// Estimator settings. `readout`, `patch_row`, `rows` and
    /// `reference_row` are filled in here from the video and the rectangles.
    pub settings: Settings,
    /// Readout time given by the user (seconds), if any.
    pub readout: Option<f64>,
    /// A gap longer than this (seconds) in RMS's frame times starts a new session.
    pub max_gap: f64,
    pub decoder: DecoderChoice,
    pub range: LumaRange,
    pub camera: String,
    /// RMS's current `camera_latency` setting, seconds, if known.
    pub current_latency: Option<f64>,
    /// Write each session's brightness series here as CSV.
    pub series_dir: Option<PathBuf>,
}

/// The outcome for one session.
#[derive(Clone, Debug)]
pub struct SessionResult {
    pub number: usize,
    pub start: f64,
    pub end: f64,
    pub began: String,
    pub ft_frames: usize,
    pub video_files: usize,
    pub matched: usize,
    pub est: Estimate,
    pub est2: Option<Estimate>,
    pub readout_source: String,
    pub readout_measured: Option<(f64, f64)>,
    pub notes: Vec<String>,
    pub record: String,
}

/// The outcome for the whole run.
#[derive(Clone, Debug)]
pub struct StationReport {
    pub station: String,
    pub sessions: Vec<SessionResult>,
    pub stream: Option<String>,
    pub untested: Vec<String>,
    pub range_used: Option<LumaRange>,
    pub frames_decoded: usize,
    pub decode_seconds: f64,
    pub video_files: usize,
    pub notes: Vec<String>,
}

/// Per session: matched frames, as (FT time, rectangle means).
type Matched = Vec<(f64, Vec<f64>)>;

pub fn run_station(a: &StationArgs, progress: &mut dyn FnMut(&str)) -> Result<StationReport, String> {
    if a.folders.is_empty() {
        return Err("give the station's folder (its data folder, or the folders holding TimeFiles and VideoFiles)".into());
    }
    if !(a.max_gap > 0.0) {
        return Err("--max-gap-s must be more than 0".into());
    }
    let found = find_files(&a.folders)?;
    let mut notes = Vec::new();
    // Station code.
    let mut stations: Vec<String> = found.video.iter().map(|v| v.1.clone()).collect();
    for (_, p) in &found.ft {
        if let Some(n) = p.file_name().and_then(|n| n.to_str()) {
            if let Some(st) = n.strip_prefix("FT_").and_then(|r| r.get(..r.len().saturating_sub(20))) {
                stations.push(st.to_string());
            }
        }
    }
    stations.sort();
    stations.dedup();
    let station = match &a.station {
        Some(s) => s.clone(),
        None if stations.len() == 1 => stations[0].clone(),
        None if stations.is_empty() => {
            return Err(format!(
                "no RMS FT files (FT_<station>_YYYYMMDD_HHMMSS.bin) or raw video segments (<station>_YYYYMMDD_HHMMSS_ffffff_video.mkv) were found under {}",
                a.folders.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
            ))
        }
        None => return Err(format!("files from several stations were found ({}); choose one with --station", stations.join(", "))),
    };
    let in_window = |t: f64| a.from.map_or(true, |f| t >= f - 60.0) && a.to.map_or(true, |e| t <= e + 60.0);
    let ft_files: Vec<(f64, PathBuf)> = found
        .ft
        .iter()
        .filter(|(t, p)| in_window(*t) && p.file_name().and_then(|n| n.to_str()).map_or(false, |n| n.starts_with(&format!("FT_{station}_"))))
        .cloned()
        .collect();
    let videos: Vec<(f64, PathBuf)> = found.video.iter().filter(|v| v.1 == station && in_window(v.0)).map(|v| (v.0, v.2.clone())).collect();
    if ft_files.is_empty() {
        return Err(format!(
            "no FT files for station {station} were found{}; RMS writes them when save_frame_times is true (the default)",
            if a.from.is_some() || a.to.is_some() { " in the chosen time window" } else { "" }
        ));
    }
    if videos.is_empty() {
        return Err(format!(
            "no raw video segments for station {station} were found{}; RMS writes them when raw_video_save is true",
            if a.from.is_some() || a.to.is_some() { " in the chosen time window" } else { "" }
        ));
    }
    let (mut entries, ft_notes) = read_ft_files(&ft_files)?;
    notes.extend(ft_notes);
    entries.retain(|e| a.from.map_or(true, |f| e.t >= f) && a.to.map_or(true, |t| e.t <= t));
    if entries.len() < 2 {
        return Err("the FT files hold fewer than two frame times (in the chosen window)".into());
    }
    let sessions = split_sessions(&entries, a.max_gap);
    progress(&format!(
        "Station {station}: {} FT files, {} frame times, {} session(s); {} video segment(s).",
        ft_files.len(),
        entries.len(),
        sessions.len(),
        videos.len()
    ));

    // All FT times, sorted, with their session, for matching.
    let mut all: Vec<(f64, usize)> = sessions.iter().enumerate().flat_map(|(k, s)| s.entries.iter().map(move |e| (e.t, k))).collect();
    all.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
    let times: Vec<f64> = all.iter().map(|x| x.0).collect();
    let period = frame_period(&times);
    if !(period > 0.0) {
        return Err("the FT files' frame times do not advance".into());
    }

    let mut rects = vec![a.light];
    rects.push(a.background.unwrap_or(a.light));
    if let Some(l2) = a.light2 {
        rects.push(l2);
        rects.push(a.background2.unwrap_or(l2));
    }
    let mut per_session: Vec<Matched> = vec![Vec::new(); sessions.len()];
    let mut files_per_session = vec![0usize; sessions.len()];
    let mut claimed: Vec<Option<(usize, usize)>> = vec![None; times.len()]; // (session, index in per_session)
    let mut conflicts = 0usize;
    let mut stream = None;
    let mut untested: Vec<String> = Vec::new();
    let mut range_used = None;
    let (mut frames_decoded, mut decode_seconds) = (0usize, 0.0f64);
    let mut height = 0usize;
    let mut video_used = 0usize;
    let (t_lo, t_hi) = (times[0] - 60.0, times[times.len() - 1] + 60.0);
    for (k, (vt, path)) in videos.iter().enumerate() {
        if *vt < t_lo || *vt > t_hi {
            continue;
        }
        progress(&format!("  reading video {} of {}: {}", k + 1, videos.len(), path.display()));
        let dm = match demux_mkv(path) {
            Ok(d) => d,
            Err(e) => {
                notes.push(format!("skipped: {e}"));
                continue;
            }
        };
        let m = match measure(&dm, path, &rects, &a.decoder, a.range) {
            Ok(m) => m,
            Err(e) => {
                if stream.is_none() {
                    // Every file of a station is the same kind; stop with the reason.
                    return Err(e);
                }
                notes.push(format!("skipped: {e}"));
                continue;
            }
        };
        if height != 0 && height != m.height {
            notes.push(format!("skipped {}: its picture size differs from the earlier files", path.display()));
            continue;
        }
        height = m.height;
        video_used += 1;
        if stream.is_none() {
            stream = Some(m.info.describe());
            untested = m.info.untested();
            range_used = Some(m.range_used);
        }
        for u in m.info.untested() {
            if !untested.contains(&u) {
                untested.push(u);
            }
        }
        frames_decoded += m.frames.len();
        decode_seconds += m.decode_seconds;
        if m.failed > 0 {
            notes.push(format!("{}: {} frame(s) could not be decoded cleanly and were left out", path.display(), m.failed));
        }
        let pts: Vec<f64> = m.frames.iter().map(|f| f.ts).collect();
        let mt = match_segment(*vt, &pts, &times, period);
        if mt.name_error.abs() > 0.25 * period {
            notes.push(format!(
                "{}: the time in the file name is {:+.1} ms from RMS's frame times; corrected before matching (RMS's own matching would mis-assign frames at this size)",
                path.display(),
                mt.name_error * 1e3
            ));
        }
        let mut sess_seen = vec![false; sessions.len()];
        let mut matched_here = 0;
        for (f, j) in m.frames.iter().zip(mt.ft_index.iter()) {
            let Some(j) = *j else { continue };
            let sid = all[j].1;
            match claimed[j] {
                None => {
                    claimed[j] = Some((sid, per_session[sid].len()));
                    per_session[sid].push((times[j], f.means.clone()));
                    matched_here += 1;
                }
                Some((s0, i0)) => {
                    // Two video frames claim one RMS time: drop both.
                    per_session[s0][i0].1.clear();
                    conflicts += 1;
                }
            }
            sess_seen[sid] = true;
        }
        if matched_here == 0 {
            notes.push(format!("{}: none of its frames matches an FT time (FT files missing for this time?)", path.display()));
        }
        for (s, seen) in sess_seen.iter().enumerate() {
            if *seen {
                files_per_session[s] += 1;
            }
        }
    }
    if video_used == 0 {
        let first: Vec<String> = notes.iter().filter(|n| n.starts_with("skipped")).take(3).cloned().collect();
        return Err(format!("none of the video segments could be read: {}", first.join("; ")));
    }
    if conflicts > 0 {
        notes.push(format!("{conflicts} RMS frame time(s) were claimed by two video frames and left out"));
    }
    let rows = height as f64;
    let r1 = a.light.centre_row();
    if a.light.h > 16 {
        notes.push(format!(
            "the light rectangle is {} rows tall; with a rolling shutter its rows are exposed at different times, which blurs the timing. A short, wide rectangle (a few rows) on the glow is better",
            a.light.h
        ));
    }
    let r2 = a.light2.map(|l| l.centre_row());
    if let Some(r2) = r2 {
        if r2 - r1 < rows / 4.0 {
            return Err(format!("the second light (centre row {r2}) must be well below the first (row {r1}), ideally at the bottom edge"));
        }
    }

    let mut results = Vec::new();
    for (k, ses) in sessions.iter().enumerate() {
        let mut m: Matched = std::mem::take(&mut per_session[k]);
        m.retain(|x| !x.1.is_empty());
        m.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
        let obs = |pi: usize, bi: Option<usize>| -> Vec<Observation> {
            m.iter().map(|(t, v)| Observation { t: *t, patch: v[pi], background: bi.map(|b| v[b]), frame: None }).collect()
        };
        let obs1 = obs(0, a.background.map(|_| 1));
        let mut s1 = a.settings.clone();
        s1.rows = rows;
        s1.patch_row = r1;
        s1.reference_row = 0.0;
        s1.readout = a.readout.unwrap_or(0.0);
        let mut est = estimate(&obs1, &s1)?;
        let mut notes_s = Vec::new();
        if obs1.is_empty() {
            est.reasons.push("no saved video frame matches this session's FT times (raw_video_save off, or the video files were deleted)".into());
        }
        if !est.t_centre.is_finite() {
            est.t_centre = 0.5 * (ses.start() + ses.end());
        }
        let mut readout_source = if a.readout.is_some() { "given".to_string() } else { "not given; taken as 0".to_string() };
        let mut readout_measured = None;
        let mut est2 = None;
        if let (Some(r2), Some(_)) = (r2, a.light2) {
            let o2 = obs(2, a.background2.map(|_| 3));
            let mut s2 = s1.clone();
            s2.patch_row = 0.0;
            s2.readout = 0.0;
            let e2 = estimate(&o2, &s2)?;
            if let (Status::Ok, Some(o1), Some(u1), Some(o2v), Some(u2)) = (est.status, est.offset, est.uncertainty, e2.offset, e2.uncertainty) {
                let off1p = o1 - est.readout_correction; // at the first light's row
                let span = (r2 - r1) / rows;
                let rd = (off1p - o2v) / span;
                let ud = (u1 * u1 + u2 * u2).sqrt() / span;
                readout_measured = Some((rd, ud));
                let fp = est.frame_period.unwrap_or(period);
                if rd < -3.0 * ud || rd > fp * 1.05 + 3.0 * ud {
                    notes_s.push(format!(
                        "the two lights give an impossible readout time ({:.2} +/- {:.2} ms); it is not used. Check the rectangles and that both lights are driven by the same pulse",
                        rd * 1e3,
                        ud * 1e3
                    ));
                } else if a.readout.is_none() {
                    let aa = r1 / (r2 - r1);
                    est.offset = Some(off1p + rd * r1 / rows);
                    est.uncertainty = Some((((1.0 + aa) * u1).powi(2) + (aa * u2).powi(2)).sqrt());
                    est.readout_correction = rd * r1 / rows;
                    est.settings.readout = rd;
                    readout_source = "measured with the second light".into();
                } else if let Some(given) = a.readout {
                    if (given - rd).abs() > 3.0 * ud {
                        notes_s.push(format!(
                            "the readout time measured with the two lights ({:.2} +/- {:.2} ms) disagrees with the one given ({:.2} ms); the given one was used",
                            rd * 1e3,
                            ud * 1e3,
                            given * 1e3
                        ));
                    }
                }
            } else if est.status == Status::Ok {
                notes_s.push(format!("the second light gave no result ({}), so the readout time was not measured", e2.status.code()));
            }
            est2 = Some(e2);
        }
        if let Some(dir) = &a.series_dir {
            std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
            let p = dir.join(format!("session_{:02}.csv", k + 1));
            let f = std::fs::File::create(&p).map_err(|e| format!("cannot create {}: {e}", p.display()))?;
            crate::series::write_series(std::io::BufWriter::new(f), &obs1).map_err(|e| format!("cannot write {}: {e}", p.display()))?;
        }
        // The record.
        let mut f = report::record_fields(&est, &a.camera);
        let j = report::json_string;
        let jn = report::json_num;
        let mut add = |k: &str, v: String| f.push((k.to_string(), v));
        add("source", j("rms"));
        add("station", j(&station));
        add("session", (k + 1).to_string());
        add("session_start", j(&format_time(ses.start())));
        add("session_end", j(&format_time(ses.end())));
        add("session_began", j(&ses.began));
        add("ft_frames", ses.entries.len().to_string());
        add("video_frames_matched", m.len().to_string());
        add("video_files", files_per_session[k].to_string());
        add("readout_source", j(&readout_source));
        add("readout_measured_ms", jn(readout_measured.map(|x| x.0), 1e3, 3));
        add("readout_measured_uncertainty_ms", jn(readout_measured.map(|x| x.1), 1e3, 3));
        add("second_light_status", match &est2 {
            Some(e) => j(e.status.code()),
            None => "null".into(),
        });
        add("luma_range", j(match range_used {
            Some(LumaRange::Full) => "full",
            Some(LumaRange::Limited) => "limited",
            _ => "unknown",
        }));
        add("camera_latency_add_s", jn(est.offset, 1.0, 6));
        add("camera_latency_suggested_s", jn(match (est.offset, a.current_latency) {
            (Some(o), Some(c)) => Some(c + o),
            _ => None,
        }, 1.0, 6));
        add("notes", format!("[{}]", notes_s.iter().map(|n| j(n)).collect::<Vec<_>>().join(",")));
        let record = report::fields_json(&f);
        results.push(SessionResult {
            number: k + 1,
            start: ses.start(),
            end: ses.end(),
            began: ses.began.clone(),
            ft_frames: ses.entries.len(),
            video_files: files_per_session[k],
            matched: m.len(),
            est,
            est2,
            readout_source,
            readout_measured,
            notes: notes_s,
            record,
        });
    }
    Ok(StationReport {
        station,
        sessions: results,
        stream,
        untested,
        range_used,
        frames_decoded,
        decode_seconds,
        video_files: video_used,
        notes,
    })
}

fn indent(s: &str, pre: &str) -> String {
    s.lines().map(|l| if l.is_empty() { String::new() } else { format!("{pre}{l}") }).collect::<Vec<_>>().join("\n") + "\n"
}

/// The plain-language report.
pub fn text(r: &StationReport, a: &StationArgs) -> String {
    let mut o = String::new();
    o.push_str(&format!("RMS station {}, camera {}\n", r.station, a.camera));
    if let Some(s) = &r.stream {
        o.push_str(&format!("Video: {s}\n"));
    }
    if r.decode_seconds > 0.0 {
        o.push_str(&format!(
            "Decoded {} frames from {} file(s) in {:.1} s ({:.1} frames per second).\n",
            r.frames_decoded,
            r.video_files,
            r.decode_seconds,
            r.frames_decoded as f64 / r.decode_seconds
        ));
    }
    if !r.untested.is_empty() && matches!(a.decoder, DecoderChoice::BuiltIn) {
        o.push_str(&format!(
            "NOTE: this video uses {}, which the built-in decoder supports in its source code but which no test here has exercised. Check one file against an external decoder (--decoder-cmd) before trusting it.\n",
            r.untested.join(", ")
        ));
    }
    o.push_str(&format!(
        "{} session(s). RMS takes its time origin afresh every time it connects to the camera, so each session is measured on its own.\n\n",
        r.sessions.len()
    ));
    for s in &r.sessions {
        o.push_str(&format!(
            "=== Session {} of {}: {} to {} ({:.1} s; {} RMS frame times, {} matched to video frames from {} file(s))\n    Began at: {}\n",
            s.number,
            r.sessions.len(),
            format_time(s.start),
            format_time(s.end),
            s.end - s.start,
            s.ft_frames,
            s.matched,
            s.video_files,
            s.began
        ));
        if s.est.status == Status::TooFewFrames {
            o.push_str("    TOO SHORT: this session has too little video for a measurement.\n");
        }
        o.push_str(&indent(&report::text(&s.est, &a.camera), "    "));
        o.push_str(&format!("    readout time:           {}", s.readout_source));
        if let Some((rd, ud)) = s.readout_measured {
            o.push_str(&format!(
                "; the two lights give {:.3} +/- {:.3} ms (for RMS's rolling_shutter_readout: {:.5} s)",
                rd * 1e3,
                ud * 1e3,
                rd
            ));
        }
        o.push('\n');
        for n in &s.notes {
            o.push_str(&format!("    note: {n}\n"));
        }
        if let Some(off) = s.est.offset {
            o.push_str(&latency_lines(off, a.current_latency, "    "));
        }
        o.push('\n');
    }
    let ok: Vec<&SessionResult> = r.sessions.iter().filter(|s| s.est.status == Status::Ok).collect();
    o.push_str("=== Summary\n");
    o.push_str(&format!("    {} of {} session(s) gave a trustworthy offset.\n", ok.len(), r.sessions.len()));
    for s in &r.sessions {
        match (s.est.offset, s.est.uncertainty) {
            (Some(off), Some(u)) => o.push_str(&format!("    session {}: offset {:+.3} ms +/- {:.3} ms\n", s.number, off * 1e3, u * 1e3)),
            _ => o.push_str(&format!("    session {}: no result ({})\n", s.number, s.est.status.code())),
        }
    }
    if ok.len() >= 2 {
        let offs: Vec<f64> = ok.iter().filter_map(|s| s.est.offset).collect();
        let lo = offs.iter().cloned().fold(f64::INFINITY, f64::min);
        let hi = offs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let umax = ok.iter().filter_map(|s| s.est.uncertainty).fold(0.0, f64::max);
        if hi - lo > 3.0 * umax {
            o.push_str(&format!(
                "    The offset changes from session to session (by up to {:.2} ms). A single camera_latency cannot correct that; RMS's time origin moves at each reconnection.\n",
                (hi - lo) * 1e3
            ));
        }
    }
    for n in &r.notes {
        o.push_str(&format!("    note: {n}\n"));
    }
    o
}

/// The suggested RMS setting, worded with the necessary caution.
pub fn latency_lines(offset: f64, current: Option<f64>, pre: &str) -> String {
    let mut o = String::new();
    o.push_str(&format!(
        "{pre}RMS setting (to be confirmed with the GMN team): camera_latency should be increased by {:+.6} s",
        offset
    ));
    match current {
        Some(c) => o.push_str(&format!(": from {c:.6} to {:.6} s.\n", c + offset)),
        None => o.push_str(&format!(
            " (the template .config has 0.05, which would become {:.6} s; give --current-camera-latency for your value).\n",
            0.05 + offset
        )),
    }
    o.push_str(&format!(
        "{pre}  This assumes an RMS frame time means the middle of the top row's exposure, which is not settled. (RMS's frame_time_offset, if used instead, has the opposite sign: {:+.6} s.)\n",
        -offset
    ));
    o
}
