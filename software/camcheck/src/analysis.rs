//! Turns the list of received frames into the numbers in the report.
//! Pure functions only: everything here is tested with made-up frame lists.

use serde::Serialize;

use crate::stats::{self, GapCount, Summary};

/// One received video frame (one picture), as recorded during the run.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameRecord {
    /// The camera's own timestamp for the frame (RTP timestamp, unwrapped), in ticks of
    /// `clock_rate` per second. Only differences between frames are meaningful.
    pub rtp_ts: i64,
    /// Ticks per second of `rtp_ts` (90 000 for video).
    pub clock_rate: u32,
    /// When the last piece of the frame arrived here, in seconds on this computer's
    /// steady clock, counted from the start of the run (shared by all cameras).
    pub arrival_s: f64,
    /// Size of the compressed frame in bytes (video data only, without network headers).
    pub bytes: u64,
    /// True for a key frame (a frame that can be decoded on its own).
    pub key: bool,
    /// Network packets that went missing just before this frame.
    pub lost_packets: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ClockDrift {
    /// How fast the camera's clock runs compared with this computer's clock, in parts
    /// per million. Positive: camera clock fast. 100 ppm is 0.36 seconds per hour.
    pub ppm: f64,
    /// One-sigma uncertainty of `ppm` from the fit.
    pub ppm_uncertainty: f64,
    /// Scatter of arrival times around the fitted straight line, in milliseconds.
    /// This is the delivery jitter with the clock drift taken out.
    pub arrival_scatter_ms: f64,
    pub frames_used: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KeyFrames {
    pub count: u64,
    /// Spacing between key frames, counted in received frames.
    pub spacing_frames: Option<Summary>,
    /// Spacing between key frames in seconds of camera time.
    pub spacing_seconds: Option<Summary>,
    /// Average key-frame size in kilobytes (1000 bytes).
    pub mean_size_kb: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DataRate {
    pub total_megabytes: f64,
    /// Average over the run, megabits (1 000 000 bits) per second.
    pub average_mbps: f64,
    /// Highest total in any one-second window, megabits per second.
    pub peak_1s_mbps: f64,
    /// Frame sizes in kilobytes (1000 bytes).
    pub frame_size_kb: Option<Summary>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Analysis {
    pub frames_received: u64,
    /// From the first to the last frame, on this computer's clock.
    pub measured_seconds: f64,
    /// The usual gap between frames according to the camera's timestamps (the median).
    pub nominal_interval_ms: Option<f64>,
    /// Frame rate the camera is running at, from its own timestamps, with missing frames
    /// counted as if they had arrived. This is the number checked against --min-fps.
    pub camera_fps: Option<f64>,
    /// Frames that actually arrived per second, on this computer's clock.
    pub received_fps: Option<f64>,
    /// Gaps between frames from the camera's timestamps, milliseconds.
    pub camera_intervals_ms: Option<Summary>,
    /// Gaps between frame arrivals on this computer, milliseconds.
    pub arrival_intervals_ms: Option<Summary>,
    pub clock_drift: Option<ClockDrift>,
    pub missing: GapCount,
    /// Missing frames as a percentage of the frames that should have arrived.
    pub missing_percent: f64,
    /// Frames whose timestamp did not move forward (repeated or going backwards).
    pub timestamp_anomalies: u64,
    pub lost_packets: u64,
    pub frames_after_packet_loss: u64,
    pub key_frames: KeyFrames,
    pub data_rate: DataRate,
}

/// Analyse the frames of one camera. Frames must be in arrival order.
pub fn analyse(frames: &[FrameRecord]) -> Analysis {
    let n = frames.len();
    let clock = frames
        .first()
        .map(|f| f.clock_rate.max(1))
        .unwrap_or(90_000) as f64;

    let measured_seconds = if n >= 2 {
        frames[n - 1].arrival_s - frames[0].arrival_s
    } else {
        0.0
    };

    let mut cam_iv_ms = Vec::with_capacity(n.saturating_sub(1));
    let mut arr_iv_ms = Vec::with_capacity(n.saturating_sub(1));
    let mut anomalies = 0u64;
    for w in frames.windows(2) {
        let d = w[1].rtp_ts - w[0].rtp_ts;
        if d <= 0 {
            anomalies += 1;
        } else {
            cam_iv_ms.push(d as f64 / clock * 1000.0);
        }
        arr_iv_ms.push((w[1].arrival_s - w[0].arrival_s) * 1000.0);
    }

    let nominal_interval_ms = stats::median(&cam_iv_ms);
    let missing = match nominal_interval_ms {
        Some(nom) => stats::count_gaps(&cam_iv_ms, nom),
        None => stats::count_gaps(&[], 0.0),
    };
    let missing_percent = if n > 0 {
        missing.missing_frames as f64 / (n as u64 + missing.missing_frames) as f64 * 100.0
    } else {
        0.0
    };

    let camera_span_s: f64 = cam_iv_ms.iter().sum::<f64>() / 1000.0;
    let camera_fps = (camera_span_s > 0.0)
        .then(|| (cam_iv_ms.len() as f64 + missing.missing_frames as f64) / camera_span_s);
    let received_fps = (measured_seconds > 0.0).then(|| (n - 1) as f64 / measured_seconds);

    // Clock drift: fit arrival time (local) against camera time. Only frames whose
    // timestamps move forward are used.
    let clock_drift = {
        let mut x = Vec::with_capacity(n);
        let mut y = Vec::with_capacity(n);
        let mut last: Option<i64> = None;
        if let Some(first) = frames.first() {
            for f in frames {
                if last.is_none_or(|l| f.rtp_ts > l) {
                    x.push((f.rtp_ts - first.rtp_ts) as f64 / clock);
                    y.push(f.arrival_s);
                    last = Some(f.rtp_ts);
                }
            }
        }
        stats::fit_line(&x, &y).map(|fit| {
            // slope = local seconds per camera second. Camera fast => slope < 1.
            ClockDrift {
                ppm: (1.0 / fit.slope - 1.0) * 1e6,
                ppm_uncertainty: fit.slope_std_err / (fit.slope * fit.slope) * 1e6,
                arrival_scatter_ms: fit.residual_std * 1000.0,
                frames_used: fit.points,
            }
        })
    };

    // Key frames.
    let key_idx: Vec<usize> = (0..n).filter(|&i| frames[i].key).collect();
    let spacing_frames: Vec<f64> = key_idx.windows(2).map(|w| (w[1] - w[0]) as f64).collect();
    let spacing_seconds: Vec<f64> = key_idx
        .windows(2)
        .map(|w| (frames[w[1]].rtp_ts - frames[w[0]].rtp_ts) as f64 / clock)
        .collect();
    let key_sizes: Vec<f64> = key_idx
        .iter()
        .map(|&i| frames[i].bytes as f64 / 1000.0)
        .collect();
    let key_frames = KeyFrames {
        count: key_idx.len() as u64,
        spacing_frames: stats::summarize(&spacing_frames),
        spacing_seconds: stats::summarize(&spacing_seconds),
        mean_size_kb: stats::summarize(&key_sizes).map(|s| s.mean),
    };

    // Data rate. n frames span n - 1 intervals between first and last arrival; each
    // frame "owns" one interval, so the time covered is span * n / (n - 1).
    let total_bytes: u64 = frames.iter().map(|f| f.bytes).sum();
    let t: Vec<f64> = frames.iter().map(|f| f.arrival_s).collect();
    let b: Vec<u64> = frames.iter().map(|f| f.bytes).collect();
    let sizes_kb: Vec<f64> = frames.iter().map(|f| f.bytes as f64 / 1000.0).collect();
    let data_rate = DataRate {
        total_megabytes: total_bytes as f64 / 1e6,
        average_mbps: if measured_seconds > 0.0 {
            total_bytes as f64 * 8.0 / (measured_seconds * n as f64 / (n - 1) as f64) / 1e6
        } else {
            0.0
        },
        peak_1s_mbps: stats::peak_window_sum(&t, &b, 1.0) as f64 * 8.0 / 1e6,
        frame_size_kb: stats::summarize(&sizes_kb),
    };

    Analysis {
        frames_received: n as u64,
        measured_seconds,
        nominal_interval_ms,
        camera_fps,
        received_fps,
        camera_intervals_ms: stats::summarize(&cam_iv_ms),
        arrival_intervals_ms: stats::summarize(&arr_iv_ms),
        clock_drift,
        missing,
        missing_percent,
        timestamp_anomalies: anomalies,
        lost_packets: frames.iter().map(|f| f.lost_packets as u64).sum(),
        frames_after_packet_loss: frames.iter().filter(|f| f.lost_packets > 0).count() as u64,
        key_frames,
        data_rate,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A synthetic camera: `fps` frames per second by its own clock, which runs
    /// `drift_ppm` fast, a key frame every `gop` frames, and frames at the listed
    /// positions never sent.
    pub(crate) fn synthetic(
        count: usize,
        fps: f64,
        drift_ppm: f64,
        gop: usize,
        skip: &[usize],
        jitter_s: f64,
    ) -> Vec<FrameRecord> {
        let ticks = (90_000.0 / fps).round() as i64;
        let mut out = Vec::new();
        for i in 0..count {
            if skip.contains(&i) {
                continue;
            }
            let cam_s = i as f64 * ticks as f64 / 90_000.0;
            // Camera fast by drift_ppm => true (local) elapsed is shorter.
            let local = 10.0 + cam_s / (1.0 + drift_ppm * 1e-6);
            // Deterministic jitter pattern.
            let j = match i % 4 {
                0 => jitter_s,
                1 => -jitter_s,
                2 => 0.5 * jitter_s,
                _ => -0.5 * jitter_s,
            };
            out.push(FrameRecord {
                rtp_ts: 1_000_000 + i as i64 * ticks,
                clock_rate: 90_000,
                arrival_s: local + j,
                bytes: if i % gop == 0 { 200_000 } else { 50_000 },
                key: i % gop == 0,
                lost_packets: 0,
            });
        }
        out
    }

    #[test]
    fn perfect_stream() {
        let f = synthetic(250, 25.0, 0.0, 25, &[], 0.0);
        let a = analyse(&f);
        assert_eq!(a.frames_received, 250);
        assert!((a.nominal_interval_ms.unwrap() - 40.0).abs() < 1e-9);
        assert!((a.camera_fps.unwrap() - 25.0).abs() < 1e-9);
        assert!((a.received_fps.unwrap() - 25.0).abs() < 1e-6);
        assert_eq!(a.missing.missing_frames, 0);
        assert_eq!(a.missing_percent, 0.0);
        let iv = a.camera_intervals_ms.unwrap();
        assert!(iv.std_dev < 1e-9 && (iv.min - 40.0).abs() < 1e-9);
        assert_eq!(a.key_frames.count, 10);
        let ks = a.key_frames.spacing_frames.unwrap();
        assert_eq!((ks.min, ks.max), (25.0, 25.0));
        assert!((a.key_frames.spacing_seconds.unwrap().mean - 1.0).abs() < 1e-9);
        assert!((a.key_frames.mean_size_kb.unwrap() - 200.0).abs() < 1e-9);
        // Per second: 1 key frame of 200 kB + 24 of 50 kB = 1.4 MB = 11.2 Mbit.
        assert!(
            (a.data_rate.average_mbps - 11.2).abs() < 0.01,
            "{}",
            a.data_rate.average_mbps
        );
        assert!((a.data_rate.peak_1s_mbps - 11.2).abs() < 1e-9);
        assert!(a.clock_drift.unwrap().ppm.abs() < 1e-3);
    }

    #[test]
    fn missing_frames_found() {
        // 1000 frames, 3 single drops and a run of 2.
        let f = synthetic(1000, 25.0, 0.0, 50, &[100, 200, 300, 500, 501], 0.0);
        let a = analyse(&f);
        assert_eq!(a.frames_received, 995);
        assert_eq!(a.missing.missing_frames, 5);
        assert_eq!(a.missing.gaps, 4);
        assert_eq!(a.missing.largest_gap_frames, 2);
        assert!((a.missing_percent - 0.5).abs() < 1e-9);
        // Camera rate unaffected by drops; received rate lower.
        assert!((a.camera_fps.unwrap() - 25.0).abs() < 1e-9);
        assert!(a.received_fps.unwrap() < 24.9);
    }

    #[test]
    fn drift_measured_through_jitter() {
        let f = synthetic(25 * 600, 25.0, 40.0, 50, &[], 0.003);
        let a = analyse(&f);
        let d = a.clock_drift.unwrap();
        assert!((d.ppm - 40.0).abs() < 0.5, "ppm {}", d.ppm);
        assert!(d.ppm_uncertainty < 0.5);
        assert!(d.arrival_scatter_ms > 1.5 && d.arrival_scatter_ms < 3.0);
        let arr = a.arrival_intervals_ms.unwrap();
        assert!(arr.max > 43.0 && arr.min < 37.0);
        // Camera timestamps are perfectly regular even though arrivals jitter.
        assert!(a.camera_intervals_ms.unwrap().std_dev < 1e-9);
    }

    #[test]
    fn negative_drift() {
        let f = synthetic(25 * 300, 25.0, -100.0, 50, &[], 0.0);
        let d = analyse(&f).clock_drift.unwrap();
        assert!((d.ppm + 100.0).abs() < 0.01, "ppm {}", d.ppm);
    }

    #[test]
    fn packet_loss_and_anomalies() {
        let mut f = synthetic(100, 30.0, 0.0, 30, &[], 0.0);
        f[10].lost_packets = 3;
        f[20].lost_packets = 1;
        f[30].rtp_ts = f[29].rtp_ts; // repeated timestamp
        let a = analyse(&f);
        assert_eq!(a.lost_packets, 4);
        assert_eq!(a.frames_after_packet_loss, 2);
        assert_eq!(a.timestamp_anomalies, 1);
        assert!((a.nominal_interval_ms.unwrap() - 33.333).abs() < 0.01);
    }

    #[test]
    fn tiny_inputs_do_not_panic() {
        let a = analyse(&[]);
        assert_eq!(a.frames_received, 0);
        assert!(a.camera_fps.is_none() && a.clock_drift.is_none());
        let one = synthetic(1, 25.0, 0.0, 25, &[], 0.0);
        let a = analyse(&one);
        assert_eq!(a.frames_received, 1);
        assert!(a.received_fps.is_none());
        let two = synthetic(2, 25.0, 0.0, 25, &[], 0.0);
        assert!(analyse(&two).clock_drift.is_none());
    }
}
