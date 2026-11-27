//! A pretend RMS station: the files RMS would leave after recording a
//! camera that sees the timing light, with known true offsets.
//!
//! What is imitated, and how closely (see README "The synthetic RMS
//! recording"):
//! - the camera: frames from its own crystal (a clock drift), each row exposed
//!   `readout * row / height` after the top row, the light on for `pulse` at
//!   the start of every UTC second, a soft glow over the light rectangle, sky
//!   background, per-pixel noise, optional gamma encoding, frames lost on the
//!   network;
//! - RMS's times: each frame's FT time is true mid-exposure of the top row
//!   plus that session's offset plus a little scatter (RMS smooths its
//!   times); the video's own presentation times follow arrival times with
//!   more scatter, and a segment's name time is its first frame's arrival
//!   time, which differs from the FT time by a few milliseconds;
//! - sessions: RMS reconnects with a gap, the frame counter carrying on, and
//!   a different offset afterwards; a restart sets the counter back to 0;
//! - frames RMS's processing dropped are in the video but not in the FT files;
//! - files: FT files of up to 256 frames (a short one at each reconnection),
//!   raw video segments starting at keyframes, both named and filed by hour
//!   the way RMS does.
//!
//! Not imitated: the H.264 profile of a real camera (the built-in encoder
//! writes Constrained Baseline: CAVLC, no B-frames), GStreamer's exact
//! Matroska output (SeekHead, Cues, Tags are not written), RMS's own PTS
//! smoothing algorithm, and the real relation between arrival and capture.

use crate::extract::Rect;
use crate::model::lit_fraction;
use crate::rms::{ft_bytes, ft_file_name, hour_folder, video_file_name, FtEntry};
use crate::rng::Rng;
use crate::video::{encode_grey, write_mkv, MkvFrame};
use std::path::Path;

/// One RMS capture session.
#[derive(Clone, Debug)]
pub struct SimSession {
    /// Length of the session, seconds.
    pub duration: f64,
    /// True offset (RMS time minus true mid-exposure of the top row), seconds.
    pub offset: f64,
    /// Time with no frames before this session (a reconnection), seconds.
    pub gap_before: f64,
    /// RMS was restarted before this session: its frame counter starts at 0.
    pub restart: bool,
}

#[derive(Clone, Debug)]
pub struct StationSim {
    pub station: String,
    pub width: usize,
    pub height: usize,
    pub fps: f64,
    /// Exposure time; `None` = the whole frame period.
    pub exposure: Option<f64>,
    /// Sensor readout time, top row to bottom row.
    pub readout: f64,
    pub pulse: f64,
    pub drift_ppm: f64,
    pub sessions: Vec<SimSession>,
    /// Unix time the first session starts near.
    pub start: f64,
    pub light: Rect,
    pub background: Rect,
    pub light2: Option<Rect>,
    pub background2: Option<Rect>,
    /// Brightness the light adds at the middle of its glow when on for a whole exposure.
    pub led: f64,
    pub sky: f64,
    /// Noise per pixel (standard deviation).
    pub pixel_noise: f64,
    /// The camera's brightness encoding (1 = linear).
    pub gamma: f64,
    /// Scatter of RMS's (smoothed) frame times, seconds.
    pub ft_jitter: f64,
    /// Scatter of arrival times (the video's own timestamps), seconds.
    pub arrival_jitter: f64,
    /// Largest difference between a segment's name time and its first FT time, seconds.
    pub name_error: f64,
    /// Fraction of frames lost before RMS (missing from video and FT files).
    pub camera_drop: f64,
    /// Fraction of frames RMS's processing dropped (in the video, not in FT files).
    pub rms_drop: f64,
    /// Raw video segment length (RMS `raw_video_duration`), seconds.
    pub segment_s: f64,
    /// Keyframe interval, frames.
    pub gop: u32,
    pub full_range: bool,
    pub seed: u64,
}

