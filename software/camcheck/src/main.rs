//! camcheck command line. See README.md.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use clap::{Args, Parser, Subcommand, ValueEnum};

use camcheck::capture::{CaptureOptions, EndReason, TransportChoice};
use camcheck::config::{Camera, build_camera_list, parse_camera_file};
use camcheck::report::Thresholds;
use camcheck::run::{self, MeasureRequest};
use camcheck::timefmt::parse_duration;

const ABOUT: &str = "Bench-test network (RTSP) camera boards.

camcheck connects to one or more cameras over the network, receives their video for a
while without decoding it, and reports what each camera really delivers: codec, picture
size, frame rate, missing frames, timing regularity, clock drift and data rate. Each
camera gets a PASS or FAIL against the requirements you set.

Typical use:
  camcheck probe   --url rtsp://admin:PASSWORD@192.168.1.11:554/stream1
  camcheck measure --url rtsp://admin:PASSWORD@192.168.1.11:554/stream1 --duration 5m
  camcheck measure --cameras cameras.txt --duration 10m --out bench-2026-12-01

Passwords in camera addresses are never written to the reports or the screen.

Exit status: 0 = every camera passed, 1 = at least one failed, 2 = could not run.";

#[derive(Parser)]
#[command(name = "camcheck", version, about = ABOUT, long_about = ABOUT)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Measure one or more camera streams and write a report (the main job).
    #[command(long_about = "Measure one or more camera streams and write a report.

All cameras are measured at the same time, so this also shows how this computer copes
with several streams. After a short warm-up (not counted), every frame's arrival time,
the camera's own timestamp, size and type are recorded for the chosen duration.

Two files are written to the output folder:
  report.md    the report to read (opens in any text editor or Markdown viewer)
  report.json  every number, for programs

Example, two cameras for ten minutes:
  camcheck measure --url C1=rtsp://admin:PASSWORD@192.168.1.11/stream1 \\
                   --url C2=rtsp://admin:PASSWORD@192.168.1.12/stream1 --duration 10m")]
    Measure(MeasureArgs),

    /// Quick look: which codec and picture size a camera sends (takes a few seconds).
    #[command(
        long_about = "Quick look at one or more cameras: connect, wait for the first
frame, and print the codec (H.264 or H.265), the picture size written in the stream, and
any frame rate the camera declares. Nothing is measured and no files are written."
    )]
    Probe(ProbeArgs),

    /// Not available yet: save one picture from a camera.
    #[command(
        long_about = "Not available yet: save one picture from each camera as a PNG file.

This needs a video decoder, which camcheck deliberately does not include yet. See the
section \"Pictures (snapshot)\" in README.md for what it would take."
    )]
    Snapshot(CameraArgs),
}

#[derive(Args, Clone)]
struct CameraArgs {
    /// Camera address, for example rtsp://admin:PASSWORD@192.168.1.11:554/stream1.
    /// Repeat for several cameras. Put a name in front to label it: C1=rtsp://...
    /// (unnamed cameras are called cam1, cam2, ...).
    #[arg(long = "url", value_name = "ADDRESS")]
    urls: Vec<String>,

    /// A text file listing cameras, one per line, as  C1 = rtsp://address
    /// (lines starting with # are ignored). Can be combined with --url.
    #[arg(long = "cameras", value_name = "FILE")]
    cameras: Option<PathBuf>,

    /// User name for cameras whose address does not contain one.
    #[arg(long, value_name = "NAME")]
    user: Option<String>,

    /// Password for cameras whose address does not contain one. Note: other users of
    /// this computer can see command-line options; a camera list file is more private.
    #[arg(long, value_name = "PASSWORD")]
    password: Option<String>,

    /// How the video travels: tcp (inside the camera connection; reliable, the usual
    /// choice) or udp (separate packets; shows real network packet loss).
    #[arg(long, value_enum, default_value_t = TransportArg::Tcp)]
    transport: TransportArg,

    /// Give up on a camera that does not answer within this time (e.g. 10s).
    #[arg(long, value_name = "TIME", default_value = "10s", value_parser = parse_duration)]
    connect_timeout: Duration,
}

#[derive(Args)]
struct ProbeArgs {
    #[command(flatten)]
    cameras: CameraArgs,

