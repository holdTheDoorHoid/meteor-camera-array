use clap::{Args, Parser, Subcommand};
use std::io::{BufReader, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use timelight::estimate::{estimate, Settings};
use timelight::extract::{from_png_dir, from_raw, read_stamps, Rect};
use timelight::report;
use timelight::series::{read_series, write_series};
use timelight::rmssim::{write_station, SimSession, StationSim};
use timelight::sim::{run_trials, simulate, SimParams};
use timelight::station::{self, run_station, StationArgs};
use timelight::video::{demux_mkv, measure, read_annexb_file, DecoderChoice, LumaRange};

/// Measure how far a camera's frame timestamps are from the true time each
/// frame was exposed, using an LED in the picture that the GPS switches on at
/// the start of every second.
///
/// With GMN's station software (RMS), one command does everything:
///
///   timelight rms STATION_FOLDER --light ... --background ... --pulse-ms 100 --gamma 1
///
/// It reads RMS's saved raw video and frame-time (FT) files, splits them into
/// capture sessions, and gives one result per session.
///
/// Otherwise:
///
///   1. timelight extract ...   turn decoded frames into a brightness list
///
///   2. timelight estimate ...  work out the timing offset from that list
///
/// To try it without a camera:  timelight simulate-rms --out demo  then
/// timelight rms demo --light 80,0,160,6 --background 80,40,160,6 --pulse-ms 100 --exposure-ms 40 --gamma 1
#[derive(Parser)]
#[command(name = "timelight", version, about, long_about, max_term_width = 100)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Make a pretend recording (a CSV brightness list) with known true timing, for testing.
    Simulate(SimulateArgs),
    /// Work out the timing offset from a brightness list (CSV) and write the result.
    Estimate(EstimateArgs),
    /// Turn already-decoded video frames into a brightness list (CSV).
    Extract(ExtractArgs),
    /// Simulate many recordings and report how precise the estimate is. Use it to plan recording length and LED brightness.
    Trial(TrialArgs),
    /// Measure the offset of an RMS station from its saved raw video and FT files, one result per capture session.
    Rms(RmsArgs),
    /// Write a pretend RMS station folder (FT files and raw video) with known offsets, for trying out `rms`.
    SimulateRms(SimRmsArgs),
    /// Report what kind of H.264 a video file holds, whether the built-in decoder can read it, and how fast.
    Probe(ProbeArgs),
    /// Measure how fast the built-in decoder handles a picture size (default 4K) on this computer.
    DecodeSpeed(DecodeSpeedArgs),
    /// Decode a Matroska H.264 file with the built-in decoder and write raw 8-bit greyscale frames (the luma codes) to standard output.
    Decode(DecodeArgs),
    /// Study the timing light as a large out-of-focus glow: faintest workable brightness per size, cost to RMS's detection, alternatives. Writes CSV tables, tables.md and PNGs.
    GlowStudy(GlowStudyArgs),
}

#[derive(Args)]
struct GlowStudyArgs {
    /// Folder to write the tables and pictures into (created if missing).
    #[arg(long, default_value = "runs/glow-study")]
    out: PathBuf,
    /// Fewer simulated runs per point: a rough look in about a minute.
    #[arg(long)]
    quick: bool,
    /// Leave out the video-compression check.
    #[arg(long)]
    skip_compression: bool,
    /// Run only these of the slow parts (comma-separated: precision, faintest, sensitivity, compression); the rest always runs.
    #[arg(long, value_delimiter = ',')]
    only: Option<Vec<String>>,
}

#[derive(Args)]
struct DecodeArgs {
    /// The .mkv file.
    file: PathBuf,
}

