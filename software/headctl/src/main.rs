use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use headctl::control::{run_loop, Controller};
use headctl::lock::{self, LockError};
use headctl::records::DailyWriter;
use headctl::requests::{self, Request, SocketServer};
use headctl::settings::{self, camera_number, Settings};
use headctl::{example, linux, selftest, sim};

#[derive(Parser)]
#[command(
    name = "headctl",
    version,
    about = "Control program for HUB, the helper computer in the meteor camera head.",
    long_about = "Control program for HUB, the helper computer in the meteor camera head.

While it runs ('headctl run') it keeps the watchdog fed, reads the cloud, rain, air and power
sensors every 10 seconds, switches the window heaters and the fan, switches camera power, and
writes everything it reads and does to one records file per day. It never touches the cameras'
video, GMN's software or the light meter.

Start here:
  headctl example > headctl.toml           write a commented settings file to edit
  headctl check --config headctl.toml      explain the settings in plain words
  headctl simulate --config headctl.toml --scenario humid-night --out sim-out
                                           try the control rules on a pretend head
On HUB:
  headctl run --config /etc/headctl.toml   the control program itself (normally started by systemd)
  headctl status                           what the running program sees and is doing
  headctl cam-cycle C3                     switch camera C3 off for 10 s, then on
  headctl selftest --config ...            step through every output, for the day hardware arrives",
    after_help = "Exit status: 0 = done, 1 = refused (bad settings, or the request was refused), 2 = could not run."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// The long-running control program (normally started by systemd).
    #[command(long_about = "The long-running control program (normally started by systemd).

Stops cleanly on Ctrl-C or 'systemctl stop': heaters off, cameras and timing lights left on.
Needs permission to use GPIO, the sensor buses and the serial port (groups gpio, i2c, dialout).
If a sensor bus or the serial port cannot be opened it keeps running and records those
readings as null; without GPIO it cannot feed the watchdog and stops with an error.")]
    Run {
        /// The settings file (TOML). See 'headctl example'.
        #[arg(long, short, value_name = "FILE")]
        config: PathBuf,
    },
    /// Print a plain-language summary of the latest readings and what is switched on.
    Status {
        #[command(flatten)]
        conn: Conn,
    },
    /// Switch one camera off for 10 seconds, then on again (for example C3).
    CamCycle {
        /// Camera name, C1 to C5.
        camera: String,
        #[command(flatten)]
        conn: Conn,
    },
    /// Switch one camera off, or back on. It stays off until switched on or headctl restarts.
    Cam {
        /// Camera name, C1 to C5.
        camera: String,
        /// off or on
        state: String,
        #[command(flatten)]
        conn: Conn,
    },
    /// Switch the timing lights off, or back on.
    Lights {
        /// off or on
        state: String,
        #[command(flatten)]
        conn: Conn,
    },
    /// Step through every output and read every sensor, saying what a person should see.
    #[command(long_about = "Step through every output and read every sensor, saying what a person should see.

For the day the hardware arrives. Refuses to run while 'headctl run' is active (stop it first:
sudo systemctl stop headctl). Cameras lose power one at a time, so never run it during a night's
recording. With --simulated it runs against the pretend head instead of the hardware.")]
    Selftest {
        /// The settings file (TOML).
        #[arg(long, short, value_name = "FILE")]
        config: PathBuf,
        /// Seconds to hold each step so you can look and listen.
        #[arg(long, default_value_t = 5.0)]
        pause: f64,
        /// Use the pretend head instead of the hardware (for practice and testing).
        #[arg(long)]
        simulated: bool,
    },
    /// Run the control rules against a pretend head and clock, much faster than real time.
    #[command(long_about = "Run the control rules against a pretend head and clock, much faster than real time.

