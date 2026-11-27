//! lm-sim: stands in for the L1 light meter controller.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{Parser, ValueEnum};
use lm_proto::capture;
use lm_sim::{run, Fireball, SimConfig};

#[derive(Clone, Copy, ValueEnum, PartialEq)]
enum Format {
    /// Bytes plus the time each chunk "arrived" (for lm-host log --input).
    Capture,
    /// Only the bytes, exactly as the controller sends them over USB.
    Raw,
}

#[derive(Parser)]
#[command(
    name = "lm-sim",
    version,
    about = "Pretends to be the L1 light meter controller, so the logger can be tested with no hardware.",
    long_about = "Pretends to be the L1 light meter controller, so the logger can be tested with no hardware.\n\n\
        It produces exactly the byte stream the real controller would send over USB, from a model of \
        the night sky, flickering street lamps, a fireball with flares, the amplifier and converter, \
        the GPS pulse, and (with --faults) everything that can go wrong. The same --seed always gives \
        the same stream.\n\n\
        Three ways to use it:\n  \
        1. To a file:   lm-sim --seconds 60 --out night.lmcap\n                  \
        then          lm-host log --input night.lmcap --out test-output\n  \
        2. As a pipe:   lm-sim --seconds 60 --stdout | lm-host log --input - --out test-output\n  \
        3. As a fake serial port (real time):\n                  \
        lm-sim --pty --seconds 600\n                  \
        then, in another window, lm-host log --port /dev/pts/N (the name it prints)"
)]
struct Cli {
    /// Seed for the random parts; the same seed gives the same stream.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// How long to simulate, in seconds.
    #[arg(long, default_value_t = 40.0)]
    seconds: f64,
    /// Write to this file.
    #[arg(long, value_name = "FILE", conflicts_with_all = ["stdout", "pty"])]
    out: Option<PathBuf>,
    /// Write to the standard output (for a pipe).
    #[arg(long)]
    stdout: bool,
    /// Create a pseudo-terminal that behaves like the controller's USB serial
    /// port, and send the stream through it in real time.
    #[arg(long)]
    pty: bool,
    /// File format for --out and --stdout.
    #[arg(long, value_enum, default_value = "capture")]
    format: Format,
    /// Send in real time instead of as fast as possible (always on with --pty).
    #[arg(long)]
    realtime: bool,
    /// Add every fault the logger must survive: missing pulses, a controller
    /// restart, a converter stall, lost samples, dropped and damaged bytes,
    /// and a HUB clock 3 s wrong until it is corrected.
    #[arg(long)]
    faults: bool,
    /// When the fireball peaks, seconds after the start (default 20.3).
    #[arg(long, value_name = "SECONDS")]
    fireball_at: Option<f64>,
    /// No fireball.
    #[arg(long, conflicts_with = "fireball_at")]
    no_fireball: bool,
    /// Fireball peak photocurrent in nanoamperes (100 nA is roughly magnitude −12).
    #[arg(long, value_name = "NA", default_value_t = 100.0)]
    fireball_na: f64,
    /// Night sky photocurrent in nanoamperes (dark site about 1, suburbs 5–13).
    #[arg(long, value_name = "NA", default_value_t = 8.0)]
    sky_na: f64,
    /// Mean flickering lamp light in nanoamperes (0 = no lamps).
    #[arg(long, value_name = "NA", default_value_t = 2.0)]
    lamp_na: f64,
    /// Mains frequency, 50 or 60 Hz.
    #[arg(long, value_name = "HZ", default_value_t = 60.0)]
    mains: f64,
    /// Log amplifier bandwidth at 1 nA in hertz (lower = slower at low light).
    #[arg(long, value_name = "HZ", default_value_t = 7500.0)]
    logamp_bw: f64,
    /// UTC start, seconds since 1970 (default 1795700000 = 2026-11-26T13:33:20Z).
    /// Ignored in real time, which uses this computer's clock.
    #[arg(long, value_name = "SECONDS")]
    start: Option<i64>,
    /// Also write what really happened (boot ids, true fireball peak) to this JSON file.
    #[arg(long, value_name = "FILE")]
    truth: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match go(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("lm-sim: {e}");
            ExitCode::FAILURE
        }
    }
}

fn now_utc() -> (i64, f64) {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (d.as_secs() as i64, d.subsec_nanos() as f64 * 1e-9)
}