#[derive(Args)]
struct RmsArgs {
    /// The station's data folder (RMS data_dir/<station>), or any folders holding its TimeFiles and VideoFiles. Searched recursively.
    #[arg(required = true)]
    folders: Vec<PathBuf>,
    /// Station code, if the folders hold more than one station's files.
    #[arg(long)]
    station: Option<String>,
    /// Only use frames from this UTC time on (ISO 8601 or seconds since 1970).
    #[arg(long)]
    from: Option<String>,
    /// Only use frames up to this UTC time.
    #[arg(long)]
    to: Option<String>,
    /// The timing light's glow near the TOP edge: left,top,width,height in pixels. Best a short, wide strip (a few rows) on the glow.
    #[arg(long)]
    light: String,
    /// A background rectangle near the light but not lit by it: left,top,width,height.
    #[arg(long)]
    background: Option<String>,
    /// Optional second light near the BOTTOM edge (same pulse): measures the sensor's readout time.
    #[arg(long)]
    light2: Option<String>,
    /// Background rectangle for the second light.
    #[arg(long)]
    background2: Option<String>,
    /// Your current RMS camera_latency setting in seconds (from .config), so the new value can be printed.
    #[arg(long, allow_hyphen_values = true)]
    current_camera_latency: Option<f64>,
    /// A gap in RMS's frame times longer than this (seconds) starts a new session.
    #[arg(long, default_value_t = 1.0)]
    max_gap_s: f64,
    /// Decode with an external program instead of the built-in decoder. {} is replaced by the video file; it must write
    /// raw 8-bit greyscale frames (the luma codes unchanged) to standard output, e.g.
    /// "ffmpeg -v error -i {} -map 0:v:0 -fps_mode passthrough -vf extractplanes=y -f rawvideo -pix_fmt gray -"
    #[arg(long)]
    decoder_cmd: Option<String>,
    /// How luma codes map to brightness: auto (from the stream), full (0-255) or limited (16-235).
    #[arg(long, default_value = "auto")]
    luma_range: String,
    /// Also write each session's brightness list (CSV) into this folder, for `estimate`.
    #[arg(long)]
    series_dir: Option<PathBuf>,
    #[command(flatten)]
    est: EstArgs,
    /// Add one result record (JSON line, type cam_time_offset) per session to this file.
    #[arg(long)]
    record: Option<PathBuf>,
}

#[derive(Args)]
struct SimRmsArgs {
    /// Folder to write the pretend station into (TimeFiles/ and VideoFiles/ are created inside).
    #[arg(long, short)]
    out: PathBuf,
    /// Station code.
    #[arg(long, default_value = "XX0001")]
    station: String,
    /// True offset of each session in milliseconds, comma separated (positive = RMS times late).
    #[arg(long, default_value = "35,52,44", allow_hyphen_values = true)]
    offsets_ms: String,
    /// Length of each session in seconds, comma separated (same count as --offsets-ms).
    #[arg(long, default_value = "60,40,3")]
    durations_s: String,
    /// Sensor readout time in milliseconds (0 = global shutter).
    #[arg(long, default_value_t = 0.0)]
    readout_ms: f64,
    /// Put a second light at the bottom edge (rows 172-177 of 180).
    #[arg(long)]
    light2: bool,
    /// The camera's gamma (1 = linear).
    #[arg(long, default_value_t = 1.0)]
    gamma: f64,
    /// Seed for the random numbers.
    #[arg(long, default_value_t = 1)]
    seed: u64,
}

#[derive(Args)]
struct ProbeArgs {
    /// A Matroska (.mkv) video, or a raw H.264 stream (.h264/.264).
    file: PathBuf,
    /// Frame rate for raw H.264 files (they carry no timestamps).
    #[arg(long, default_value_t = 25.0)]
    fps: f64,
    /// Only describe the stream; do not decode it.
    #[arg(long)]
    no_decode: bool,
}

#[derive(Args)]
struct DecodeSpeedArgs {
    #[arg(long, default_value_t = 3840)]
    width: usize,
    #[arg(long, default_value_t = 2160)]
    height: usize,
    /// Number of frames to encode and then decode.
    #[arg(long, default_value_t = 50)]
    frames: usize,
    /// Pixel noise of the test picture (standard deviation).
    #[arg(long, default_value_t = 4.0)]
    noise: f64,
    /// Target bit rate of the test stream in Mbit/s (4K security cameras typically send 4 to 16).
    #[arg(long, default_value_t = 8.0)]
    mbps: f64,
}