Uses exactly the same control code as 'headctl run', with simulated sensors that answer byte for
byte as the real chips do. Writes the same records into the folder you give and prints a summary
with every event. Scenarios:
  clear-dry             heaters stay off; a camera power-cycle and lights off/on by request
  humid-night           dew comes and goes; heaters cycle, at least 60 s apart
  hot-day               fan on above 35 °C inside; heaters off above 40 °C inside
  power-limit           measured power passes 45 W; heaters off, refused, then back
  outside-sensor-fault  outside air sensor fails mid-night and returns
  rain                  rain starts and stops; later too cold for the rain sensor
  loop-stall            the control loop hangs 30 s; the watchdog kicks stop
  daylight              the optional cameras-off-in-daylight rule, over 24 hours")]
    Simulate {
        /// The settings file (TOML). Its files.records_dir is ignored; records go to --out.
        #[arg(long, short, value_name = "FILE")]
        config: PathBuf,
        /// Which scenario (see above).
        #[arg(long, value_name = "NAME")]
        scenario: String,
        /// Folder for the records.
        #[arg(long, short, value_name = "FOLDER")]
        out: PathBuf,
    },
    /// Print a fully commented example settings file.
    Example {
        /// Write it to this file instead of the screen. An existing file is never overwritten.
        #[arg(long, short, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Check a settings file and explain what it means in plain words.
    Check {
        /// The settings file (TOML).
        #[arg(long, short, value_name = "FILE")]
        config: PathBuf,
    },
}

#[derive(clap::Args)]
struct Conn {
    /// Settings file, to find the running program's socket (default /run/headctl/headctl.sock).
    #[arg(long, short, value_name = "FILE")]
    config: Option<PathBuf>,
}

impl Conn {
    fn socket(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from(match &self.config {
            Some(c) => settings::load(c)?.files.socket,
            None => Settings::default().files.socket,
        }))
    }
}

fn load_valid(path: &Path) -> Result<Settings, (u8, String)> {
    let s = settings::load(path).map_err(|e| (1, e))?;
    let f = settings::validate(&s);
    if !f.errors.is_empty() {
        let mut m = format!("the settings file {} has {} error(s):", path.display(), f.errors.len());
        for e in &f.errors {
            m.push_str(&format!("\n  - {e}"));
        }
        m.push_str(&format!("\nRun: headctl check --config {}", path.display()));
        return Err((1, m));
    }
    for w in &f.warnings {
        eprintln!("headctl: warning: {w}");
    }
    Ok(s)
}

fn request(conn: &Conn, req: Request) -> Result<ExitCode, (u8, String)> {
    let sock = conn.socket().map_err(|e| (2, e))?;
    let answer = requests::send(&sock, &req).map_err(|e| (2, e))?;
    let text = answer.trim_end();
    if let Some(rest) = text.strip_prefix("error: ") {
        return Err((1, format!("the running headctl refused: {rest}")));
    }
    let body = text.strip_prefix("ok\n").or_else(|| text.strip_prefix("ok: ")).unwrap_or(text);
    println!("{body}");
    Ok(ExitCode::SUCCESS)
}

fn cam_arg(c: &str) -> Result<u8, (u8, String)> {
    camera_number(c).ok_or_else(|| (1, format!("\"{c}\" is not a camera name; use C1, C2, C3, C4 or C5")))
}

fn on_off(s: &str) -> Result<bool, (u8, String)> {
    match s.to_ascii_lowercase().as_str() {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err((1, format!("\"{s}\" should be on or off"))),
    }
}

