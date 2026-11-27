//! lm-host: the HUB program for the L1 light meter.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{Parser, Subcommand, ValueEnum};

use lm_host::cal::Calibration;
use lm_host::curve::{self, Mains};
use lm_host::input::{is_capture, CaptureStream};
use lm_host::output::HourlyWriter;
use lm_host::timefmt::{parse_utc, Utc};
use lm_host::{ClockSource, Logger, LoggerConfig, Record};
use lm_proto::capture;

#[derive(Parser)]
#[command(
    name = "lm-host",
    version,
    about = "Logger for the L1 light meter (runs on the HUB, a Raspberry Pi 5).",
    long_about = "Logger for the L1 light meter (runs on the HUB, a Raspberry Pi 5).\n\n\
        The light meter's controller sends 2,000 brightness readings a second over USB, plus a \
        marker for every GPS second pulse. This program puts an exact UTC time on the readings \
        and writes them to one file per hour, in one-second blocks.\n\n\
        Examples:\n  \
        lm-host log --port /dev/ttyACM0 --out /data/lm\n  \
        lm-sim --seconds 60 --out night.lmcap && lm-host log --input night.lmcap --out test-output\n  \
        lm-host curve --data /data/lm --from 2026-11-26T03:33:39Z --to 2026-11-26T03:33:43Z --cal cal.txt --out fireball\n  \
        lm-host inspect night.lmcap"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Record the light meter: read the controller (or a recording) and write
    /// one-second blocks of readings with UTC times, one file per hour.
    Log(LogArgs),
    /// Make a light curve for a time window, with 100/120 Hz lamp flicker
    /// removed: a CSV table plus a short summary (peak, time of peak, rise time).
    Curve(CurveArgs),
    /// Check a recording: what is in it, and any faults or damage.
    Inspect {
        /// The recording (.lmcap capture file or raw bytes).
        file: PathBuf,
    },
    /// Print an example calibration file to copy and edit.
    ExampleCalibration,
}

#[derive(clap::Args)]
struct LogArgs {
    /// The controller's serial device, usually /dev/ttyACM0 (better: the
    /// stable name under /dev/serial/by-id/). The program waits for the
    /// device if it is unplugged and carries on when it returns.
    #[arg(long, value_name = "DEVICE", conflicts_with = "input")]
    port: Option<PathBuf>,
    /// Read a recording instead: a capture file (.lmcap, made by --save-capture
    /// or lm-sim), raw bytes, or "-" for the standard input (for a pipe from lm-sim).
    #[arg(long, value_name = "FILE")]
    input: Option<PathBuf>,
    /// Folder for the hourly files (lm-YYYY-MM-DDTHH.jsonl). Created if missing.
    #[arg(long, value_name = "FOLDER", default_value = "lm-data")]
    out: PathBuf,
    /// For a raw recording with no arrival times only: the UTC time its
    /// first byte arrived, e.g. 2026-11-26T03:33:20Z.
    #[arg(long, value_name = "TIME")]
    start_utc: Option<String>,
    /// The converter's delay between light arriving and the sample that
    /// reports it, in milliseconds. The default is calculated from the
    /// converter's filter; replace it with the bench measurement.
    #[arg(long, value_name = "MS", default_value = "0.3167")]
    group_delay_ms: f64,
    /// Also save everything received, with arrival times, to this capture
    /// file so it can be replayed later with --input.
    #[arg(long, value_name = "FILE")]
    save_capture: Option<PathBuf>,
    /// Write a controller status line at least this often (seconds).
    #[arg(long, value_name = "SECONDS", default_value_t = 60.0)]
    status_every: f64,
    /// Print only errors, not the once-a-minute progress line.
    #[arg(long)]
    quiet: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum MainsArg {
    Auto,
    #[value(name = "50")]
    Fifty,
    #[value(name = "60")]
    Sixty,
}

#[derive(clap::Args)]
struct CurveArgs {
    /// Folder of lm-*.jsonl files written by "lm-host log" (or one such file).
    #[arg(long, value_name = "FOLDER")]
    data: PathBuf,
    /// Start of the window (UTC), e.g. 2026-11-26T03:33:39Z.
    #[arg(long, value_name = "TIME")]
    from: String,
    /// End of the window (UTC).
    #[arg(long, value_name = "TIME")]
    to: String,
    /// Calibration file (see "lm-host example-calibration"). Without one, an
    /// example calibration is used and the result is only indicative.
    #[arg(long, value_name = "FILE")]
    cal: Option<PathBuf>,
    /// Name for the results: writes NAME.csv and NAME.md.
    #[arg(long, value_name = "NAME", default_value = "lightcurve")]
    out: PathBuf,
    /// Mains frequency where the unit stands (Philadelphia: 60).
    #[arg(long, value_enum, default_value = "auto")]
    mains: MainsArg,
    /// Seconds before the window used to learn the lamp flicker and the sky
    /// level. They should contain no event.
    #[arg(long, value_name = "SECONDS", default_value_t = 3.0)]
    train_seconds: f64,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let r = match cli.command {
        Command::Log(a) => run_log(a),
        Command::Curve(a) => run_curve(a),
        Command::Inspect { file } => run_inspect(file),
        Command::ExampleCalibration => {
            print!("{}", Calibration::example_text());
            Ok(())
        }
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("lm-host: {e}");
            ExitCode::FAILURE
        }
    }
}