/// The true conditions of a pretend recording.
#[derive(Args, Clone)]
struct SimArgs {
    /// Frames per second.
    #[arg(long, default_value_t = 25.0)]
    fps: f64,
    /// Exposure time in milliseconds. Leave out for "the whole frame" (40 ms at 25 fps).
    #[arg(long)]
    exposure_ms: Option<f64>,
    /// Sensor readout time, top row to bottom row, in milliseconds (0 = global shutter).
    #[arg(long, default_value_t = 0.0)]
    readout_ms: f64,
    /// Row of the LED patch (0 = top row).
    #[arg(long, default_value_t = 0.0)]
    patch_row: f64,
    /// Picture height in rows.
    #[arg(long, default_value_t = 2160.0)]
    rows: f64,
    /// How long the LED stays on each second, in milliseconds.
    #[arg(long, default_value_t = 100.0)]
    pulse_ms: f64,
    /// The true offset in milliseconds (positive = timestamps are late).
    #[arg(long, default_value_t = 120.0, allow_hyphen_values = true)]
    offset_ms: f64,
    /// How fast the offset changes, in milliseconds per minute.
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
    offset_trend_ms_per_min: f64,
    /// A sudden jump in the offset, in milliseconds (with --jump-at-s).
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
    jump_ms: f64,
    /// When the jump happens, in seconds from the start.
    #[arg(long, default_value_t = 0.0)]
    jump_at_s: f64,
    /// Camera clock error against GPS, parts per million (positive = fast).
    #[arg(long, default_value_t = 30.0, allow_hyphen_values = true)]
    drift_ppm: f64,
    /// Random scatter of each recorded timestamp, milliseconds (standard deviation).
    #[arg(long, default_value_t = 2.0)]
    jitter_ms: f64,
    /// Random noise on the patch brightness (standard deviation, brightness units).
    #[arg(long, default_value_t = 3.0)]
    noise: f64,
    /// Random noise on the background (reference) patch brightness.
    #[arg(long, default_value_t = 1.0)]
    ref_noise: f64,
    /// Background brightness (sky and glow), 0-255.
    #[arg(long, default_value_t = 20.0)]
    background: f64,
    /// Slow up-and-down change of the background (amplitude), e.g. passing cloud.
    #[arg(long, default_value_t = 0.0)]
    background_wander: f64,
    /// Brightness the LED adds when it is on for a whole exposure.
    #[arg(long, default_value_t = 150.0)]
    led: f64,
    /// Brightest value a pixel can record.
    #[arg(long, default_value_t = 255.0)]
    saturation: f64,
    /// Fraction of frames that go missing (0.01 = 1%).
    #[arg(long, default_value_t = 0.01)]
    drop: f64,
    /// Length of the recording in seconds.
    #[arg(long, default_value_t = 60.0)]
    duration_s: f64,
    /// Where in the second the first exposure starts, milliseconds (default: random from the seed).
    #[arg(long)]
    start_phase_ms: Option<f64>,
    /// Seed for the random numbers: the same seed always gives the same recording.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Include the camera's frame counter as a "frame" column (as if the recording kept it).
    #[arg(long)]
    frame_numbers: bool,
}

impl SimArgs {
    fn params(&self) -> SimParams {
        SimParams {
            fps: self.fps,
            exposure: self.exposure_ms.map(|v| v / 1e3),
            readout: self.readout_ms / 1e3,
            patch_row: self.patch_row,
            rows: self.rows,
            reference_row: 0.0,
            pulse: self.pulse_ms / 1e3,
            offset: self.offset_ms / 1e3,
            offset_trend: self.offset_trend_ms_per_min / 60e3,
            jump: self.jump_ms / 1e3,
            jump_at: self.jump_at_s,
            drift_ppm: self.drift_ppm,
            jitter: self.jitter_ms / 1e3,
            noise: self.noise,
            ref_noise: self.ref_noise,
            background: self.background,
            background_wander: self.background_wander,
            led: self.led,
            saturation: self.saturation,
            drop_prob: self.drop,
            duration: self.duration_s,
            start_phase: self.start_phase_ms.map(|v| v / 1e3),
            start_epoch: 1_800_000_000,
            seed: self.seed,
            frame_numbers: self.frame_numbers,
            glow: None,
        }
    }
}

#[derive(Args)]
struct SimulateArgs {
    #[command(flatten)]
    sim: SimArgs,
    /// Where to write the CSV (default: print it).
    #[arg(long, short)]
    out: Option<PathBuf>,
}

