//! A simulated head: the I/O board (watchdog, heater cut-off, resting
//! states), the sensors answering byte for byte as the real chips do, the
//! rain sensor's serial replies, a simple heat model of the box, and a clock
//! that jumps forward instead of waiting. The real sensor drivers and the
//! real control logic run against it unchanged.

pub mod scenarios;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::hw::{Clock, Hardware, I2cBus, InLine, Inputs, OutLine, Outputs, SerialPort};
use crate::sensors::{ina226, mlx90614, sht45};

/// The weather and surroundings at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Env {
    pub out_c: f64,
    pub out_rh: f64,
    pub sky_c: f64,
    /// Rain sensor level 0–7.
    pub rain_level: u8,
    /// Extra warming of the box by the Sun, kelvin.
    pub solar_k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FaultKind {
    /// The chip does not answer (NACK).
    NoAnswer,
    /// Answers, but with a disturbed checksum byte.
    BadChecksum,
}

#[derive(Clone, Debug)]
pub struct Fault {
    /// "cloud", "inside", "outside", "power" or "rain_serial"
    pub device: &'static str,
    pub from_h: f64,
    pub to_h: f64,
    pub kind: FaultKind,
}

/// Physical constants of the pretend head. Rough; chosen to give the
/// temperatures in head-electronics.md (inside 9–22 K above outside).
pub struct Model {
    /// Head's own load excluding cameras, heaters and fan, watts.
    pub base_w: f64,
    pub camera_w: f64,
    pub heater_w: f64,
    pub fan_w: f64,
    pub v12: f64,
    /// Inside rises this many kelvin per watt dissipated.
    pub k_per_w: f64,
    /// Time constant of the box, seconds.
    pub tau_s: f64,
    /// Over-temperature cut-out opens above this.
    pub cutout_c: f64,
    /// Watchdog window, seconds.
    pub wdog_window_s: f64,
}