struct Sink {
    writer: HourlyWriter,
    capture: Option<std::io::BufWriter<std::fs::File>>,
    blocks: u64,
    events: u64,
    quiet: bool,
    last_progress: Instant,
}

impl Sink {
    fn write(&mut self, recs: Vec<Record>) -> Result<(), String> {
        if recs.is_empty() {
            return Ok(());
        }
        for r in &recs {
            match r {
                Record::Lm(_) => self.blocks += 1,
                Record::Event(e) => {
                    self.events += 1;
                    if !self.quiet {
                        eprintln!("{}  {}: {}", e.t.iso(), e.kind, e.message);
                    }
                }
                _ => {}
            }
            self.writer.write(r)?;
        }
        self.writer.flush()?;
        if !self.quiet && self.last_progress.elapsed() > Duration::from_secs(60) {
            self.last_progress = Instant::now();
            eprintln!("lm-host: {} one-second blocks written so far", self.blocks);
        }
        Ok(())
    }

    fn save(&mut self, arrival_ns: i64, bytes: &[u8]) -> Result<(), String> {
        if let Some(c) = self.capture.as_mut() {
            c.write_all(&capture::record_header(arrival_ns, bytes.len() as u32))
                .and_then(|_| c.write_all(bytes))
                .and_then(|_| c.flush())
                .map_err(|e| format!("cannot write the capture file: {e}"))?;
        }
        Ok(())
    }
}