fn go(cli: Cli) -> Result<(), String> {
    if !(cli.seconds > 0.0 && cli.seconds <= 86_400.0) {
        return Err("--seconds must be between 0 and 86400".into());
    }
    for (name, v) in [("--sky-na", cli.sky_na), ("--lamp-na", cli.lamp_na), ("--fireball-na", cli.fireball_na), ("--logamp-bw", cli.logamp_bw)] {
        if !(v.is_finite() && v >= 0.0) {
            return Err(format!("{name} must be zero or a positive number"));
        }
    }
    if cli.sky_na <= 0.0 {
        return Err("--sky-na must be above zero".into());
    }
    if cli.mains != 50.0 && cli.mains != 60.0 {
        return Err("--mains must be 50 or 60".into());
    }
    let mut cfg = SimConfig::standard(cli.seed);
    if cli.faults {
        cfg = cfg.with_all_faults();
    }
    cfg.duration_s = cli.seconds;
    cfg.sky_amps = cli.sky_na * 1e-9;
    cfg.lamp_amps = cli.lamp_na * 1e-9;
    cfg.mains_hz = cli.mains;
    cfg.logamp_bw_at_1na_hz = cli.logamp_bw.max(1.0);
    cfg.fireball = if cli.no_fireball {
        None
    } else {
        let mut f = Fireball::standard(cli.fireball_at.unwrap_or(20.3));
        f.peak_amps = cli.fireball_na * 1e-9;
        Some(f)
    };
    if let Some(s) = cli.start {
        cfg.start_utc = s;
    }
    let realtime = cli.realtime || cli.pty;
    let mut wait_frac = 0.0;
    if realtime {
        let (s, f) = now_utc();
        cfg.start_utc = s;
        wait_frac = f; // the run's time zero is the start of this second
        // the real HUB clock is used in real time, so no simulated clock error
        cfg.host_clock_error_s = 0;
    }

    let mut out: Box<dyn Write> = if cli.pty {
        let p = lm_sim::pty::open()?;
        eprintln!("lm-sim: fake serial port ready at {}", p.path);
        eprintln!("lm-sim: in another window run:  lm-host log --port {} --out test-output", p.path);
        Box::new(p)
    } else if cli.stdout {
        Box::new(std::io::stdout().lock())
    } else if let Some(p) = &cli.out {
        Box::new(std::io::BufWriter::new(
            std::fs::File::create(p).map_err(|e| format!("cannot create {}: {e}", p.display()))?,
        ))
    } else {
        return Err("say where to send the stream: --out FILE, --stdout, or --pty".into());
    };
    let capture_fmt = cli.format == Format::Capture && !cli.pty;
    let mut err: Option<String> = None;
    if capture_fmt {
        if let Err(e) = out.write_all(&capture::CAPTURE_MAGIC) {
            return Err(format!("cannot write: {e}"));
        }
    }
    let wall0 = Instant::now();
    let truth = run(&cfg, &mut |c| {
        if err.is_some() {
            return;
        }
        if realtime {
            let due = Duration::from_secs_f64((c.true_s - wait_frac).max(0.0));
            let el = wall0.elapsed();
            if due > el {
                std::thread::sleep(due - el);
            }
        }
        let r = if capture_fmt {
            out.write_all(&capture::record_header(c.arrival_ns, c.bytes.len() as u32))
                .and_then(|_| out.write_all(c.bytes))
        } else {
            out.write_all(c.bytes)
        };
        let r = r.and_then(|_| if realtime { out.flush() } else { Ok(()) });
        if let Err(e) = r {
            err = Some(if e.kind() == std::io::ErrorKind::BrokenPipe {
                "the program reading the stream stopped".into()
            } else {
                format!("cannot write: {e}")
            });
        }
    });
    out.flush().map_err(|e| format!("cannot write: {e}"))?;
    if let Some(e) = err {
        return Err(e);
    }
    if let Some(p) = &cli.truth {
        let mut j = format!(
            "{{\"start_utc\":{},\"group_delay_ms\":{:.6},\"pulses_sent\":{},\"bytes_out\":{},\"bytes_dropped\":{},\"bytes_corrupted\":{},\"boots\":[",
            truth.start_utc,
            truth.group_delay_s * 1000.0,
            truth.pulses_sent,
            truth.bytes_out,
            truth.bytes_dropped,
            truth.bytes_corrupted
        );
        for (i, b) in truth.boots.iter().enumerate() {
            if i > 0 {
                j.push(',');
            }
            j.push_str(&format!("{{\"boot\":\"{:08x}\",\"samples\":{}}}", b.boot_id, b.drdy_s.len()));
        }
        j.push(']');
        if let Some(f) = &truth.fireball {
            j.push_str(&format!(
                ",\"fireball\":{{\"peak_s_after_start\":{:.6},\"peak_amps\":{:.6e},\"rise_10_90_ms\":{:.3}}}",
                f.peak_s,
                f.peak_amps,
                f.rise_10_90_s * 1000.0
            ));
        }
        j.push_str("}\n");
        std::fs::write(p, j).map_err(|e| format!("cannot write {}: {e}", p.display()))?;
    }
    eprintln!(
        "lm-sim: done: {:.0} s simulated, {} bytes, {} controller start(s), {} pulses{}",
        cli.seconds,
        truth.bytes_out,
        truth.boots.len(),
        truth.pulses_sent,
        if cli.faults { format!(", {} bytes dropped and {} damaged on purpose", truth.bytes_dropped, truth.bytes_corrupted) } else { String::new() }
    );
    Ok(())
}