impl Default for Model {
    fn default() -> Self {
        Model {
            base_w: 13.0,
            camera_w: 3.5,
            heater_w: 7.0,
            fan_w: 1.0,
            v12: 12.0,
            k_per_w: 0.3,
            tau_s: 1800.0,
            cutout_c: 45.0,
            wdog_window_s: 10.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub max_in_c: f64,
    pub max_p_w: f64,
    pub heater_powered_s: f64,
    pub heater_cut_by_wdog_s: f64,
    pub wdog_low_s: f64,
    pub longest_kick_gap_s: f64,
    pub kicks: u64,
    pub fan_running_s: f64,
}

pub struct World {
    pub t: f64,
    pub utc0: f64,
    pub model: Model,
    pub env_fn: Box<dyn Fn(f64) -> Env>,
    pub faults: Vec<Fault>,
    /// (start hour, seconds the bus hangs, already happened)
    pub stalls: Vec<(f64, f64, bool)>,
    /// (from hour, to hour, extra watts)
    pub extra_w: Vec<(f64, f64, f64)>,
    pub shunt_ohm: f64,
    /// None = released (the board's resistor decides).
    pub lines: BTreeMap<OutLine, Option<bool>>,
    pub last_kick: f64,
    kick_level: Option<bool>,
    pub in_c: f64,
    pub in_rh: f64,
    ina_config: u16,
    ina_was_faulty: bool,
    sht_cmd: [Option<f64>; 2],
    rg_in: Vec<u8>,
    rg_out: Vec<(f64, Vec<u8>)>,
    pub stats: Stats,
}

impl World {
    pub fn hours(&self) -> f64 {
        self.t / 3600.0
    }
    pub fn env(&self) -> Env {
        (self.env_fn)(self.hours())
    }
    fn fault(&self, device: &str) -> Option<FaultKind> {
        let h = self.hours();
        self.faults.iter().find(|f| f.device == device && h >= f.from_h && h < f.to_h).map(|f| f.kind)
    }
    fn level(&self, l: OutLine) -> Option<bool> {
        self.lines.get(&l).copied().flatten()
    }
    pub fn wdog_ok(&self) -> bool {
        self.t - self.last_kick < self.model.wdog_window_s
    }
    pub fn heater_powered(&self) -> bool {
        self.level(OutLine::Heat) == Some(true) && self.wdog_ok() && self.in_c < self.model.cutout_c
    }
    pub fn fan_running(&self) -> bool {
        self.level(OutLine::Fan) == Some(true) || !self.wdog_ok()
    }
    /// Camera has power unless its line is driven low (resting state: on).
    pub fn camera_on(&self, n: u8) -> bool {
        self.level(OutLine::Cam(n)) != Some(false)
    }
    pub fn lights_on(&self) -> bool {
        self.level(OutLine::Lights) != Some(false)
    }
    pub fn power_w(&self) -> f64 {
        let m = &self.model;
        let h = self.hours();
        let cams = (1..=5).filter(|&n| self.camera_on(n)).count() as f64;
        let extra: f64 = self.extra_w.iter().filter(|(a, b, _)| h >= *a && h < *b).map(|(_, _, w)| w).sum();
        m.base_w
            + cams * m.camera_w
            + if self.heater_powered() { m.heater_w } else { 0.0 }
            + if self.fan_running() { m.fan_w } else { 0.0 }
            + extra
    }

    /// Let time pass, in steps of at most a second.
    pub fn advance(&mut self, dt: f64) {
        let mut left = dt.max(0.0);
        while left > 0.0 {
            let step = left.min(1.0);
            left -= step;
            let p = self.power_w();
            let e = self.env();
            let target = e.out_c + self.model.k_per_w * p + e.solar_k;
            self.in_c += (target - self.in_c) * (step / self.model.tau_s).min(1.0);
            let st = &mut self.stats;
            st.max_in_c = st.max_in_c.max(self.in_c);
            st.max_p_w = st.max_p_w.max(p);
            let wd = self.t - self.last_kick < self.model.wdog_window_s;
            if !wd {
                self.stats.wdog_low_s += step;
            }
            if self.heater_powered() {
                self.stats.heater_powered_s += step;
            } else if self.level(OutLine::Heat) == Some(true) && !wd {
                self.stats.heater_cut_by_wdog_s += step;
            }
            if self.fan_running() {
                self.stats.fan_running_s += step;
            }
            self.t += step;
        }
    }

    fn maybe_stall(&mut self) {
        let h = self.hours();
        let mut hang = 0.0;
        for s in self.stalls.iter_mut() {
            if !s.2 && h >= s.0 {
                s.2 = true;
                hang += s.1;
            }
        }
        if hang > 0.0 {
            self.advance(hang);
        }
    }
}

pub type Shared = Rc<RefCell<World>>;

pub fn new_world(utc0: f64, env_fn: Box<dyn Fn(f64) -> Env>, shunt_ohm: f64) -> Shared {
    let e = env_fn(0.0);
    let model = Model::default();
    // Start at the temperature the box would have settled at.
    let p0 = model.base_w + 5.0 * model.camera_w + model.fan_w;
    let in_c = e.out_c + model.k_per_w * p0 + e.solar_k;
    Rc::new(RefCell::new(World {
        t: 0.0,
        utc0,
        model,
        env_fn,
        faults: vec![],
        stalls: vec![],
        extra_w: vec![],
        shunt_ohm,
        lines: BTreeMap::new(),
        last_kick: f64::NEG_INFINITY,
        kick_level: None,
        in_c,
        in_rh: 25.0,
        ina_config: ina226::CONFIG_AT_RESET,
        ina_was_faulty: false,
        sht_cmd: [None, None],
        rg_in: vec![],
        rg_out: vec![],
        stats: Stats::default(),
    }))
}

pub struct SimClock(pub Shared);
impl Clock for SimClock {
    fn mono(&self) -> f64 {
        self.0.borrow().t
    }
    fn utc(&self) -> f64 {
        let w = self.0.borrow();
        w.utc0 + w.t
    }
    fn sleep(&mut self, secs: f64) {
        self.0.borrow_mut().advance(secs);
    }
}

pub struct SimOutputs(pub Shared);
impl Outputs for SimOutputs {
    fn drive(&mut self, line: OutLine, high: bool) -> Result<(), String> {
        let mut w = self.0.borrow_mut();
        if line == OutLine::WdogKick && w.kick_level.is_some() && w.kick_level != Some(high) {
            let gap = w.t - w.last_kick;
            if w.last_kick.is_finite() {
                w.stats.longest_kick_gap_s = w.stats.longest_kick_gap_s.max(gap);
            }
            w.last_kick = w.t;
            w.stats.kicks += 1;
        }
        if line == OutLine::WdogKick {
            w.kick_level = Some(high);
        }
        w.lines.insert(line, Some(high));
        Ok(())
    }
    fn release(&mut self, line: OutLine) -> Result<(), String> {
        let mut w = self.0.borrow_mut();
        if line == OutLine::WdogKick {
            w.kick_level = None;
        }
        w.lines.insert(line, None);
        Ok(())
    }
}

pub struct SimInputs(pub Shared);
impl Inputs for SimInputs {
    fn read(&mut self, line: InLine) -> Result<bool, String> {
        let w = self.0.borrow();
        Ok(match line {
            InLine::WdogOk => w.wdog_ok(),
            // Open-collector output pulled up: high = dry.
            InLine::RainOc => w.env().rain_level == 0,
        })
    }
}

/// One of the two sensor buses.
pub struct SimBus {
    pub world: Shared,
    pub second: bool,
}

const NACK: &str = "no acknowledgement from the chip (NACK)";

impl SimBus {
    fn device(&self, addr: u8) -> Option<&'static str> {
        match (self.second, addr) {
            (false, 0x5A) => Some("cloud"),
            (false, 0x44) => Some("inside"),
            (false, 0x40) => Some("power"),
            (true, 0x44) => Some("outside"),
            _ => None,
        }
    }
    fn start(&mut self, addr: u8) -> Result<(&'static str, Option<FaultKind>), String> {
        let mut w = self.world.borrow_mut();
        w.maybe_stall();
        let dev = self.device(addr).ok_or_else(|| NACK.to_string())?;
        let f = w.fault(dev);
        if dev == "power" {
            if f.is_some() {
                w.ina_was_faulty = true;
            } else if w.ina_was_faulty {
                // A power monitor that dropped out comes back with its reset settings.
                w.ina_was_faulty = false;
                w.ina_config = ina226::CONFIG_AT_RESET;
            }
        }
        if f == Some(FaultKind::NoAnswer) {
            return Err(NACK.into());
        }
        Ok((dev, f))
    }
}

impl I2cBus for SimBus {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), String> {
        let (dev, _) = self.start(addr)?;
        let mut w = self.world.borrow_mut();
        match dev {
            "inside" | "outside" if bytes == [sht45::CMD_MEASURE_HIGH] => {
                let t = w.t;
                w.sht_cmd[self.second as usize] = Some(t);
                Ok(())
            }
            "power" if bytes.len() == 3 && bytes[0] == ina226::REG_CONFIG => {
                w.ina_config = u16::from_be_bytes([bytes[1], bytes[2]]) & 0x7FFF;
                Ok(())
            }
            _ => Err(NACK.into()),
        }
    }