/// What you know about the camera and the light.
#[derive(Args, Clone)]
struct EstArgs {
    /// Camera name for the record (C1-C5, F1).
    #[arg(long, default_value = "C1")]
    camera: String,
    /// Nominal frames per second, if known (a check only).
    #[arg(long)]
    fps: Option<f64>,
    /// Exposure time in milliseconds, if known. Otherwise it is measured.
    #[arg(long)]
    exposure_ms: Option<f64>,
    /// LED pulse length in milliseconds, if known (measure it on the GPS pulse line). Otherwise it is measured.
    #[arg(long)]
    pulse_ms: Option<f64>,
    /// Sensor readout time, top row to bottom row, in milliseconds, if known (0 = global shutter).
    /// Not given: 0 is assumed and the report says what that means.
    #[arg(long)]
    readout_ms: Option<f64>,
    /// Row of the centre of the LED patch (0 = top row). `extract` prints it. (rms: taken from --light.)
    #[arg(long)]
    patch_row: Option<f64>,
    /// Picture height in rows (default 2160). (rms: taken from the video.)
    #[arg(long)]
    rows: Option<f64>,
    /// Row the reported offset refers to. interfaces.md 0.2: the top row (0), the row whose time
    /// RMS takes as a frame's time. (rms: always 0.)
    #[arg(long, default_value_t = 0.0)]
    reference_row: f64,
    /// Brightest value a pixel can record (frames at this value are treated as clipped).
    #[arg(long, default_value_t = 255.0)]
    saturation: f64,
    /// Ignore the background (reference) patch even if it is in the file.
    #[arg(long)]
    no_background: bool,
    /// Smallest offset you consider possible, in milliseconds.
    #[arg(long, default_value_t = -500.0, allow_hyphen_values = true)]
    offset_min_ms: f64,
    /// Largest offset you consider possible, in milliseconds (at most 1000 ms above the smallest).
    #[arg(long, default_value_t = 500.0, allow_hyphen_values = true)]
    offset_max_ms: f64,
    /// Report "undetermined" when the uncertainty would be larger than this, milliseconds.
    #[arg(long, default_value_t = 10.0)]
    max_uncertainty_ms: f64,
    /// How closely the recording computer's clock rate matches GPS, parts per million.
    #[arg(long, default_value_t = 20.0)]
    rate_prior_ppm: f64,
    /// REQUIRED for a result: the camera's brightness response (gamma). 1 = linear (gamma off).
    /// If the camera applies gamma and you cannot turn it off, give the measured value (e.g. 2.2).
    /// Left out, the fit runs as if linear but no offset is given (status
    /// brightness_response_unknown), because a wrong response biases the result by milliseconds.
    #[arg(long)]
    gamma: Option<f64>,
    /// Allowance for brightness errors from video compression, as a fraction of the light's full
    /// brightness; adds fraction x exposure to the uncertainty. Default 0 for `estimate`
    /// (it cannot tell whether its input was compressed) and 0.003 for `rms` (H.264 video).
    #[arg(long)]
    compression_allowance: Option<f64>,
}

impl EstArgs {
    fn settings(&self) -> Settings {
        Settings {
            fps: self.fps,
            exposure: self.exposure_ms.map(|v| v / 1e3),
            pulse: self.pulse_ms.map(|v| v / 1e3),
            readout: self.readout_ms.unwrap_or(0.0) / 1e3,
            patch_row: self.patch_row.unwrap_or(0.0),
            rows: self.rows.unwrap_or(2160.0),
            reference_row: self.reference_row,
            saturation: self.saturation,
            floor: 0.0,
            use_background: !self.no_background,
            offset_min: self.offset_min_ms / 1e3,
            offset_max: self.offset_max_ms / 1e3,
            max_uncertainty: self.max_uncertainty_ms / 1e3,
            rate_prior_ppm: self.rate_prior_ppm,
            gamma: self.gamma.unwrap_or(1.0),
            response_known: self.gamma.is_some(),
            systematic_fraction: self.compression_allowance.unwrap_or(0.0),
            row_profile: Vec::new(),
        }
    }
}

#[derive(Args)]
struct EstimateArgs {
    /// The brightness list (CSV with columns t, patch, and optionally background and frame). Use - for standard input.
    input: PathBuf,
    #[command(flatten)]
    est: EstArgs,
    /// Add the result record (one JSON line, type cam_time_offset) to this file.
    #[arg(long)]
    record: Option<PathBuf>,
    /// Print only the JSON record, not the plain-language report.
    #[arg(long)]
    json_only: bool,
}