    /// Also print one JSON line per camera to the screen (standard output).
    #[arg(long)]
    jsonl: bool,
}

#[derive(Args)]
struct MeasureArgs {
    #[command(flatten)]
    cameras: CameraArgs,

    /// How long to measure each camera: 60, 90s, 5m, 1h. Clock drift needs several
    /// minutes to be meaningful.
    #[arg(long, value_name = "TIME", default_value = "60s", value_parser = parse_duration)]
    duration: Duration,

    /// Time after the stream starts that is not counted (cameras often send a burst at
    /// the start).
    #[arg(long, value_name = "TIME", default_value = "2s", value_parser = parse_duration)]
    warmup: Duration,

    /// Folder for report.md and report.json (created if needed). Default: a new folder
    /// named camcheck-report-<date and time> in the current folder.
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,

    /// Also print one JSON line per camera to the screen (standard output), for programs.
    #[arg(long)]
    jsonl: bool,

    /// Also write frames-<camera>.csv: one row per frame with its timestamps and size.
    #[arg(long)]
    frames_csv: bool,

    /// Requirement: smallest acceptable picture size, width x height.
    #[arg(long, value_name = "WxH", default_value = "3840x2160", value_parser = parse_resolution)]
    min_resolution: (u32, u32),

    /// Requirement: lowest acceptable frame rate (frames per second).
    #[arg(long, value_name = "FPS", default_value_t = 25.0, value_parser = parse_positive)]
    min_fps: f64,

    /// Requirement: largest acceptable share of missing frames, in percent.
    #[arg(long, value_name = "PERCENT", default_value_t = 0.1, value_parser = parse_percent)]
    max_missing_percent: f64,

    /// Stop measuring a camera if no video arrives for this long.
    #[arg(long, value_name = "TIME", default_value = "5s", value_parser = parse_duration)]
    stall_timeout: Duration,
}

#[derive(Clone, Copy, ValueEnum)]
enum TransportArg {
    Tcp,
    Udp,
}

fn parse_resolution(s: &str) -> Result<(u32, u32), String> {
    let bad = || format!("{s:?} is not a picture size; write it as width x height, e.g. 3840x2160");
    let lower = s.to_ascii_lowercase().replace(' ', "");
    let (w, h) = lower.split_once(['x', '*']).ok_or_else(bad)?;
    let w: u32 = w.parse().map_err(|_| bad())?;
    let h: u32 = h.parse().map_err(|_| bad())?;
    Ok((w, h))
}

fn parse_positive(s: &str) -> Result<f64, String> {
    match s.trim().parse::<f64>() {
        Ok(v) if v.is_finite() && v > 0.0 => Ok(v),
        _ => Err(format!(
            "{s:?} should be a number greater than zero, e.g. 25"
        )),
    }
}

fn parse_percent(s: &str) -> Result<f64, String> {
    match s.trim().trim_end_matches('%').parse::<f64>() {
        Ok(v) if v.is_finite() && (0.0..=100.0).contains(&v) => Ok(v),
        _ => Err(format!(
            "{s:?} should be a percentage from 0 to 100, e.g. 0.1"
        )),
    }
}

fn load_cameras(a: &CameraArgs) -> Result<Vec<Camera>, String> {
    let file_entries = match &a.cameras {
        Some(path) => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("cannot read the camera list {}: {e}", path.display()))?;
            parse_camera_file(&text, &path.display().to_string())?
        }
        None => Vec::new(),
    };
    build_camera_list(file_entries, &a.urls)
}

fn capture_options(a: &CameraArgs) -> CaptureOptions {
    CaptureOptions {
        duration: Duration::from_secs(60),
        warmup: Duration::from_secs(2),
        transport: match a.transport {
            TransportArg::Tcp => TransportChoice::Tcp,
            TransportArg::Udp => TransportChoice::Udp,
        },
        connect_timeout: a.connect_timeout,
        stall_timeout: Duration::from_secs(5),
        first_frame_only: false,
        default_username: a.user.clone(),
        default_password: a.password.clone(),
    }
}

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("cannot start: {e}"))
}

