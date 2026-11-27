//! The hardware seen by the control logic, as small traits. There are two
//! implementations of each: the real Linux one (`crate::linux`) and a
//! simulated one (`crate::sim`). The control logic never knows which it has.

use std::fmt;

/// The output signals HUB drives (interfaces.md 9.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OutLine {
    /// `WDOG_KICK`: changes level while the control loop is healthy.
    WdogKick,
    /// `HEAT_EN`: high = window heaters on. Board holds it low (off) at rest.
    Heat,
    /// `FAN_EN`: high = fan on. Board holds it low at rest.
    Fan,
    /// `TL_EN`: low = timing lights off. Board holds it high (lights on) at rest.
    Lights,
    /// `CAM_PWR_Cn` (n = 1..5): low = camera off. Board holds it high (on) at rest.
    Cam(u8),
}

impl fmt::Display for OutLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OutLine::WdogKick => f.write_str("WDOG_KICK"),
            OutLine::Heat => f.write_str("HEAT_EN"),
            OutLine::Fan => f.write_str("FAN_EN"),
            OutLine::Lights => f.write_str("TL_EN"),
            OutLine::Cam(n) => write!(f, "CAM_PWR_C{n}"),
        }
    }
}

/// The input signals HUB reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InLine {
    /// `WDOG_OK`: high while the watchdog has seen a kick recently.
    WdogOk,
    /// `RAIN_OC`: low = the rain sensor says it is raining.
    RainOc,
}

impl fmt::Display for InLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InLine::WdogOk => f.write_str("WDOG_OK"),
            InLine::RainOc => f.write_str("RAIN_OC"),
        }
    }
}

/// Output pins. `drive` makes the pin an output at that level; `release`
/// turns it back into an input so the I/O board's own resistor decides the
/// level (the "resting state" of interfaces.md 9.1).
pub trait Outputs {
    fn drive(&mut self, line: OutLine, high: bool) -> Result<(), String>;
    fn release(&mut self, line: OutLine) -> Result<(), String>;
}

/// Input pins.
pub trait Inputs {
    fn read(&mut self, line: InLine) -> Result<bool, String>;
}

/// One sensor bus (I2C / SMBus). Addresses are 7-bit.
pub trait I2cBus {
    /// Write bytes in one transfer (start, address+W, bytes, stop).
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), String>;
    /// Read bytes in one transfer (start, address+R, bytes, stop).
    fn read(&mut self, addr: u8, buf: &mut [u8]) -> Result<(), String>;
    /// Write then read with a repeated start in between, as one transfer.
    fn write_read(&mut self, addr: u8, bytes: &[u8], buf: &mut [u8]) -> Result<(), String>;
}

/// The rain sensor's serial port.
pub trait SerialPort {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), String>;
    /// Whatever has arrived so far; never waits.
    fn read_available(&mut self) -> Result<Vec<u8>, String>;
}

/// Time. `mono` is a steady clock for measuring intervals; `utc` is seconds
/// since 1970-01-01 UTC for records and the Sun.
pub trait Clock {
    fn mono(&self) -> f64;
    fn utc(&self) -> f64;
    fn sleep(&mut self, secs: f64);
}

/// A sensor bus or port that could not be opened. Every use reports why, so
/// the readings come out as `null` with a clear reason, and the rest of the
/// program keeps working.
pub struct Missing(pub String);

impl I2cBus for Missing {
    fn write(&mut self, _: u8, _: &[u8]) -> Result<(), String> {
        Err(self.0.clone())
    }
    fn read(&mut self, _: u8, _: &mut [u8]) -> Result<(), String> {
        Err(self.0.clone())
    }
    fn write_read(&mut self, _: u8, _: &[u8], _: &mut [u8]) -> Result<(), String> {
        Err(self.0.clone())
    }
}

impl SerialPort for Missing {
    fn write_all(&mut self, _: &[u8]) -> Result<(), String> {
        Err(self.0.clone())
    }
    fn read_available(&mut self) -> Result<Vec<u8>, String> {
        Err(self.0.clone())
    }
}

/// Everything the control logic touches.
pub struct Hardware {
    pub outputs: Box<dyn Outputs>,
    pub inputs: Box<dyn Inputs>,
    /// First sensor bus: cloud sensor, inside air sensor, power monitor.
    pub bus1: Box<dyn I2cBus>,
    /// Second sensor bus: outside air sensor.
    pub bus2: Box<dyn I2cBus>,
    /// Rain sensor serial port (None when switched off in the settings).
    pub rain: Option<Box<dyn SerialPort>>,
    pub clock: Box<dyn Clock>,
    /// Problems found while opening the hardware (written as events at start).
    pub open_problems: Vec<String>,
}