#[derive(Args)]
struct ExtractArgs {
    /// File of raw 8-bit greyscale frames, back to back (use - for standard input).
    #[arg(long, conflicts_with = "png_dir", required_unless_present = "png_dir")]
    raw: Option<PathBuf>,
    /// Folder of PNG frames instead (taken in file-name order unless the timestamp file has a "file" column).
    #[arg(long)]
    png_dir: Option<PathBuf>,
    /// Frame width in pixels (raw frames only).
    #[arg(long)]
    width: Option<usize>,
    /// Frame height in pixels (raw frames only).
    #[arg(long)]
    height: Option<usize>,
    /// CSV of frame timestamps, one row per frame, with a "t" column (and optionally "frame", "file").
    #[arg(long)]
    timestamps: PathBuf,
    /// LED patch rectangle: left,top,width,height in pixels.
    #[arg(long)]
    patch: String,
    /// Background rectangle (near the LED but not lit by it): left,top,width,height.
    #[arg(long)]
    background: Option<String>,
    /// Where to write the brightness list CSV (default: print it).
    #[arg(long, short)]
    out: Option<PathBuf>,
}

#[derive(Args)]
struct TrialArgs {
    #[command(flatten)]
    sim: SimArgs,
    /// How many recordings to simulate.
    #[arg(long, default_value_t = 50)]
    runs: usize,
    /// Tell the estimator the true exposure time (as if you knew it).
    #[arg(long)]
    tell_exposure: bool,
    /// Tell the estimator the true pulse length (as if you had measured it).
    #[arg(long)]
    tell_pulse: bool,
    /// Report "undetermined" above this uncertainty, milliseconds.
    #[arg(long, default_value_t = 10.0)]
    max_uncertainty_ms: f64,
    /// Also list every run (seed, outcome, error, stated uncertainty).
    #[arg(long)]
    list: bool,
}

fn write_out(path: &Option<PathBuf>, f: impl FnOnce(&mut dyn Write) -> std::io::Result<()>) -> Result<(), String> {
    match path {
        Some(p) => {
            let file = std::fs::File::create(p).map_err(|e| format!("cannot create {}: {e}", p.display()))?;
            let mut w = std::io::BufWriter::new(file);
            f(&mut w).and_then(|_| w.flush()).map_err(|e| format!("cannot write {}: {e}", p.display()))
        }
        None => {
            let stdout = std::io::stdout();
            let mut w = stdout.lock();
            f(&mut w).map_err(|e| format!("cannot write output: {e}"))
        }
    }
}

fn parse_rect_opt(s: &Option<String>) -> Result<Option<Rect>, String> {
    s.as_deref().map(Rect::parse).transpose()
}

fn parse_list(s: &str, what: &str) -> Result<Vec<f64>, String> {
    s.split(',')
        .map(|x| x.trim().parse::<f64>().map_err(|_| format!("{what}: \"{x}\" is not a number")))
        .collect()
}