impl Default for StationSim {
    fn default() -> Self {
        StationSim {
            station: "XX0001".into(),
            width: 320,
            height: 180,
            fps: 25.0,
            exposure: None,
            readout: 0.0,
            pulse: 0.100,
            drift_ppm: 30.0,
            sessions: vec![
                SimSession { duration: 60.0, offset: 0.035, gap_before: 0.0, restart: false },
                SimSession { duration: 40.0, offset: 0.052, gap_before: 3.0, restart: false },
                SimSession { duration: 3.0, offset: 0.044, gap_before: 2.5, restart: false },
            ],
            start: 1_800_000_000.0,
            light: Rect { x: 80, y: 0, w: 160, h: 6 },
            background: Rect { x: 80, y: 40, w: 160, h: 6 },
            light2: None,
            background2: None,
            led: 160.0,
            sky: 20.0,
            pixel_noise: 4.0,
            gamma: 1.0,
            ft_jitter: 0.001,
            arrival_jitter: 0.003,
            name_error: 0.008,
            camera_drop: 0.005,
            rms_drop: 0.003,
            segment_s: 10.0,
            gop: 25,
            full_range: true,
            seed: 1,
        }
    }
}

/// The truth about one simulated session, for checking an analysis.
#[derive(Clone, Debug)]
pub struct SessionTruth {
    pub offset: f64,
    pub first_ft: f64,
    pub last_ft: f64,
    pub ft_frames: usize,
    pub video_frames: usize,
    pub segments: usize,
}

struct VFrame {
    arrival: f64,
    pixels: Vec<u8>,
}