fn run_log(a: LogArgs) -> Result<(), String> {
    if !(a.group_delay_ms.is_finite() && (0.0..100.0).contains(&a.group_delay_ms)) {
        return Err("--group-delay-ms must be between 0 and 100".into());
    }
    let start = match &a.start_utc {
        Some(s) => Some(parse_utc(s)?),
        None => None,
    };
    let capture = match &a.save_capture {
        Some(p) => {
            let mut f = std::fs::File::create(p).map_err(|e| format!("cannot create {}: {e}", p.display()))?;
            f.write_all(&capture::CAPTURE_MAGIC).map_err(|e| format!("cannot write {}: {e}", p.display()))?;
            Some(std::io::BufWriter::new(f))
        }
        None => None,
    };
    let mut sink = Sink {
        writer: HourlyWriter::new(&a.out)?,
        capture,
        blocks: 0,
        events: 0,
        quiet: a.quiet,
        last_progress: Instant::now(),
    };
    let base_cfg = LoggerConfig {
        group_delay_s: a.group_delay_ms / 1000.0,
        clock: ClockSource::Arrival,
        status_every_s: a.status_every,
    };

    if let Some(port) = &a.port {
        return log_port(port, base_cfg, &mut sink);
    }
    let Some(input) = &a.input else {
        return Err("say where to read from: --port /dev/ttyACM0 for the light meter, or --input FILE for a recording".into());
    };
    let mut reader: Box<dyn Read> = if input.as_os_str() == "-" {
        Box::new(std::io::stdin().lock())
    } else {
        Box::new(std::fs::File::open(input).map_err(|e| format!("cannot open {}: {e}", input.display()))?)
    };
    let is_file = input.as_os_str() != "-";
    // Look at the start to tell a capture file from raw bytes.
    let mut first = vec![0u8; capture::CAPTURE_MAGIC.len()];
    let mut got = 0;
    while got < first.len() {
        let n = reader.read(&mut first[got..]).map_err(|e| format!("cannot read the input: {e}"))?;
        if n == 0 {
            break;
        }
        got += n;
    }
    first.truncate(got);
    let capture_mode = is_capture(&first);
    let cfg = if capture_mode {
        base_cfg
    } else if let Some(s) = start {
        LoggerConfig { clock: ClockSource::Synthetic(s), ..base_cfg }
    } else if is_file {
        return Err(format!(
            "{} is a raw recording without arrival times, so the seconds cannot be numbered. \
             Give its start time with --start-utc, or record with --save-capture next time.",
            input.display()
        ));
    } else {
        // a live pipe: time-stamp with this computer's clock
        base_cfg
    };
    let mut logger = Logger::new(cfg);
    let mut cap = CaptureStream::new();
    let mut buf = vec![0u8; 65536];
    let mut pending = first;
    loop {
        if !pending.is_empty() {
            if capture_mode {
                for (ns, bytes) in cap.feed(&pending)? {
                    let recs = logger.feed(Some(Utc::from_ns(ns)), &bytes);
                    sink.write(recs)?;
                }
            } else {
                let now = Utc::now();
                sink.save(now.to_ns(), &pending)?;
                let recs = logger.feed(Some(now), &pending);
                sink.write(recs)?;
            }
        }
        let n = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(format!("cannot read the input: {e}")),
        };
        pending = buf[..n].to_vec();
    }
    if capture_mode && cap.leftover() > 0 {
        eprintln!("lm-host: note: the recording ends part-way through a chunk ({} bytes ignored)", cap.leftover());
    }
    let recs = logger.finish();
    sink.write(recs)?;
    let st = logger.decoder_stats();
    eprintln!(
        "lm-host: done. {} one-second blocks and {} events written to {}. {} packets read, {} damaged packets skipped.",
        sink.blocks,
        sink.events,
        a.out.display(),
        st.frames,
        st.crc_errors + st.bad_headers
    );
    Ok(())
}

