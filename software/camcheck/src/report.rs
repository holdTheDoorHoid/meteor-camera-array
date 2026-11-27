//! Pass/fail checks and the written reports (Markdown for people, JSON for programs).

use serde::Serialize;

use crate::analysis::Analysis;
use crate::capture::{EndReason, StreamInfo, TransportChoice};
use crate::procstat::ProcessLoad;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Thresholds {
    pub min_width: u32,
    pub min_height: u32,
    pub min_fps: f64,
    pub max_missing_percent: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Thresholds {
            min_width: 3840,
            min_height: 2160,
            min_fps: 25.0,
            max_missing_percent: 0.1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    pub name: String,
    pub required: String,
    pub measured: String,
    pub pass: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CameraReport {
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// When this camera's measurement started (UTC).
    pub t: String,
    pub camera: String,
    /// The camera address with any password replaced by REDACTED.
    pub address: String,
    /// "PASS" or "FAIL".
    pub verdict: &'static str,
    pub checks: Vec<Check>,
    pub stream: Option<StreamInfo>,
    pub end: EndReason,
    pub end_message: String,
    pub measured_for_s: f64,
    pub parameter_changes: u32,
    pub analysis: Analysis,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Settings {
    pub duration_s: f64,
    pub warmup_s: f64,
    pub transport: TransportChoice,
    pub thresholds: Thresholds,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunReport {
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// Start of the run (UTC).
    pub t: String,
    /// End of the run (UTC).
    pub t_end: String,
    pub tool: &'static str,
    pub version: &'static str,
    pub host: Option<String>,
    pub overall: &'static str,
    pub settings: Settings,
    pub process: ProcessLoad,
    pub cameras: Vec<CameraReport>,
}

/// Round to two decimals for the frame-rate check, so a camera whose timestamps say
/// 24.9999 frames per second (rounding inside the camera) is treated as 25.00.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn evaluate(
    th: &Thresholds,
    info: Option<&StreamInfo>,
    a: &Analysis,
    end: &EndReason,
    end_message: &str,
) -> Vec<Check> {
    let mut checks = Vec::new();
    let (w, h) = info.map_or((None, None), |i| (i.width, i.height));
    checks.push(Check {
        name: "Resolution".into(),
        required: format!("at least {} x {}", th.min_width, th.min_height),
        measured: match (w, h) {
            (Some(w), Some(h)) => format!("{w} x {h}"),
            _ => "unknown (could not read it from the stream)".into(),
        },
        pass: matches!((w, h), (Some(w), Some(h)) if w >= th.min_width && h >= th.min_height),
    });
    checks.push(Check {
        name: "Frame rate".into(),
        required: format!("at least {:.2} frames per second", th.min_fps),
        measured: match a.camera_fps {
            Some(f) => format!("{:.2} frames per second", round2(f)),
            None => "unknown (fewer than two frames received)".into(),
        },
        pass: a.camera_fps.is_some_and(|f| round2(f) >= th.min_fps),
    });
    let have_frames = a.frames_received >= 2;
    checks.push(Check {
        name: "Missing frames".into(),
        required: format!("no more than {}%", th.max_missing_percent),
        measured: if have_frames {
            format!(
                "{:.3}% ({} of {})",
                a.missing_percent,
                a.missing.missing_frames,
                a.frames_received + a.missing.missing_frames
            )
        } else {
            "unknown (fewer than two frames received)".into()
        },
        pass: have_frames && a.missing_percent <= th.max_missing_percent,
    });
    checks.push(Check {
        name: "Ran to the end".into(),
        required: "stream kept going for the whole measurement".into(),
        measured: end_message.to_string(),
        pass: *end == EndReason::Completed,
    });
    checks
}

pub fn verdict(checks: &[Check]) -> &'static str {
    if !checks.is_empty() && checks.iter().all(|c| c.pass) {
        "PASS"
    } else {
        "FAIL"
    }
}

// ---------------------------------------------------------------- Markdown

fn opt(v: Option<f64>, digits: usize) -> String {
    v.map_or("–".to_string(), |v| format!("{v:.digits$}"))
}

/// Seconds without needless decimals: 60, 2.5.
fn secs(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

fn row(out: &mut String, label: &str, cells: impl IntoIterator<Item = String>) {
    out.push_str("| ");
    out.push_str(label);
    for c in cells {
        out.push_str(" | ");
        out.push_str(&c.replace('|', "/"));
    }
    out.push_str(" |\n");
}

/// Write the people-readable report.
pub fn markdown(r: &RunReport) -> String {
    let mut s = String::new();
    let cams = &r.cameras;
    s.push_str("# Camera bench test (camcheck)\n\n");
    s.push_str(&format!(
        "**Overall result: {}**{}\n\n",
        r.overall,
        if r.overall == "PASS" {
            " (every camera met every requirement)"
        } else {
            " (at least one camera missed a requirement; see below)"
        }
    ));
    s.push_str(&format!(
        "- Started: {} (UTC)\n- Finished: {} (UTC)\n",
        r.t, r.t_end
    ));
    if let Some(h) = &r.host {
        s.push_str(&format!("- Computer: {h}\n"));
    }
    s.push_str(&format!(
        "- Measured for {} s per camera, after {} s of warm-up that is not counted\n",
        secs(r.settings.duration_s),
        secs(r.settings.warmup_s)
    ));
    s.push_str(&format!(
        "- Video carried over {}\n- camcheck version {}\n\n",
        match r.settings.transport {
            TransportChoice::Tcp => "TCP (the RTSP connection itself; the network resends lost pieces, so packet loss shows up as delay instead)",
            TransportChoice::Udp => "UDP (lost network packets are really lost and are counted)",
        },
        r.version
    ));

    // Verdicts.
    s.push_str("## Result per camera\n\n");
    s.push_str("| Camera | Result | Why |\n|---|---|---|\n");
    for c in cams {
        let why: Vec<String> = c
            .checks
            .iter()
            .filter(|k| !k.pass)
            .map(|k| format!("{}: {} (needs {})", k.name, k.measured, k.required))
            .collect();
        row(
            &mut s,
            &c.camera,
            [
                format!("**{}**", c.verdict),
                if why.is_empty() {
                    "all requirements met".into()
                } else {
                    why.join("; ")
                },
            ],
        );
    }
    s.push('\n');

    // Side by side numbers.
    s.push_str("## Measurements side by side\n\n");
    s.push_str("| | ");
    s.push_str(
        &cams
            .iter()
            .map(|c| c.camera.clone())
            .collect::<Vec<_>>()
            .join(" | "),
    );
    s.push_str(" |\n|---|");
    s.push_str(&"---|".repeat(cams.len()));
    s.push('\n');
    let col = |f: &dyn Fn(&CameraReport) -> String| cams.iter().map(f).collect::<Vec<_>>();
    let info = |c: &CameraReport| c.stream.clone();

    s.push_str("| **What the camera delivers** |");
    s.push_str(&" |".repeat(cams.len()));
    s.push('\n');
    row(
        &mut s,
        "Codec",
        col(&|c| {
            info(c).map_or("–".into(), |i| match i.codec_detail {
                Some(d) => format!("{} ({d})", i.codec),
                None => i.codec,
            })
        }),
    );
    row(
        &mut s,
        "Picture size (from the stream)",
        col(&|c| match info(c) {
            Some(StreamInfo {
                width: Some(w),
                height: Some(h),
                ..
            }) => format!("{w} x {h}"),
            _ => "unknown".into(),
        }),
    );
    row(
        &mut s,
        "Frame rate written in the stream",
        col(&|c| opt(info(c).and_then(|i| i.declared_fps_in_stream), 2)),
    );
    row(
        &mut s,
        "Frame rate in the RTSP description",
        col(&|c| opt(info(c).and_then(|i| i.declared_fps_in_description), 2)),
    );

    s.push_str("| **Frame rate** |");
    s.push_str(&" |".repeat(cams.len()));
    s.push('\n');
    row(
        &mut s,
        "Camera frame rate (fps, its own timestamps)",
        col(&|c| opt(c.analysis.camera_fps, 3)),
    );
    row(
        &mut s,
        "Frames received per second here",
        col(&|c| opt(c.analysis.received_fps, 3)),
    );
    row(
        &mut s,
        "Frames received",
        col(&|c| c.analysis.frames_received.to_string()),
    );
    row(
        &mut s,
        "Missing frames",
        col(&|c| {
            format!(
                "{} ({:.3}%) in {} gap(s), longest {}",
                c.analysis.missing.missing_frames,
                c.analysis.missing_percent,
                c.analysis.missing.gaps,
                c.analysis.missing.largest_gap_frames
            )
        }),
    );
    row(
        &mut s,
        "Lost network packets",
        col(&|c| {
            format!(
                "{} (before {} frame(s))",
                c.analysis.lost_packets, c.analysis.frames_after_packet_loss
            )
        }),
    );
    row(
        &mut s,
        "Timestamps repeated or going backwards",
        col(&|c| c.analysis.timestamp_anomalies.to_string()),
    );

    s.push_str("| **Timing (milliseconds)** |");
    s.push_str(&" |".repeat(cams.len()));
    s.push('\n');
    let iv = |c: &CameraReport, cam: bool| -> Option<crate::stats::Summary> {
        if cam {
            c.analysis.camera_intervals_ms.clone()
        } else {
            c.analysis.arrival_intervals_ms.clone()
        }
    };
    for (cam, label) in [(true, "camera timestamps"), (false, "arrival here")] {
        row(
            &mut s,
            &format!("Gap between frames, {label}: average ± spread"),
            col(&|c| {
                iv(c, cam).map_or("–".into(), |v| {
                    format!("{:.2} ± {:.2}", v.mean, v.std_dev)
                })
            }),
        );
        row(
            &mut s,
            &format!("Gap between frames, {label}: shortest / longest"),
            col(&|c| iv(c, cam).map_or("–".into(), |v| format!("{:.2} / {:.2}", v.min, v.max))),
        );
        row(
            &mut s,
            &format!("Gap between frames, {label}: 1% / 50% / 99%"),
            col(&|c| {
                iv(c, cam).map_or("–".into(), |v| {
                    format!("{:.2} / {:.2} / {:.2}", v.p01, v.p50, v.p99)
                })
            }),
        );
    }
    row(
        &mut s,
        "Camera clock vs this computer (ppm)",
        col(&|c| {
            c.analysis.clock_drift.as_ref().map_or("–".into(), |d| {
                format!(
                    "{:+.1} ± {:.1} ({})",
                    d.ppm,
                    d.ppm_uncertainty,
                    if d.ppm >= 0.0 {
                        "camera fast"
                    } else {
                        "camera slow"
                    }
                )
            })
        }),
    );
    row(
        &mut s,
        "Arrival scatter after removing drift (ms)",
        col(&|c| {
            opt(
                c.analysis
                    .clock_drift
                    .as_ref()
                    .map(|d| d.arrival_scatter_ms),
                2,
            )
        }),
    );

    s.push_str("| **Key frames and data** |");
    s.push_str(&" |".repeat(cams.len()));
    s.push('\n');
    row(
        &mut s,
        "Key frames received",
        col(&|c| c.analysis.key_frames.count.to_string()),
    );
    row(
        &mut s,
        "Key-frame spacing (frames: average, min-max)",
        col(&|c| {
            c.analysis
                .key_frames
                .spacing_frames
                .as_ref()
                .map_or("–".into(), |k| {
                    format!("{:.1}, {:.0}-{:.0}", k.mean, k.min, k.max)
                })
        }),
    );
    row(
        &mut s,
        "Key-frame spacing (seconds, average)",
        col(&|c| {
            opt(
                c.analysis
                    .key_frames
                    .spacing_seconds
                    .as_ref()
                    .map(|k| k.mean),
                2,
            )
        }),
    );
    row(
        &mut s,
        "Data rate, average (Mbit/s)",
        col(&|c| format!("{:.2}", c.analysis.data_rate.average_mbps)),
    );
    row(
        &mut s,
        "Data rate, busiest second (Mbit/s)",
        col(&|c| format!("{:.2}", c.analysis.data_rate.peak_1s_mbps)),
    );
    row(
        &mut s,
        "Frame size, average / largest (kB)",
        col(&|c| {
            c.analysis
                .data_rate
                .frame_size_kb
                .as_ref()
                .map_or("–".into(), |f| format!("{:.1} / {:.1}", f.mean, f.max))
        }),
    );
    row(
        &mut s,
        "Stream settings changed mid-run",
        col(&|c| c.parameter_changes.to_string()),
    );
    row(
        &mut s,
        "Measured for (s)",
        col(&|c| format!("{:.1}", c.measured_for_s)),
    );
    s.push('\n');

    // Checks in full.
    s.push_str("## Requirements checked\n\n");
    for c in cams {
        s.push_str(&format!("### {} — {}\n\n", c.camera, c.verdict));
        s.push_str(&format!("Address: `{}`\n\n", c.address));
        s.push_str("| Requirement | Needed | Measured | Result |\n|---|---|---|---|\n");
        for k in &c.checks {
            row(
                &mut s,
                &k.name,
                [
                    k.required.clone(),
                    k.measured.clone(),
                    if k.pass {
                        "pass".into()
                    } else {
                        "**FAIL**".into()
                    },
                ],
            );
        }
        if let Some(i) = &c.stream {
            if !i.other_streams.is_empty() {
                s.push_str(&format!(
                    "\nThe camera also offers (not measured): {}.\n",
                    i.other_streams.join(", ")
                ));
            }
            if let Some(t) = &i.server_tool {
                s.push_str(&format!("\nCamera software reports itself as: {t}.\n"));
            }
        }
        s.push('\n');
    }

    // Process load.
    let p = &r.process;
    s.push_str("## Load on this computer\n\n");
    s.push_str(&format!(
        "camcheck itself used on average **{}%** of one processor core (busiest second {}%), and at most **{} MB** of memory, \
         while receiving {} stream(s). This computer has {} processor cores, so 100% is {:.1}% of the whole machine.\n\n",
        opt(p.cpu_percent_mean, 1),
        opt(p.cpu_percent_peak, 1),
        opt(p.memory_mb_peak, 1),
        cams.len(),
        p.cores,
        100.0 / p.cores as f64
    ));
    s.push_str(
        "This is only the cost of *receiving* the video. camcheck does not decode pictures. \
         GMN's software decodes every frame of every camera, which costs far more; use this number \
         as a floor, not as the answer to spec test T5.\n\n",
    );

    s.push_str(GLOSSARY);
    s
}

const GLOSSARY: &str = "## How to read this report

- **Camera frame rate** is worked out from the timestamps the camera puts on each frame,
  counting any missing frames as if they had arrived. It is what the camera is set to do.
  The requirement is checked against this number, rounded to two decimals.
- **Frames received per second here** is what actually arrived. It is lower than the camera
  frame rate when frames go missing.
- **Missing frames**: a gap between two camera timestamps that is about two (or more) normal
  gaps long means one (or more) frames never arrived. Ordinary jitter is never counted.
- **Lost network packets**: a frame is sent as many small network packets. With UDP, lost
  packets are counted here, and the frame they belonged to is usually thrown away, so it
  also shows up as a missing frame. With TCP the network resends them and this stays at 0.
- **Gap between frames, camera timestamps**: should be almost constant (40 ms at 25 fps).
  A wide spread means the camera itself is irregular.
- **Gap between frames, arrival here**: includes the network and this computer. A wide spread
  here but not in the camera timestamps means the delay is after the camera.
- **1% / 50% / 99%**: 1% of gaps were shorter than the first number, half shorter than the
  middle one, and 99% shorter than the last one.
- **Camera clock vs this computer**: parts per million (ppm). +100 ppm means the camera's clock
  gains 0.36 seconds per hour on this computer's clock. Runs shorter than a few minutes give
  a rough figure only; the ± value says how rough. The computer's own clock is assumed right.
- **Arrival scatter after removing drift**: how far individual frames arrive from where a
  steady clock would put them. A first look at timing quality for spec test T6.
- **Key frames** can be decoded on their own; the frames between them only record changes.
  Long spacing saves data; short spacing recovers faster after a lost frame.
- **Mbit/s** is millions of bits per second of video data (network overhead not included).
  A 1 Gbit/s network link carries roughly 900 Mbit/s of video in practice.
";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{analyse, tests::synthetic};

    fn info(w: u32, h: u32) -> StreamInfo {
        StreamInfo {
            codec: "H.264".into(),
            codec_detail: Some("avc1.640033".into()),
            width: Some(w),
            height: Some(h),
            declared_fps_in_stream: Some(25.0),
            declared_fps_in_description: None,
            server_tool: None,
            other_streams: vec!["audio/PCMA".into()],
        }
    }

    #[test]
    fn passing_camera() {
        let a = analyse(&synthetic(500, 25.0, 0.0, 50, &[], 0.0));
        let c = evaluate(
            &Thresholds::default(),
            Some(&info(3840, 2160)),
            &a,
            &EndReason::Completed,
            "ok",
        );
        assert!(c.iter().all(|k| k.pass), "{c:?}");
        assert_eq!(verdict(&c), "PASS");
    }

    #[test]
    fn each_requirement_can_fail() {
        let th = Thresholds::default();
        let a = analyse(&synthetic(500, 25.0, 0.0, 50, &[], 0.0));
        let c = evaluate(
            &th,
            Some(&info(1920, 1080)),
            &a,
            &EndReason::Completed,
            "ok",
        );
        assert!(!c[0].pass && c[1].pass && c[2].pass);
        let c = evaluate(&th, None, &a, &EndReason::Completed, "ok");
        assert!(!c[0].pass && c[0].measured.contains("unknown"));

        let slow = analyse(&synthetic(500, 20.0, 0.0, 50, &[], 0.0));
        let c = evaluate(
            &th,
            Some(&info(3840, 2160)),
            &slow,
            &EndReason::Completed,
            "ok",
        );
        assert!(!c[1].pass);

        let lossy = analyse(&synthetic(500, 25.0, 0.0, 50, &[100], 0.0));
        let c = evaluate(
            &th,
            Some(&info(3840, 2160)),
            &lossy,
            &EndReason::Completed,
            "ok",
        );
        assert!(!c[2].pass, "0.2% missing must fail the 0.1% limit");

        let c = evaluate(
            &th,
            Some(&info(3840, 2160)),
            &a,
            &EndReason::Stalled,
            "stalled",
        );
        assert!(!c[3].pass);
        assert_eq!(verdict(&c), "FAIL");

        let none = analyse(&[]);
        let c = evaluate(&th, None, &none, &EndReason::Error, "could not connect");
        assert!(c.iter().all(|k| !k.pass));
    }

    #[test]
    fn fps_rounding() {
        assert_eq!(round2(24.9999), 25.0);
        assert_eq!(round2(24.994), 24.99);
    }

    #[test]
    fn markdown_has_all_cameras_and_no_empty_cells() {
        let a = analyse(&synthetic(100, 25.0, 0.0, 25, &[], 0.0));
        let mk = |name: &str| CameraReport {
            kind: "camcheck_camera",
            t: "2026-11-26T03:14:15.926Z".into(),
            camera: name.into(),
            address: "rtsp://admin:REDACTED@10.0.0.1/s".into(),
            verdict: "PASS",
            checks: evaluate(
                &Thresholds::default(),
                Some(&info(3840, 2160)),
                &a,
                &EndReason::Completed,
                "ok",
            ),
            stream: Some(info(3840, 2160)),
            end: EndReason::Completed,
            end_message: "ok".into(),
            measured_for_s: 4.0,
            parameter_changes: 0,
            analysis: a.clone(),
        };
        let r = RunReport {
            kind: "camcheck_run",
            t: "2026-11-26T03:14:15.926Z".into(),
            t_end: "2026-11-26T03:14:20.000Z".into(),
            tool: "camcheck",
            version: "0.1.0",
            host: None,
            overall: "PASS",
            settings: Settings {
                duration_s: 4.0,
                warmup_s: 0.0,
                transport: TransportChoice::Tcp,
                thresholds: Thresholds::default(),
            },
            process: ProcessLoad {
                cpu_percent_mean: Some(1.0),
                cpu_percent_peak: Some(2.0),
                memory_mb_peak: Some(10.0),
                cores: 4,
                samples: 3,
            },
            cameras: vec![mk("C1"), mk("C2")],
        };
        let md = markdown(&r);
        assert!(md.contains("| | C1 | C2 |"));
        assert!(md.contains("**Overall result: PASS**"));
        // Every table row in the side-by-side table has the same number of cells.
        for line in md
            .lines()
            .filter(|l| l.starts_with("| ") && l.contains("Gap between"))
        {
            assert_eq!(line.matches(" | ").count(), 2, "{line}");
        }
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("\"type\":\"camcheck_run\""));
        assert!(json.contains("\"camera_fps\""));
    }
}