fn measure(args: MeasureArgs) -> Result<ExitCode, String> {
    let cameras = load_cameras(&args.cameras)?;
    if args.duration < Duration::from_secs(1) {
        return Err("--duration must be at least 1 second".into());
    }
    let mut opts = capture_options(&args.cameras);
    opts.duration = args.duration;
    opts.warmup = args.warmup;
    opts.stall_timeout = args.stall_timeout.max(Duration::from_millis(500));
    let req = MeasureRequest {
        cameras,
        capture: opts,
        thresholds: Thresholds {
            min_width: args.min_resolution.0,
            min_height: args.min_resolution.1,
            min_fps: args.min_fps,
            max_missing_percent: args.max_missing_percent,
        },
        out_dir: args.out,
        jsonl: args.jsonl,
        frames_csv: args.frames_csv,
    };
    eprintln!(
        "camcheck: measuring {} camera(s) for {:.0} s (plus {:.0} s warm-up). Ctrl-C stops early and still writes the report.",
        req.cameras.len(),
        req.capture.duration.as_secs_f64(),
        req.capture.warmup.as_secs_f64()
    );
    let outcome = runtime()?.block_on(run::measure(req))?;
    let text = run::summary_text(&outcome);
    // With --jsonl, standard output is kept for the JSON lines only.
    if args.jsonl {
        eprint!("{text}");
    } else {
        print!("{text}");
    }
    Ok(if outcome.report.overall == "PASS" {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn probe(args: ProbeArgs) -> Result<ExitCode, String> {
    let cameras = load_cameras(&args.cameras)?;
    let opts = capture_options(&args.cameras);
    let results = runtime()?.block_on(run::probe(&cameras, &opts));
    let mut all_ok = true;
    for (cam, (name, r)) in cameras.iter().zip(&results) {
        let ok = r.end == EndReason::Completed;
        all_ok &= ok;
        let line = match (&r.info, ok) {
            (Some(i), true) => format!(
                "{name}: {} {}  stream says {} fps, description says {} fps",
                match &i.codec_detail {
                    Some(d) => format!("{} ({d})", i.codec),
                    None => i.codec.clone(),
                },
                match (i.width, i.height) {
                    (Some(w), Some(h)) => format!("{w}x{h}"),
                    _ => "size unknown".into(),
                },
                i.declared_fps_in_stream
                    .map_or("no frame rate".into(), |f| format!("{f:.2}")),
                i.declared_fps_in_description
                    .map_or("no frame rate".into(), |f| format!("{f:.2}")),
            ),
            _ => format!("{name}: FAILED - {}", r.end_message),
        };
        if args.jsonl {
            eprintln!("{line}");
            let rec = serde_json::json!({
                "type": "camcheck_probe",
                "t": camcheck::timefmt::iso_utc(jiff::Timestamp::now()),
                "camera": name,
                "address": run::redactor_for(&cameras, &opts).clean(&cam.address.display()),
                "ok": ok,
                "message": r.end_message,
                "stream": r.info,
            });
            println!("{rec}");
        } else {
            println!("{line}");
        }
    }
    Ok(if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn main() -> ExitCode {
    // A bug in camcheck should still end with a plain message, not a crash dump.
    std::panic::set_hook(Box::new(|info| {
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        let msg = camcheck::redact::strip_userinfo_passwords(&msg);
        eprintln!(
            "camcheck: internal error ({msg}). Please report this, with the command you ran."
        );
    }));

    let cli = Cli::parse();
    let result = match cli.command {
        Command::Measure(a) => measure(a),
        Command::Probe(a) => probe(a),
        Command::Snapshot(_) => Err(
            "the snapshot command is not available in this version: it needs a video decoder. See README.md, section \"Pictures (snapshot)\".".into(),
        ),
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!(
                "camcheck: error: {}",
                camcheck::redact::strip_userinfo_passwords(&e)
            );
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_is_well_formed() {
        Cli::command().debug_assert();
    }

    #[test]
    fn argument_parsers() {
        assert_eq!(parse_resolution("3840x2160").unwrap(), (3840, 2160));
        assert_eq!(parse_resolution("1920 X 1080").unwrap(), (1920, 1080));
        assert!(parse_resolution("4k").is_err());
        assert!(parse_positive("0").is_err());
        assert!(parse_positive("nan").is_err());
        assert_eq!(parse_percent("0.5%").unwrap(), 0.5);
        assert!(parse_percent("150").is_err());
    }
}