/// Write the station's `TimeFiles` and `VideoFiles` under `dir`.
pub fn write_station(sim: &StationSim, dir: &Path) -> Result<Vec<SessionTruth>, String> {
    let (w, h) = (sim.width, sim.height);
    if w < 16 || h < 16 || w % 2 == 1 || h % 2 == 1 {
        return Err("the picture must be at least 16x16 with even width and height".into());
    }
    for (r, what) in [(Some(sim.light), "light"), (Some(sim.background), "background"), (sim.light2, "second light"), (sim.background2, "second background")] {
        if let Some(r) = r {
            r.check(w, h, what)?;
        }
    }
    if !(sim.fps > 0.0 && sim.fps <= 1000.0) || !(sim.pulse > 0.0 && sim.pulse < 1.0) || !(sim.segment_s > 0.0) || sim.sessions.is_empty() {
        return Err("frame rate, pulse length, segment length and sessions must be sensible".into());
    }
    let mut rng = Rng::new(sim.seed);
    let period = 1.0 / sim.fps / (1.0 + sim.drift_ppm * 1e-6);
    let e = sim.exposure.unwrap_or(period).min(period);
    let time_dir = dir.join("TimeFiles");
    let video_dir = dir.join("VideoFiles");
    // Glow shape over each light rectangle: brightest in the middle.
    let glow = |r: &Rect, x: usize| -> f64 {
        let u = (x as f64 + 0.5 - r.x as f64 - r.w as f64 / 2.0) / (r.w as f64 / 2.0);
        1.0 - 0.5 * u * u
    };
    let encode_px = |v: f64| -> f64 {
        let v = v.clamp(0.0, 255.0);
        if sim.gamma == 1.0 {
            v
        } else {
            255.0 * (v / 255.0).powf(1.0 / sim.gamma)
        }
    };
    let mut truths = Vec::new();
    let mut counter: u32 = 0;
    // Camera frame number of the first frame of the session; camera starts at a random phase.
    let mut t_cam = sim.start + rng.uniform();
    for (si, ses) in sim.sessions.iter().enumerate() {
        if ses.restart {
            counter = 0;
        }
        if si > 0 {
            t_cam += ses.gap_before;
        }
        let n_frames = (ses.duration / period).floor() as usize;
        let mut ft: Vec<FtEntry> = Vec::new();
        let mut video: Vec<VFrame> = Vec::new();
        for _ in 0..n_frames {
            let s_top = t_cam; // start of exposure of the top row
            t_cam += period;
            let u_drop = rng.uniform();
            let u_rms = rng.uniform();
            let z_ft = rng.normal();
            let z_arr = rng.normal();
            if u_drop < sim.camera_drop {
                continue;
            }
            let c_top = s_top + 0.5 * e;
            let tau = c_top + ses.offset + sim.ft_jitter * z_ft;
            let arrival = c_top + ses.offset + sim.arrival_jitter * z_arr;
            // The picture: lit fraction per row (rolling shutter), glow, noise, encoding.
            let base = c_top.floor();
            let mut px = vec![0u8; w * h];
            let row_f = |y: usize| lit_fraction(c_top - base + sim.readout * (y as f64 + 0.5) / h as f64, e, sim.pulse).f;
            for y in 0..h {
                let f = if (sim.light.y..sim.light.y + sim.light.h).contains(&y) || sim.light2.map_or(false, |r| (r.y..r.y + r.h).contains(&y)) {
                    row_f(y)
                } else {
                    0.0
                };
                for x in 0..w {
                    let mut v = sim.sky;
                    for r in std::iter::once(&sim.light).chain(sim.light2.iter()) {
                        if (r.x..r.x + r.w).contains(&x) && (r.y..r.y + r.h).contains(&y) {
                            v += sim.led * glow(r, x) * f;
                        }
                    }
                    v += sim.pixel_noise * rng.normal();
                    // Dither to whole codes so the average is unbiased.
                    let enc = encode_px(v);
                    let fl = enc.floor();
                    let code = if rng.uniform() < enc - fl { fl + 1.0 } else { fl };
                    px[y * w + x] = code.clamp(0.0, 255.0) as u8;
                }
            }
            video.push(VFrame { arrival, pixels: px });
            if u_rms >= sim.rms_drop {
                ft.push(FtEntry { frame: counter, t: tau });
                counter = counter.wrapping_add(1);
            }
        }
        // FT files: blocks of 256 processed frames, the last one short.
        for block in ft.chunks(256) {
            let t0 = block[0].t;
            let d = time_dir.join(hour_folder(t0));
            std::fs::create_dir_all(&d).map_err(|e| format!("cannot create {}: {e}", d.display()))?;
            let p = d.join(ft_file_name(&sim.station, t0));
            std::fs::write(&p, ft_bytes(block)).map_err(|e| format!("cannot write {}: {e}", p.display()))?;
        }
        // Video segments: a new one at the first keyframe after segment_s.
        let mut segments = 0;
        let mut k = 0;
        let per_seg = ((sim.segment_s * sim.fps).round() as usize).max(1);
        let gop = sim.gop.max(1) as usize;
        let per_seg = per_seg.div_ceil(gop) * gop;
        while k < video.len() {
            let end = (k + per_seg).min(video.len());
            let seg = &video[k..end];
            let enc = encode_grey(w, h, sim.fps, seg.iter().map(|f| f.pixels.clone()), sim.full_range, sim.gop)?;
            let a0 = seg[0].arrival;
            let name_t = a0 + sim.name_error * (2.0 * rng.uniform() - 1.0);
            let frames: Vec<MkvFrame> = enc
                .into_iter()
                .zip(seg)
                .map(|((key, d), f)| MkvFrame { ts_ms: ((f.arrival - a0) * 1000.0).round().max(0.0) as u64, keyframe: key, annexb: d })
                .collect();
            let d = video_dir.join(hour_folder(name_t));
            std::fs::create_dir_all(&d).map_err(|e| format!("cannot create {}: {e}", d.display()))?;
            write_mkv(&d.join(video_file_name(&sim.station, name_t)), w as u32, h as u32, sim.fps, &frames)?;
            segments += 1;
            k = end;
        }
        truths.push(SessionTruth {
            offset: ses.offset,
            first_ft: ft.first().map_or(f64::NAN, |x| x.t),
            last_ft: ft.last().map_or(f64::NAN, |x| x.t),
            ft_frames: ft.len(),
            video_frames: video.len(),
            segments,
        });
    }
    Ok(truths)
}
