//! The real Linux back-end. Compiled on every build; exercised only on HUB.

pub mod gpio;
pub mod i2c;
pub mod serial;

use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Instant;

use crate::hw::{Clock, Hardware, I2cBus, InLine, Missing, OutLine, SerialPort};
use crate::settings::{camera_number, Settings};

pub struct RealClock {
    start: Instant,
}

impl RealClock {
    pub fn new() -> RealClock {
        RealClock { start: Instant::now() }
    }
}

impl Default for RealClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for RealClock {
    fn mono(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
    fn utc(&self) -> f64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0)
    }
    fn sleep(&mut self, secs: f64) {
        if secs > 0.0 && secs.is_finite() {
            std::thread::sleep(std::time::Duration::from_secs_f64(secs.min(60.0)));
        }
    }
}

pub fn output_map(s: &Settings) -> Vec<(OutLine, u32)> {
    let g = &s.gpio;
    let mut v = vec![
        (OutLine::WdogKick, g.wdog_kick),
        (OutLine::Heat, g.heat_en),
        (OutLine::Fan, g.fan_en),
        (OutLine::Lights, g.tl_en),
    ];
    for (name, &line) in &g.cameras {
        if let Some(n) = camera_number(name) {
            v.push((OutLine::Cam(n), line));
        }
    }
    v
}

pub fn input_map(s: &Settings) -> Vec<(InLine, u32)> {
    vec![(InLine::WdogOk, s.gpio.wdog_ok), (InLine::RainOc, s.gpio.rain_oc)]
}

/// Open the real hardware. GPIO is required (without it the watchdog cannot
/// be fed, so there is no point running). A sensor bus or the serial port
/// that cannot be opened is replaced by `Missing`, so its readings come out
/// as null with the reason, and the rest keeps working.
pub fn open_hardware(s: &Settings) -> Result<Hardware, String> {
    let outputs = gpio::LinuxOutputs::open(&s.gpio.chip, &output_map(s))?;
    let inputs = gpio::LinuxInputs::open(&s.gpio.chip, &input_map(s))?;
    let mut problems = Vec::new();
    let mut bus = |path: &str, what: &str| -> Box<dyn I2cBus> {
        match i2c::LinuxI2c::open(path) {
            Ok(b) => Box::new(b),
            Err(e) => {
                problems.push(format!("{what}: {e}"));
                Box::new(Missing(e))
            }
        }
    };
    let bus1 = bus(&s.i2c.bus1, "first sensor bus");
    let bus2 = bus(&s.i2c.bus2, "second sensor bus");
    let rain: Option<Box<dyn SerialPort>> = if s.rain.use_serial {
        Some(match serial::LinuxSerial::open(&s.rain.port, s.rain.baud) {
            Ok(p) => Box::new(p),
            Err(e) => {
                problems.push(format!("rain sensor serial port: {e}"));
                Box::new(Missing(e))
            }
        })
    } else {
        None
    };
    Ok(Hardware {
        outputs: Box::new(outputs),
        inputs: Box::new(inputs),
        bus1,
        bus2,
        rain,
        clock: Box::new(RealClock::new()),
        open_problems: problems,
    })
}

static SIGNAL: AtomicI32 = AtomicI32::new(0);

extern "C" fn on_signal(sig: libc::c_int) {
    SIGNAL.store(sig, Ordering::SeqCst);
}

/// Catch SIGTERM (systemd stop) and SIGINT (Ctrl-C) so the loop can shut
/// down cleanly.
pub fn catch_stop_signals() {
    // SAFETY: the handler only stores to an atomic, which is signal-safe.
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as *const () as libc::sighandler_t);
    }
}

/// The signal received, if any.
pub fn stop_signal() -> Option<&'static str> {
    match SIGNAL.load(Ordering::SeqCst) {
        0 => None,
        libc::SIGTERM => Some("stop requested (SIGTERM, e.g. systemctl stop)"),
        libc::SIGINT => Some("stop requested (Ctrl-C)"),
        _ => Some("stop requested by a signal"),
    }
}
