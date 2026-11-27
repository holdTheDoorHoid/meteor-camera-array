//! Running a measurement over several cameras at once and writing the results.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use tokio::sync::watch;

use crate::analysis::{self, FrameRecord};
use crate::capture::{self, CaptureOptions, CaptureResult};
use crate::config::Camera;
use crate::procstat::Sampler;
use crate::redact::Redactor;
use crate::report::{self, CameraReport, RunReport, Settings, Thresholds};
use crate::timefmt;

pub struct MeasureRequest {
    pub cameras: Vec<Camera>,
    pub capture: CaptureOptions,
    pub thresholds: Thresholds,
    pub out_dir: Option<PathBuf>,
    pub jsonl: bool,
    pub frames_csv: bool,
}

/// What the caller needs to choose an exit code and print a summary.
pub struct MeasureOutcome {
    pub report: RunReport,
    pub out_dir: PathBuf,
}

/// A redactor that knows every password in play.
pub fn redactor_for(cameras: &[Camera], opts: &CaptureOptions) -> Redactor {
    let mut r = Redactor::new();
    for c in cameras {
        if let Some(p) = &c.address.password {
            r.add_secret(p);
        }
    }
    if let Some(p) = &opts.default_password {
        r.add_secret(p);
    }
    r
}

fn stop_on_ctrl_c() -> watch::Receiver<bool> {
    let (tx, rx) = watch::channel(false);
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            eprintln!("camcheck: Ctrl-C pressed, stopping and writing the report...");
            let _ = tx.send(true);
        }
        // Keep the sender alive so receivers do not see a closed channel.
        std::future::pending::<()>().await;
    });
    rx
}

async fn capture_all(
    cameras: &[Camera],
    opts: &CaptureOptions,
    t0: Instant,
    redactor: &Redactor,
    progress: bool,
) -> Vec<CaptureResult> {
    let stop = stop_on_ctrl_c();
    let counters: Vec<Arc<AtomicU64>> = cameras
        .iter()
        .map(|_| Arc::new(AtomicU64::new(0)))
        .collect();

    let progress_task = progress.then(|| {
        let names: Vec<String> = cameras.iter().map(|c| c.name.clone()).collect();
        let counters = counters.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(10));
            tick.tick().await;
            loop {
                tick.tick().await;
                let parts: Vec<String> = names
                    .iter()
                    .zip(&counters)
                    .map(|(n, c)| format!("{n} {} frames", c.load(Ordering::Relaxed)))
                    .collect();
                eprintln!(
                    "[{:>5.0} s] {}",
                    t0.elapsed().as_secs_f64(),
                    parts.join(", ")
                );
            }
        })
    });

    let futs = cameras.iter().zip(&counters).map(|(cam, counter)| {
        let name = cam.name.clone();
        capture::capture(
            cam,
            opts,
            t0,
            stop.clone(),
            counter.clone(),
            redactor,
            move |m| eprintln!("[{name}] {}", redactor.clean(m)),
        )
    });
    let results = futures::future::join_all(futs).await;
    if let Some(t) = progress_task {
        t.abort();
    }
    results
}

/// Measure every camera at once, write the report files, and return the run report.
pub async fn measure(req: MeasureRequest) -> Result<MeasureOutcome, String> {
    let redactor = redactor_for(&req.cameras, &req.capture);
    let start_utc = jiff::Timestamp::now();
    let t0 = Instant::now();

    let out_dir = req.out_dir.clone().unwrap_or_else(|| {
        PathBuf::from(format!(
            "camcheck-report-{}",
            timefmt::compact_utc(start_utc)
        ))
    });
    // Make the folder first, so a bad folder is reported before a long run, not after.
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("cannot create the report folder {}: {e}", out_dir.display()))?;

    // Sample this process's processor and memory use once a second during the run.
    let (sampler_stop_tx, mut sampler_stop_rx) = watch::channel(false);
    let sampler_task = tokio::spawn(async move {
        let mut s = Sampler::new();
        let mut tick = tokio::time::interval(Duration::from_secs(1));
        loop {
            tokio::select! {
                _ = tick.tick() => s.sample(),
                _ = sampler_stop_rx.changed() => break,
            }
        }
        s.finish()
    });

    let progress = req.capture.duration >= Duration::from_secs(20);
    let results = capture_all(&req.cameras, &req.capture, t0, &redactor, progress).await;

    let _ = sampler_stop_tx.send(true);
    let process = sampler_task
        .await
        .map_err(|_| "internal error while measuring processor use".to_string())?;
    let end_utc = jiff::Timestamp::now();

    let mut cams = Vec::new();
    for (cam, res) in req.cameras.iter().zip(&results) {
        let a = analysis::analyse(&res.frames);
        let checks = report::evaluate(
            &req.thresholds,
            res.info.as_ref(),
            &a,
            &res.end,
            &res.end_message,
        );
        let first_arrival = res.frames.first().map_or(0.0, |f| f.arrival_s);
        cams.push(CameraReport {
            kind: "camcheck_camera",
            t: timefmt::iso_utc(timefmt::add_seconds(start_utc, first_arrival)),
            camera: cam.name.clone(),
            address: redactor.clean(&cam.address.display()),
            verdict: report::verdict(&checks),
            checks,
            stream: res.info.clone(),
            end: res.end.clone(),
            end_message: redactor.clean(&res.end_message),
            measured_for_s: res.measured_for_s,
            parameter_changes: res.parameter_changes,
            analysis: a,
        });
    }
    let overall = if cams.iter().all(|c| c.verdict == "PASS") {
        "PASS"
    } else {
        "FAIL"
    };
    let run = RunReport {
        kind: "camcheck_run",
        t: timefmt::iso_utc(start_utc),
        t_end: timefmt::iso_utc(end_utc),
        tool: "camcheck",
        version: env!("CARGO_PKG_VERSION"),
        host: std::fs::read_to_string("/proc/sys/kernel/hostname")
            .ok()
            .map(|h| h.trim().to_string())
            .filter(|h| !h.is_empty()),
        overall,
        settings: Settings {
            duration_s: req.capture.duration.as_secs_f64(),
            warmup_s: req.capture.warmup.as_secs_f64(),
            transport: req.capture.transport,
            thresholds: req.thresholds.clone(),
        },
        process,
        cameras: cams,
    };

    // Write the files. Everything goes through the redactor one last time.
    let md = redactor.clean(&report::markdown(&run));
    write_file(&out_dir.join("report.md"), md.as_bytes())?;
    let json = serde_json::to_string_pretty(&run)
        .map_err(|e| format!("internal error building the JSON report: {e}"))?;
    write_file(
        &out_dir.join("report.json"),
        redactor.clean(&json).as_bytes(),
    )?;
    if req.frames_csv {
        for (cam, res) in req.cameras.iter().zip(&results) {
            let path = out_dir.join(format!("frames-{}.csv", cam.name));
            write_file(&path, frames_csv(&res.frames, start_utc).as_bytes())?;
        }
    }
    if req.jsonl {
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        for c in &run.cameras {
            let line = serde_json::to_string(c)
                .map_err(|e| format!("internal error building a JSON line: {e}"))?;
            writeln!(lock, "{}", redactor.clean(&line))
                .map_err(|e| format!("cannot write to standard output: {e}"))?;
        }
    }
    Ok(MeasureOutcome {
        report: run,
        out_dir,
    })
}