fn run() -> Result<ExitCode, (u8, String)> {
    let cli = Cli::parse();
    match cli.command {
        Command::Example { out } => {
            match out {
                None => print!("{}", example::EXAMPLE),
                Some(p) => {
                    if p.exists() {
                        return Err((1, format!("{} already exists; choose another name (nothing was overwritten)", p.display())));
                    }
                    std::fs::write(&p, example::EXAMPLE).map_err(|e| (2, format!("cannot write {}: {e}", p.display())))?;
                    println!("Wrote {}. Edit it, then: headctl check --config {}", p.display(), p.display());
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Check { config } => {
            let s = settings::load(&config).map_err(|e| (1, e))?;
            let f = settings::validate(&s);
            if f.errors.is_empty() {
                println!("No errors.");
            } else {
                println!("{} error(s) — must be fixed:", f.errors.len());
                for e in &f.errors {
                    println!("  - {e}");
                }
            }
            if !f.warnings.is_empty() {
                println!("{} warning(s) — allowed, but worth a second look:", f.warnings.len());
                for w in &f.warnings {
                    println!("  - {w}");
                }
            }
            if f.errors.is_empty() {
                println!("\n{}", settings::describe(&s));
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::from(1))
            }
        }
        Command::Simulate { config, scenario, out } => {
            let s = load_valid(&config)?;
            if !sim::scenarios::names().contains(&scenario.as_str()) {
                return Err((1, format!("there is no scenario called \"{scenario}\". The scenarios are: {}", sim::scenarios::names().join(", "))));
            }
            let r = sim::scenarios::run(&scenario, &s, Some(&out)).map_err(|e| (2, e))?;
            print!("{}", r.summary);
            Ok(ExitCode::SUCCESS)
        }
        Command::Status { conn } => request(&conn, Request::Status),
        Command::CamCycle { camera, conn } => {
            let n = cam_arg(&camera)?;
            request(&conn, Request::CamCycle(n))
        }
        Command::Cam { camera, state, conn } => {
            let n = cam_arg(&camera)?;
            let on = on_off(&state)?;
            request(&conn, Request::Cam(n, on))
        }
        Command::Lights { state, conn } => {
            let on = on_off(&state)?;
            request(&conn, Request::Lights(on))
        }
        Command::Selftest { config, pause, simulated } => {
            let s = load_valid(&config)?;
            if !(pause.is_finite() && (0.0..=120.0).contains(&pause)) {
                return Err((1, "--pause must be between 0 and 120 seconds".into()));
            }
            // Refuse while the control program is running: both by its lock and its socket.
            let busy = "'headctl run' is active, and two programs must never drive the same pins. \
                        Stop it first (sudo systemctl stop headctl), run the self-test, then start it again \
                        (sudo systemctl start headctl)";
            if std::os::unix::net::UnixStream::connect(&s.files.socket).is_ok() {
                return Err((1, busy.into()));
            }
            let _lock = match lock::acquire(Path::new(&s.files.lock)) {
                Ok(l) => l,
                Err(LockError::Busy) => return Err((1, busy.into())),
                Err(LockError::Other(e)) => return Err((2, e)),
            };
            let mut hw = if simulated {
                let world = sim::new_world(
                    1_795_737_600.0,
                    Box::new(|_| sim::Env { out_c: 5.0, out_rh: 70.0, sky_c: -15.0, rain_level: 0, solar_k: 0.0 }),
                    s.power.shunt_ohm,
                );
                println!("(Simulated: nothing real is switched.)\n");
                sim::hardware(&world, s.rain.use_serial)
            } else {
                linux::open_hardware(&s).map_err(|e| (2, e))?
            };
            let mut stdout = std::io::stdout();
            let problems = selftest::run(&s, &mut hw, pause, &mut stdout).map_err(|e| (2, e))?;
            Ok(if problems == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) })
        }
        Command::Run { config } => {
            let s = load_valid(&config)?;
            let _lock = match lock::acquire(Path::new(&s.files.lock)) {
                Ok(l) => l,
                Err(LockError::Busy) => return Err((1, "another headctl (run or selftest) is already using the hardware".into())),
                Err(LockError::Other(e)) => return Err((2, e)),
            };
            let hw = linux::open_hardware(&s).map_err(|e| (2, e))?;
            let writer = DailyWriter::new(Path::new(&s.files.records_dir)).map_err(|e| (2, e))?;
            let mut server = SocketServer::bind(Path::new(&s.files.socket)).map_err(|e| (2, e))?;
            linux::catch_stop_signals();
            eprintln!("headctl: running; records in {}, requests on {}", s.files.records_dir, s.files.socket);
            let mut ctl = Controller::new(s, hw, Box::new(writer));
            run_loop(&mut ctl, &mut server, &mut |_| linux::stop_signal().map(|s| s.to_string()));
            eprintln!("headctl: stopped cleanly (heaters off, cameras and timing lights left on)");
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(c) => c,
        Err((code, e)) => {
            eprintln!("headctl: {e}");
            ExitCode::from(code)
        }
    }
}