fn run() -> Result<ExitCode, String> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Simulate(a) => {
            let p = a.sim.params();
            let (obs, truth) = simulate(&p)?;
            write_out(&a.out, |w| write_series(w, &obs))?;
            if a.out.is_some() {
                println!(
                    "Wrote {} frames ({} dropped). True offset {:+.3} ms (top row), exposure {:.3} ms, pulse {:.1} ms, frame period {:.6} ms.",
                    obs.len(),
                    truth.frames_dropped,
                    p.offset * 1e3,
                    truth.exposure * 1e3,
                    truth.pulse * 1e3,
                    truth.frame_period * 1e3
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Estimate(a) => {
            let obs = if a.input.as_os_str() == "-" {
                read_series(BufReader::new(std::io::stdin().lock()))?
            } else {
                let f = std::fs::File::open(&a.input).map_err(|e| format!("cannot open {}: {e}", a.input.display()))?;
                read_series(BufReader::new(f)).map_err(|e| format!("{}: {e}", a.input.display()))?
            };
            let s = a.est.settings();
            let est = estimate(&obs, &s)?;
            let rec = report::record_json(&est, &a.est.camera);
            if a.json_only {
                println!("{rec}");
            } else {
                print!("{}", report::text(&est, &a.est.camera));
            }
            if let Some(p) = &a.record {
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                    .map_err(|e| format!("cannot open {}: {e}", p.display()))?;
                writeln!(f, "{rec}").map_err(|e| format!("cannot write {}: {e}", p.display()))?;
                if !a.json_only {
                    println!("\nRecord added to {}", p.display());
                }
            } else if !a.json_only {
                println!("\nRecord (add --record FILE to save it):\n{rec}");
            }
            Ok(if est.status.is_ok() { ExitCode::SUCCESS } else { ExitCode::from(2) })
        }
        Cmd::Extract(a) => {
            let patch = Rect::parse(&a.patch)?;
            let bg = a.background.as_deref().map(Rect::parse).transpose()?;
            let stamps = read_stamps(&a.timestamps)?;
            let obs = if let Some(dir) = &a.png_dir {
                from_png_dir(dir, patch, bg, &stamps)?
            } else {
                let (w, h) = match (a.width, a.height) {
                    (Some(w), Some(h)) => (w, h),
                    _ => return Err("raw frames need --width and --height".into()),
                };
                let raw = a.raw.clone().unwrap_or_default();
                if raw.as_os_str() == "-" {
                    from_raw(std::io::stdin().lock(), w, h, patch, bg, &stamps)?
                } else {
                    let f = std::fs::File::open(&raw).map_err(|e| format!("cannot open {}: {e}", raw.display()))?;
                    from_raw(BufReader::new(f), w, h, patch, bg, &stamps)?
                }
            };
            write_out(&a.out, |w| write_series(w, &obs))?;
            let msg = format!(
                "Extracted {} frames. The patch centre is at row {:.1}: use --patch-row {:.1} with estimate.",
                obs.len(),
                patch.centre_row(),
                patch.centre_row()
            );
            if a.out.is_some() {
                println!("{msg}");
            } else {
                eprintln!("{msg}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Rms(a) => {
            let light = Rect::parse(&a.light)?;
            let parse_t = |s: &Option<String>| -> Result<Option<f64>, String> { s.as_deref().map(timelight::timefmt::parse_time).transpose() };
            let sa = StationArgs {
                folders: a.folders.clone(),
                station: a.station.clone(),
                from: parse_t(&a.from)?,
                to: parse_t(&a.to)?,
                light,
                background: parse_rect_opt(&a.background)?,
                light2: parse_rect_opt(&a.light2)?,
                background2: parse_rect_opt(&a.background2)?,
                settings: Settings { systematic_fraction: a.est.compression_allowance.unwrap_or(0.003), ..a.est.settings() },
                readout: a.est.readout_ms.map(|v| v / 1e3),
                max_gap: a.max_gap_s,
                decoder: match &a.decoder_cmd {
                    Some(c) => DecoderChoice::External(c.clone()),
                    None => DecoderChoice::BuiltIn,
                },
                range: LumaRange::parse(&a.luma_range)?,
                camera: a.est.camera.clone(),
                current_latency: a.current_camera_latency,
                series_dir: a.series_dir.clone(),
            };
            if a.est.patch_row.is_some() || a.est.rows.is_some() || a.est.reference_row != 0.0 {
                return Err("for the rms command the light's row comes from --light, the number of rows from the video, and the reference row is the top row; leave out --patch-row, --rows and --reference-row".into());
            }
            let rep = run_station(&sa, &mut |m: &str| eprintln!("{m}"))?;
            print!("{}", station::text(&rep, &sa));
            let recs: Vec<&str> = rep.sessions.iter().map(|s| s.record.as_str()).collect();
            if let Some(p) = &a.record {
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                    .map_err(|e| format!("cannot open {}: {e}", p.display()))?;
                for r in &recs {
                    writeln!(f, "{r}").map_err(|e| format!("cannot write {}: {e}", p.display()))?;
                }
                println!("\n{} record(s) added to {}", recs.len(), p.display());
            } else {
                println!("\nRecords (add --record FILE to save them):");
                for r in &recs {
                    println!("{r}");
                }
            }
            Ok(if rep.sessions.iter().all(|s| s.est.status.is_ok()) { ExitCode::SUCCESS } else { ExitCode::from(2) })
        }
        Cmd::SimulateRms(a) => {
            let offs = parse_list(&a.offsets_ms, "--offsets-ms")?;
            let durs = parse_list(&a.durations_s, "--durations-s")?;
            if offs.len() != durs.len() || offs.is_empty() {
                return Err("--offsets-ms and --durations-s must list the same number of sessions".into());
            }
            if durs.iter().any(|d| !(*d > 0.0 && *d <= 3600.0)) {
                return Err("each session must last more than 0 and at most 3600 seconds".into());
            }
            let mut sim = StationSim { station: a.station.clone(), readout: a.readout_ms / 1e3, gamma: a.gamma, seed: a.seed, ..StationSim::default() };
            if !(sim.readout >= 0.0 && sim.readout <= 0.04) || !(a.gamma >= 0.2 && a.gamma <= 5.0) {
                return Err("readout must be 0 to 40 ms and gamma 0.2 to 5".into());
            }
            sim.sessions = offs
                .iter()
                .zip(&durs)
                .enumerate()
                .map(|(k, (o, d))| SimSession { duration: *d, offset: o / 1e3, gap_before: if k == 0 { 0.0 } else { 3.0 }, restart: false })
                .collect();
            if a.light2 {
                sim.light2 = Some(Rect { x: 80, y: 172, w: 160, h: 6 });
                sim.background2 = Some(Rect { x: 80, y: 130, w: 160, h: 6 });
            }
            let truths = write_station(&sim, &a.out)?;
            println!("Wrote a pretend RMS station {} into {}:", sim.station, a.out.display());
            for (k, t) in truths.iter().enumerate() {
                println!(
                    "  session {}: true offset {:+.3} ms, {} FT frame times, {} video frames in {} segment(s)",
                    k + 1,
                    t.offset * 1e3,
                    t.ft_frames,
                    t.video_frames,
                    t.segments
                );
            }
            println!(
                "Light at {},{},{},{} and background at {},{},{},{}{}.",
                sim.light.x, sim.light.y, sim.light.w, sim.light.h, sim.background.x, sim.background.y, sim.background.w, sim.background.h,
                if a.light2 { "; second light at 80,172,160,6 with background 80,130,160,6" } else { "" }
            );
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Probe(a) => {
            let is_mkv = a.file.extension().map_or(false, |e| e.eq_ignore_ascii_case("mkv") || e.eq_ignore_ascii_case("webm"));
            let dm = if is_mkv { demux_mkv(&a.file)? } else { read_annexb_file(&a.file, a.fps)? };
            println!("{}: {}", a.file.display(), dm.info.describe());
            if !dm.muxing_app.is_empty() {
                println!("  written by: {}", dm.muxing_app);
            }
            let bad = dm.info.unsupported();
            if bad.is_empty() {
                println!("  built-in decoder: should be able to read it");
            } else {
                println!("  built-in decoder: CANNOT read it: {}", bad.join("; "));
            }
            let untested = dm.info.untested();
            if !untested.is_empty() {
                println!("  not exercised by this program's tests: {}", untested.join(", "));
            }
            if a.no_decode || !bad.is_empty() {
                return Ok(ExitCode::SUCCESS);
            }
            let whole = Rect { x: 0, y: 0, w: dm.width.max(1), h: dm.height.max(1) };
            let m = measure(&dm, &a.file, &[whole], &DecoderChoice::BuiltIn, LumaRange::Full)?;
            println!(
                "  decoded {} of {} frames in {:.2} s: {:.1} frames per second ({} could not be decoded cleanly)",
                m.frames.len(),
                dm.packets.len(),
                m.decode_seconds,
                m.frames.len() as f64 / m.decode_seconds.max(1e-9),
                m.failed
            );
            Ok(if m.failed == 0 { ExitCode::SUCCESS } else { ExitCode::from(2) })
        }
        Cmd::Decode(a) => {
            let dm = demux_mkv(&a.file)?;
            let stdout = std::io::stdout();
            let mut w = std::io::BufWriter::new(stdout.lock());
            let failed = timelight::video::decode_luma(&dm, |p| w.write_all(p).map_err(|e| format!("cannot write the frames: {e}")))?;
            w.flush().map_err(|e| format!("cannot write the frames: {e}"))?;
            eprintln!("{} frames of {}x{} written; {} could not be decoded cleanly", dm.packets.len() - failed, dm.width, dm.height, failed);
            Ok(if failed == 0 { ExitCode::SUCCESS } else { ExitCode::from(2) })
        }
        Cmd::DecodeSpeed(a) => {
            if a.width < 16 || a.height < 16 || a.width % 2 == 1 || a.height % 2 == 1 || a.width > 8192 || a.height > 8192 || a.frames == 0 || a.frames > 2000 {
                return Err("width and height must be even, 16 to 8192; frames 1 to 2000".into());
            }
            let (w, h) = (a.width, a.height);
            let mut rng = timelight::rng::Rng::new(5);
            println!("Encoding {} frames of {w}x{h} (night sky with noise and a moving bright spot) ...", a.frames);
            let frames: Vec<Vec<u8>> = (0..a.frames)
                .map(|k| {
                    let mut f = vec![0u8; w * h];
                    for y in 0..h {
                        for x in 0..w {
                            let spot = if (x as i64 - (k * 37 % w) as i64).abs() < 40 && (y as i64 - (h / 2) as i64).abs() < 40 { 120.0 } else { 0.0 };
                            f[y * w + x] = (20.0 + 30.0 * y as f64 / h as f64 + spot + a.noise * rng.normal()).clamp(0.0, 255.0) as u8;
                        }
                    }
                    f
                })
                .collect();
            let t0 = std::time::Instant::now();
            if !(a.mbps > 0.05 && a.mbps <= 200.0) {
                return Err("--mbps must be between 0.05 and 200".into());
            }
            let enc = timelight::video::encode_grey_at(w, h, 25.0, frames.into_iter(), true, 50, Some((a.mbps * 1e6) as u32))?;
            let t_enc = t0.elapsed().as_secs_f64();
            let mut info = timelight::h264::StreamInfo::default();
            let mut packets = Vec::new();
            for (k, (key, d)) in enc.into_iter().enumerate() {
                for n in timelight::h264::split_annexb(&d) {
                    info.note_nal(n);
                }
                info.frames += 1;
                packets.push(timelight::video::Packet { ts: k as f64 / 25.0, keyframe: key, data: d });
            }
            let bytes: usize = packets.iter().map(|p| p.data.len()).sum();
            let dm = timelight::video::Demuxed { info, width: w, height: h, packets, muxing_app: String::new() };
            println!("  {} ({:.1} Mbit/s at 25 fps), encoded in {:.1} s", dm.info.describe(), bytes as f64 * 8.0 / (a.frames as f64 / 25.0) / 1e6, t_enc);
            let light = Rect { x: w / 4, y: 0, w: w / 2, h: 8 };
            let m = measure(&dm, std::path::Path::new("(generated)"), &[light], &DecoderChoice::BuiltIn, LumaRange::Full)?;
            let fps = m.frames.len() as f64 / m.decode_seconds.max(1e-9);
            println!(
                "Built-in decoder: {} frames in {:.2} s = {:.1} frames per second on one core ({:.0}% of real time at 25 fps).",
                m.frames.len(),
                m.decode_seconds,
                fps,
                fps / 25.0 * 100.0
            );
            Ok(ExitCode::SUCCESS)
        }
        Cmd::GlowStudy(a) => {
            timelight::glowstudy::run_study(&timelight::glowstudy::StudyOptions { out: a.out, quick: a.quick, skip_compression: a.skip_compression, only: a.only })?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Trial(a) => {
            let p = a.sim.params();
            timelight::sim::validate(&p)?;
            if a.runs == 0 {
                return Err("--runs must be at least 1".into());
            }
            let period = 1.0 / p.fps / (1.0 + p.drift_ppm * 1e-6);
            let s = Settings {
                fps: Some(p.fps),
                exposure: if a.tell_exposure { Some(p.exposure.unwrap_or(period).min(period)) } else { None },
                pulse: if a.tell_pulse { Some(p.pulse) } else { None },
                readout: p.readout,
                patch_row: p.patch_row,
                rows: p.rows,
                reference_row: 0.0,
                saturation: p.saturation,
                max_uncertainty: a.max_uncertainty_ms / 1e3,
                ..Settings::default()
            };
            let t = run_trials(&p, &s, a.runs, p.seed)?;
            if a.list {
                for l in &t.lines {
                    println!("{l}");
                }
            }
            println!("{} simulated recordings of {:.0} s at {} fps.", t.runs, p.duration, p.fps);
            for (c, n) in &t.statuses {
                println!("  {c}: {n}");
            }
            if t.ok() > 0 {
                println!("Of the {} with a result:", t.ok());
                println!("  typical error (rms):          {:.3} ms", t.rms_error() * 1e3);
                println!("  95% of errors smaller than:   {:.3} ms", t.abs_error_quantile(0.95) * 1e3);
                println!("  typical stated uncertainty:   {:.3} ms (median)", t.stated_quantile(0.5) * 1e3);
                println!(
                    "  error within stated uncertainty: {:.0}% (expect about 68%); within 2x: {:.0}% (expect about 95%)",
                    t.coverage(1.0) * 100.0,
                    t.coverage(2.0) * 100.0
                );
                println!("  worst error / stated uncertainty: {:.2}", t.worst_ratio());
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("timelight: {e}");
            ExitCode::FAILURE
        }
    }
}