    fn read(&mut self, addr: u8, buf: &mut [u8]) -> Result<(), String> {
        let (dev, f) = self.start(addr)?;
        let mut w = self.world.borrow_mut();
        if !(dev == "inside" || dev == "outside") || buf.len() != 6 {
            return Err(NACK.into());
        }
        let i = self.second as usize;
        // The SHT45 does not answer until its measurement is finished (8.3 ms max).
        match w.sht_cmd[i].take() {
            Some(t0) if w.t - t0 >= 0.0083 => {}
            _ => return Err(NACK.into()),
        }
        let (t, rh) = if dev == "inside" { (w.in_c, w.in_rh) } else { (w.env().out_c, w.env().out_rh) };
        let mut b = sht45::reply_bytes(t, rh);
        if f == Some(FaultKind::BadChecksum) {
            b[5] ^= 0x5A;
        }
        buf.copy_from_slice(&b);
        Ok(())
    }

    fn write_read(&mut self, addr: u8, bytes: &[u8], buf: &mut [u8]) -> Result<(), String> {
        let (dev, f) = self.start(addr)?;
        let w = self.world.borrow();
        match dev {
            "cloud" if bytes.len() == 1 && buf.len() == 3 => {
                let e = w.env();
                let c = match bytes[0] {
                    mlx90614::RAM_TOBJ1 => e.sky_c,
                    // The sensor's own can sits between outside and inside air.
                    mlx90614::RAM_TA => e.out_c + 0.2 * (w.in_c - e.out_c),
                    _ => return Err(NACK.into()),
                };
                let mut r = mlx90614::reply_bytes(addr, bytes[0], mlx90614::c_to_word(c));
                if f == Some(FaultKind::BadChecksum) {
                    r[2] ^= 0x01;
                }
                buf.copy_from_slice(&r);
                Ok(())
            }
            "power" if bytes.len() == 1 && buf.len() == 2 => {
                let p = w.power_w();
                let v = w.model.v12;
                let i = p / v;
                let val: u16 = match bytes[0] {
                    ina226::REG_CONFIG => w.ina_config,
                    ina226::REG_SHUNT => ((i * w.shunt_ohm / ina226::SHUNT_V_PER_COUNT).round() as i64).clamp(-32768, 32767) as i16 as u16,
                    ina226::REG_BUS => (v / ina226::BUS_V_PER_COUNT).round() as u16,
                    ina226::REG_MFR_ID => ina226::MFR_ID_TI,
                    0xFF => 0x2260,
                    _ => return Err(NACK.into()),
                };
                buf.copy_from_slice(&val.to_be_bytes());
                Ok(())
            }
            _ => Err(NACK.into()),
        }
    }
}