fn write_file(path: &Path, data: &[u8]) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// One row per received frame, for anyone who wants to plot or re-analyse the timing.
pub fn frames_csv(frames: &[FrameRecord], start_utc: jiff::Timestamp) -> String {
    let mut s = String::from(
        "frame,rtp_timestamp,camera_time_s,arrival_utc,arrival_s,bytes,key_frame,lost_packets_before\n",
    );
    let first = frames.first().map(|f| f.rtp_ts).unwrap_or(0);
    for (i, f) in frames.iter().enumerate() {
        s.push_str(&format!(
            "{},{},{:.6},{},{:.6},{},{},{}\n",
            i,
            f.rtp_ts,
            (f.rtp_ts - first) as f64 / f.clock_rate.max(1) as f64,
            timefmt::iso_utc(timefmt::add_seconds(start_utc, f.arrival_s)),
            f.arrival_s,
            f.bytes,
            u8::from(f.key),
            f.lost_packets
        ));
    }
    s
}

/// `probe`: connect, wait for the first frame, report what the stream is.
pub async fn probe(cameras: &[Camera], opts: &CaptureOptions) -> Vec<(String, CaptureResult)> {
    let redactor = redactor_for(cameras, opts);
    let mut o = opts.clone();
    o.first_frame_only = true;
    o.warmup = Duration::ZERO;
    let t0 = Instant::now();
    let results = capture_all(cameras, &o, t0, &redactor, false).await;
    cameras
        .iter()
        .map(|c| c.name.clone())
        .zip(results)
        .collect()
}

/// Human summary printed at the end of `measure`.
pub fn summary_text(o: &MeasureOutcome) -> String {
    let mut s = String::new();
    for c in &o.report.cameras {
        let info = c.stream.as_ref();
        s.push_str(&format!(
            "{:<6} {}  {} {}  camera {} fps, received {} fps, missing {:.3}%, avg {:.1} Mbit/s\n",
            c.camera,
            c.verdict,
            info.map_or("?".into(), |i| i.codec.clone()),
            match info {
                Some(i) if i.width.is_some() =>
                    format!("{}x{}", i.width.unwrap_or(0), i.height.unwrap_or(0)),
                _ => "?x?".into(),
            },
            c.analysis
                .camera_fps
                .map_or("?".into(), |f| format!("{f:.2}")),
            c.analysis
                .received_fps
                .map_or("?".into(), |f| format!("{f:.2}")),
            c.analysis.missing_percent,
            c.analysis.data_rate.average_mbps,
        ));
        for k in c.checks.iter().filter(|k| !k.pass) {
            s.push_str(&format!(
                "         - {}: {} (needs {})\n",
                k.name, k.measured, k.required
            ));
        }
    }
    let p = &o.report.process;
    s.push_str(&format!(
        "camcheck used {}% of one core on average, {} MB of memory at most.\n",
        p.cpu_percent_mean.map_or("?".into(), |v| format!("{v:.1}")),
        p.memory_mb_peak.map_or("?".into(), |v| format!("{v:.0}")),
    ));
    s.push_str(&format!(
        "Overall: {}. Report: {}\n",
        o.report.overall,
        o.out_dir.join("report.md").display()
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::tests::synthetic;

    #[test]
    fn csv_rows() {
        let f = synthetic(3, 25.0, 0.0, 2, &[], 0.0);
        let t: jiff::Timestamp = "2026-11-26T00:00:00Z".parse().unwrap();
        let csv = frames_csv(&f, t);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 4);
        assert_eq!(
            lines[1],
            "0,1000000,0.000000,2026-11-26T00:00:10.000Z,10.000000,200000,1,0"
        );
        assert!(lines[2].starts_with("1,1003600,0.040000,2026-11-26T00:00:10.040Z"));
    }
}