fn log_port(port: &PathBuf, cfg: LoggerConfig, sink: &mut Sink) -> Result<(), String> {
    let name = port.to_string_lossy().to_string();
    let mut logger = Logger::new(cfg);
    let mut buf = vec![0u8; 16384];
    let mut announced_wait = false;
    loop {
        let opened = serialport::new(&name, 115_200).timeout(Duration::from_millis(250)).open();
        let mut dev = match opened {
            Ok(d) => {
                eprintln!("lm-host: reading {name}");
                announced_wait = false;
                d
            }
            Err(e) => {
                if !announced_wait {
                    eprintln!("lm-host: cannot open {name} ({e}); waiting for it to appear...");
                    announced_wait = true;
                }
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
        };
        loop {
            match dev.read(&mut buf) {
                Ok(0) => continue,
                Ok(n) => {
                    let now = Utc::now();
                    sink.save(now.to_ns(), &buf[..n])?;
                    let recs = logger.feed(Some(now), &buf[..n]);
                    sink.write(recs)?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => continue,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => {
                    eprintln!("lm-host: lost the connection to {name} ({e}); will reconnect");
                    break;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn run_curve(a: CurveArgs) -> Result<(), String> {
    let from = parse_utc(&a.from)?;
    let to = parse_utc(&a.to)?;
    if to.minus(from) <= 0.0 {
        return Err("--to must be later than --from".into());
    }
    if to.minus(from) > 600.0 {
        return Err("the window is longer than 10 minutes; choose a shorter one around the event".into());
    }
    if !(a.train_seconds >= 0.0 && a.train_seconds <= 60.0) {
        return Err("--train-seconds must be between 0 and 60".into());
    }
    let (cal, have_cal) = match &a.cal {
        Some(p) => (Calibration::load(p)?, true),
        None => {
            let mut c = Calibration::parse(Calibration::example_text())?;
            c.dark_amps = 0.0;
            (c, false)
        }
    };
    let mains = match a.mains {
        MainsArg::Auto => Mains::Auto,
        MainsArg::Fifty => Mains::Hz50,
        MainsArg::Sixty => Mains::Hz60,
    };
    let series = curve::load_series(&a.data, from, to, a.train_seconds)?;
    let out = curve::make_curve(&series, from, &cal, mains, have_cal)?;
    let csv_path = a.out.with_extension("csv");
    let md_path = a.out.with_extension("md");
    std::fs::write(&csv_path, &out.csv).map_err(|e| format!("cannot write {}: {e}", csv_path.display()))?;
    std::fs::write(&md_path, &out.report).map_err(|e| format!("cannot write {}: {e}", md_path.display()))?;
    print!("{}", out.report);
    eprintln!("\nlm-host: wrote {} and {}", csv_path.display(), md_path.display());
    Ok(())
}

fn run_inspect(file: PathBuf) -> Result<(), String> {
    let bytes = std::fs::read(&file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let mut chunks: Vec<(Option<i64>, Vec<u8>)> = Vec::new();
    if is_capture(&bytes) {
        let mut c = CaptureStream::new();
        for (ns, b) in c.feed(&bytes)? {
            chunks.push((Some(ns), b));
        }
    } else {
        chunks.push((None, bytes));
    }
    let mut d = lm_proto::Decoder::new();
    let mut counts = [0u64; 6];
    let mut samples = 0u64;
    let mut boots: Vec<u32> = Vec::new();
    let mut faults: Vec<String> = Vec::new();
    let (mut first_t, mut last_t) = (None, None);
    for (ns, b) in &chunks {
        if let Some(ns) = ns {
            first_t.get_or_insert(*ns);
            last_t = Some(*ns);
        }
        d.feed(b, |f| match f.packet() {
            Ok(p) => match p {
                lm_proto::Packet::Hello(h) => {
                    counts[1] += 1;
                    if !boots.contains(&h.boot_id) {
                        boots.push(h.boot_id);
                    }
                }
                lm_proto::Packet::Samples(s) => {
                    counts[2] += 1;
                    samples += s.len() as u64;
                }
                lm_proto::Packet::Pps(_) => counts[3] += 1,
                lm_proto::Packet::Status(_) => counts[4] += 1,
                lm_proto::Packet::Fault(x) => {
                    counts[5] += 1;
                    if faults.len() < 50 {
                        faults.push(format!("  {} at sample {} (detail {})", x.code.name(), x.at_sample, x.detail));
                    }
                }
            },
            Err(e) => faults.push(format!("  unreadable packet: {e:?}")),
        });
    }
    let st = d.stats();
    println!("Recording: {}", file.display());
    if let (Some(a), Some(b)) = (first_t, last_t) {
        println!("Arrival times: {} to {}", Utc::from_ns(a).iso(), Utc::from_ns(b).iso());
    } else {
        println!("Raw bytes (no arrival times).");
    }
    println!("Controller starts (boot ids): {}", boots.iter().map(|b| format!("{b:08x}")).collect::<Vec<_>>().join(", "));
    println!(
        "Packets: {} hello, {} sample blocks ({} samples, about {:.1} s), {} pulses, {} status, {} faults",
        counts[1], counts[2], samples, samples as f64 / 2000.0, counts[3], counts[4], counts[5]
    );
    println!(
        "Damage: {} bytes skipped, {} packets failed their checksum, {} impossible headers",
        st.bytes_skipped, st.crc_errors, st.bad_headers
    );
    if !faults.is_empty() {
        println!("Faults reported by the controller:");
        for f in &faults {
            println!("{f}");
        }
    }
    Ok(())
}