/// The RG-9's serial link. Answers arrive 20 ms after the command.
pub struct SimSerial(pub Shared);
impl SerialPort for SimSerial {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut w = self.0.borrow_mut();
        w.rg_in.extend_from_slice(bytes);
        while let Some(pos) = w.rg_in.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = w.rg_in.drain(..=pos).collect();
            if w.fault("rain_serial") == Some(FaultKind::NoAnswer) {
                continue;
            }
            let cmd = String::from_utf8_lossy(&line).trim().to_ascii_uppercase();
            let e = w.env();
            let reply = match cmd.as_str() {
                "P" => "p\r\n".to_string(),
                "C" => "c\r\n".to_string(),
                // The real sensor cannot see rain when freezing and says so.
                "R" if e.out_c < 0.0 => "R 0 TooCold\r\n".to_string(),
                "R" => format!("R {}\r\n", e.rain_level.min(7)),
                _ => continue,
            };
            let at = w.t + 0.02;
            w.rg_out.push((at, reply.into_bytes()));
        }
        Ok(())
    }
    fn read_available(&mut self) -> Result<Vec<u8>, String> {
        let mut w = self.0.borrow_mut();
        let now = w.t;
        let mut out = Vec::new();
        let mut keep = Vec::new();
        for (t, b) in std::mem::take(&mut w.rg_out) {
            if t <= now {
                out.extend(b);
            } else {
                keep.push((t, b));
            }
        }
        w.rg_out = keep;
        Ok(out)
    }
}

/// Hardware made of simulated parts sharing one world.
pub fn hardware(world: &Shared, with_rain_serial: bool) -> Hardware {
    Hardware {
        outputs: Box::new(SimOutputs(world.clone())),
        inputs: Box::new(SimInputs(world.clone())),
        bus1: Box::new(SimBus { world: world.clone(), second: false }),
        bus2: Box::new(SimBus { world: world.clone(), second: true }),
        rain: if with_rain_serial { Some(Box::new(SimSerial(world.clone()))) } else { None },
        clock: Box::new(SimClock(world.clone())),
        open_problems: vec![],
    }
}
